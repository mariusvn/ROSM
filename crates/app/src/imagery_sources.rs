//! Where imagery sources come from besides the built-in list: the editor-layer-index (the list JOSM and iD use,
//! filtered on the view) and WMTS servers (layers read from their GetCapabilities). Both end up as URL templates
//! drawn by `imagery.rs`: TMS as is, WMS with `{bbox}` in EPSG:3857, WMTS as a GetTile template.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, SystemTime};

const INDEX_URL: &str = "https://osmlab.github.io/editor-layer-index/imagery.geojson";
/// The list changes a few times a month.
const INDEX_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);

/// Whether `imagery.rs` can draw this address, typed by the user: XYZ, TMS or WMS.
pub fn is_tile_address(url: &str) -> bool {
    let has_tile = url.contains("{z}") && url.contains("{x}") && (url.contains("{y}") || url.contains("{-y}"));
    (url.starts_with("http://") || url.starts_with("https://")) && (has_tile || url.contains("{bbox}"))
}

/// One source of the editor-layer-index, usable for tracing.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexEntry {
    pub id: String,
    pub name: String,
    /// TMS template with `{z}`, or WMS template with `{bbox}`.
    pub url: String,
    pub max_zoom: u8,
    pub attribution: String,
    /// Flagged as the best imagery where it covers.
    pub best: bool,
    /// Outer rings, (lon, lat); None: worldwide.
    pub area: Option<Vec<Vec<[f64; 2]>>>,
}

impl IndexEntry {
    pub fn covers(&self, lon: f64, lat: f64) -> bool {
        self.area.as_ref().is_none_or(|rings| rings.iter().any(|ring| point_in_ring([lon, lat], ring)))
    }
}

fn point_in_ring(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
    }
    inside
}

/// The sources of the index rosm can draw: TMS and WMS (in EPSG:3857), not overlays, not those without
/// permission to trace for OSM, not those needing an API key.
pub fn parse_index(text: &str) -> Result<Vec<IndexEntry>, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let features = json["features"].as_array().ok_or("no features")?;
    let mut entries = Vec::new();
    for feature in features {
        let properties = &feature["properties"];
        let text_of = |key: &str| properties[key].as_str().unwrap_or_default().to_string();
        let (kind, url) = (text_of("type"), text_of("url"));
        let usable = match kind.as_str() {
            "tms" => true,
            "wms" => properties["available_projections"].as_array().is_some_and(|projections| projections.iter().any(|projection| projection.as_str() == Some("EPSG:3857"))),
            _ => false,
        };
        if !usable || properties["overlay"].as_bool() == Some(true) || properties["permission_osm"].as_str() == Some("no") || url.contains("{apikey}") || url.contains("{api_key}") {
            continue;
        }
        let url = url.replace("{zoom}", "{z}");
        let area = feature["geometry"]["coordinates"].as_array().map(|polygons| {
            // Polygon: [ring, holes…]; MultiPolygon: [[ring, holes…], …]; only outer rings are kept
            let is_multi = feature["geometry"]["type"].as_str() == Some("MultiPolygon");
            let outer_rings: Vec<&serde_json::Value> = if is_multi { polygons.iter().filter_map(|polygon| polygon.get(0)).collect() } else { polygons.first().into_iter().collect() };
            outer_rings
                .into_iter()
                .filter_map(|ring| ring.as_array())
                .map(|ring| ring.iter().filter_map(|point| Some([point.get(0)?.as_f64()?, point.get(1)?.as_f64()?])).collect())
                .collect()
        });
        entries.push(IndexEntry {
            id: format!("eli.{}", text_of("id")),
            name: text_of("name"),
            url,
            max_zoom: properties["max_zoom"].as_u64().unwrap_or(19).min(24) as u8,
            attribution: properties["attribution"]["text"].as_str().unwrap_or_default().to_string(),
            best: properties["best"].as_bool() == Some(true),
            area,
        });
    }
    Ok(entries)
}

/// Reads the index from the disk cache, downloading it when missing or older than a week. Runs on a thread.
pub fn load_index() -> Receiver<Result<Vec<IndexEntry>, String>> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let cache_path: Option<PathBuf> = dirs::cache_dir().map(|directory| directory.join("rosm").join("imagery.geojson"));
        let cached_text = cache_path.as_ref().and_then(|path| {
            let fresh = std::fs::metadata(path).ok()?.modified().ok().is_some_and(|modified| SystemTime::now().duration_since(modified).unwrap_or_default() < INDEX_MAX_AGE);
            fresh.then(|| std::fs::read_to_string(path).ok()).flatten()
        });
        let text = match cached_text {
            Some(text) => Ok(text),
            None => download_text(INDEX_URL).inspect(|text| {
                if let Some(path) = &cache_path {
                    let _ = std::fs::create_dir_all(path.parent().unwrap());
                    let _ = std::fs::write(path, text);
                }
            }),
        };
        let _ = sender.send(text.and_then(|text| parse_index(&text)));
    });
    receiver
}

fn download_text(url: &str) -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).user_agent(osm::program().user_agent()).build().into();
    agent.get(url).call().map_err(|e| e.to_string())?.body_mut().with_config().limit(64 << 20).read_to_string().map_err(|e| e.to_string())
}

// ---------------- WMTS ----------------

/// A layer of a WMTS server that can be drawn on Web Mercator tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct WmtsLayer {
    pub title: String,
    /// GetTile template with `{z}`, `{x}`, `{y}`, one per style.
    pub urls_by_style: Vec<(String, String)>,
    pub max_zoom: u8,
}

#[derive(Default)]
struct ParsedLayer {
    identifier: String,
    title: String,
    styles: Vec<String>,
    formats: Vec<String>,
    matrix_sets: Vec<String>,
    resource_template: Option<String>,
}

/// (identifier, prefix of its matrix identifiers before the zoom number, highest zoom) of the Web Mercator sets.
type MercatorSet = (String, String, u8);

/// The layers of a GetCapabilities document that have a Web Mercator tile matrix set (EPSG:3857, its
/// identifiers numbered by zoom). Other projections are left out.
pub fn parse_wmts_capabilities(xml: &str, capabilities_url: &str) -> Result<Vec<WmtsLayer>, String> {
    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut path: Vec<String> = Vec::new();
    let mut layers: Vec<ParsedLayer> = Vec::new();
    let mut sets: Vec<MercatorSet> = Vec::new();
    // the matrix set being read: identifier, CRS, matrix identifiers
    let mut set: Option<(String, String, Vec<String>)> = None;
    // names without their namespace prefix ("ows:Identifier" → "Identifier")
    let local = |name: &str| -> String { name.rsplit(':').next().unwrap_or_default().to_string() };
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            quick_xml::events::Event::Start(element) => {
                let name = local(element.name().as_ref());
                let parent = path.last().map(String::as_str).unwrap_or("");
                if name == "Layer" && parent == "Contents" {
                    layers.push(ParsedLayer::default());
                } else if name == "TileMatrixSet" && parent == "Contents" {
                    set = Some(Default::default());
                }
                path.push(name);
            }
            quick_xml::events::Event::Empty(element) => {
                let name = local(element.name().as_ref());
                let attribute = |wanted: &str| element.attributes().flatten().find(|attribute| local(attribute.key.as_ref()) == wanted).and_then(|attribute| attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|value| value.to_string()));
                if name == "ResourceURL" && attribute("resourceType").as_deref() == Some("tile") {
                    if let (Some(layer), Some(template)) = (layers.last_mut(), attribute("template")) {
                        layer.resource_template.get_or_insert(template);
                    }
                }
            }
            quick_xml::events::Event::Text(text) => {
                let value = text.xml_content(quick_xml::XmlVersion::Implicit1_0).to_string();
                let in_ = |names: &[&str]| path.len() >= names.len() && path[path.len() - names.len()..].iter().zip(names).all(|(a, b)| a == b);
                if let Some(layer) = layers.last_mut().filter(|_| path.contains(&"Layer".to_string())) {
                    if in_(&["Layer", "Identifier"]) {
                        layer.identifier = value;
                    } else if in_(&["Layer", "Title"]) {
                        layer.title = value;
                    } else if in_(&["Style", "Identifier"]) {
                        layer.styles.push(value);
                    } else if in_(&["Layer", "Format"]) {
                        layer.formats.push(value);
                    } else if in_(&["TileMatrixSetLink", "TileMatrixSet"]) {
                        layer.matrix_sets.push(value);
                    }
                } else if let Some((identifier, crs, matrices)) = set.as_mut() {
                    if in_(&["Contents", "TileMatrixSet", "Identifier"]) {
                        *identifier = value;
                    } else if in_(&["TileMatrixSet", "SupportedCRS"]) {
                        *crs = value;
                    } else if in_(&["TileMatrix", "Identifier"]) {
                        matrices.push(value);
                    }
                }
            }
            quick_xml::events::Event::End(_) => {
                if path.pop().as_deref() == Some("TileMatrixSet") && path.last().map(String::as_str) == Some("Contents") {
                    if let Some((identifier, crs, matrices)) = set.take() {
                        if let Some(mercator_set) = mercator_set(identifier, &crs, &matrices) {
                            sets.push(mercator_set);
                        }
                    }
                }
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    // shortcut: GetTile is asked at the capabilities address; servers announcing another one in
    // OperationsMetadata are not followed, upgrade when one is met
    let kvp_base = capabilities_url.split('?').next().unwrap_or(capabilities_url).to_string();
    let mut result = Vec::new();
    for layer in layers {
        let Some((set_identifier, matrix_prefix, max_zoom)) = layer.matrix_sets.iter().find_map(|wanted| sets.iter().find(|(identifier, ..)| identifier == wanted)).cloned() else { continue };
        let format = layer.formats.iter().find(|format| format.contains("jpeg")).or(layer.formats.first()).cloned().unwrap_or_else(|| "image/png".into());
        let styles = if layer.styles.is_empty() { vec!["default".to_string()] } else { layer.styles.clone() };
        let urls_by_style = styles
            .into_iter()
            .map(|style| {
                let matrix = format!("{matrix_prefix}{{z}}");
                let url = match &layer.resource_template {
                    Some(template) => template.replace("{Style}", &style).replace("{TileMatrixSet}", &set_identifier).replace("{TileMatrix}", &matrix).replace("{TileRow}", "{y}").replace("{TileCol}", "{x}"),
                    None => format!(
                        "{}{}SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER={}&STYLE={style}&TILEMATRIXSET={set_identifier}&FORMAT={format}&TILEMATRIX={matrix}&TILEROW={{y}}&TILECOL={{x}}",
                        kvp_base,
                        if kvp_base.contains('?') { "&" } else { "?" },
                        layer.identifier
                    ),
                };
                (style, url)
            })
            .collect();
        result.push(WmtsLayer { title: if layer.title.is_empty() { layer.identifier.clone() } else { layer.title }, urls_by_style, max_zoom });
    }
    Ok(result)
}

/// A tile matrix set usable as Web Mercator tiles: EPSG:3857 (or its old codes), matrices numbered by zoom.
fn mercator_set(identifier: String, crs: &str, matrices: &[String]) -> Option<MercatorSet> {
    let is_mercator = ["3857", "900913", "3785", "102100"].iter().any(|code| crs.ends_with(code));
    if !is_mercator || matrices.is_empty() {
        return None;
    }
    // "0", "1"… or "EPSG:3857:0"…: same prefix, then the zoom number from 0
    let prefix = matrices[0].strip_suffix('0')?.to_string();
    let numbered = matrices.iter().enumerate().all(|(zoom, matrix)| matrix.strip_prefix(&prefix) == Some(&zoom.to_string()));
    numbered.then(|| (identifier, prefix, (matrices.len() - 1).min(24) as u8))
}

/// Reads a WMTS server's capabilities on a thread.
pub fn load_wmts(url: String) -> Receiver<Result<Vec<WmtsLayer>, String>> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        let capabilities_url = if url.to_uppercase().contains("REQUEST=GETCAPABILITIES") || url.ends_with(".xml") {
            url.clone()
        } else {
            format!("{url}{}SERVICE=WMTS&REQUEST=GetCapabilities", if url.contains('?') { "&" } else { "?" })
        };
        let _ = sender.send(download_text(&capabilities_url).and_then(|xml| parse_wmts_capabilities(&xml, &url)));
    });
    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_keeps_tms_and_mercator_wms_covering_the_point() {
        let index = r#"{"features":[
            {"properties":{"id":"a","name":"A","type":"tms","url":"https://a/{zoom}/{x}/{y}.png","max_zoom":18,"attribution":{"text":"© A"}},
             "geometry":{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,10],[0,10],[0,0]]]}},
            {"properties":{"id":"b","name":"B","type":"wms","url":"https://b?bbox={bbox}","available_projections":["EPSG:4326"]},"geometry":null},
            {"properties":{"id":"c","name":"C","type":"wms","url":"https://c?bbox={bbox}","available_projections":["EPSG:3857"],"best":true},"geometry":null},
            {"properties":{"id":"d","name":"D","type":"tms","url":"https://d/{z}","overlay":true},"geometry":null}]}"#;
        let entries = parse_index(index).unwrap();
        assert_eq!(entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), vec!["A", "C"]);
        assert_eq!(entries[0].url, "https://a/{z}/{x}/{y}.png");
        assert!(entries[0].covers(5.0, 5.0) && !entries[0].covers(20.0, 5.0) && entries[1].covers(100.0, -40.0));
    }

    #[test]
    fn wmts_layers_on_web_mercator() {
        let xml = r#"<Capabilities xmlns:ows="http://www.opengis.net/ows/1.1"><Contents>
            <Layer><ows:Title>Ortho</ows:Title><ows:Identifier>ORTHO</ows:Identifier><Style isDefault="true"><ows:Identifier>normal</ows:Identifier></Style>
              <Format>image/jpeg</Format><TileMatrixSetLink><TileMatrixSet>PM</TileMatrixSet></TileMatrixSetLink></Layer>
            <Layer><ows:Identifier>LAMB</ows:Identifier><TileMatrixSetLink><TileMatrixSet>LAMB93</TileMatrixSet></TileMatrixSetLink></Layer>
            <TileMatrixSet><ows:Identifier>PM</ows:Identifier><ows:SupportedCRS>EPSG:3857</ows:SupportedCRS>
              <TileMatrix><ows:Identifier>0</ows:Identifier></TileMatrix><TileMatrix><ows:Identifier>1</ows:Identifier></TileMatrix></TileMatrixSet>
            <TileMatrixSet><ows:Identifier>LAMB93</ows:Identifier><ows:SupportedCRS>EPSG:2154</ows:SupportedCRS>
              <TileMatrix><ows:Identifier>0</ows:Identifier></TileMatrix></TileMatrixSet>
            </Contents></Capabilities>"#;
        let layers = parse_wmts_capabilities(xml, "https://data.example/wmts?SERVICE=WMTS&REQUEST=GetCapabilities").unwrap();
        assert_eq!(layers.len(), 1);
        assert_eq!((layers[0].title.as_str(), layers[0].max_zoom), ("Ortho", 1));
        assert_eq!(
            layers[0].urls_by_style[0].1,
            "https://data.example/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=ORTHO&STYLE=normal&TILEMATRIXSET=PM&FORMAT=image/jpeg&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}"
        );
    }
}

// ---------------- in the app ----------------

use crate::app::App;
use crate::dialog::{self, ButtonKind, DialogHeader};
use i18n::tr;

/// The editor-layer-index, loaded the first time the Imagery menu asks for it.
#[derive(Default)]
pub enum ImageryIndex {
    #[default]
    NotLoaded,
    Loading(Receiver<Result<Vec<IndexEntry>, String>>),
    Loaded(Vec<IndexEntry>),
    Failed(String),
}

/// "Add WMTS source…": the address typed, then the layers the server offers.
#[derive(Default)]
pub struct WmtsForm {
    url: String,
    loading: Option<Receiver<Result<Vec<WmtsLayer>, String>>>,
    layers: Vec<WmtsLayer>,
    error: Option<String>,
    layer: usize,
    style: usize,
}

impl App {
    /// Loads the index if it is not yet, and takes it in once read.
    fn update_index(&mut self, ctx: &egui::Context) {
        if let ImageryIndex::Loading(receiver) = &self.imagery_index {
            if let Ok(result) = receiver.try_recv() {
                self.imagery_index = match result {
                    Ok(entries) => ImageryIndex::Loaded(entries),
                    Err(error) => ImageryIndex::Failed(error),
                };
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
        if let ImageryIndex::NotLoaded = self.imagery_index {
            self.imagery_index = ImageryIndex::Loading(load_index());
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    /// The source with this editor-layer-index id. None while the index loads.
    pub fn find_index_entry(&mut self, ctx: &egui::Context, id: &str) -> Option<Result<IndexEntry, String>> {
        self.update_index(ctx);
        match &self.imagery_index {
            ImageryIndex::NotLoaded | ImageryIndex::Loading(_) => None,
            ImageryIndex::Failed(error) => Some(Err(tr!("Imagery list unavailable: {error}", error = error))),
            ImageryIndex::Loaded(entries) => {
                let wanted_id = format!("eli.{id}");
                Some(entries.iter().find(|entry| entry.id == wanted_id).cloned().ok_or_else(|| tr!("Imagery “{name}” is not available in rosm: choose another one in the Imagery menu", name = id)))
            }
        }
    }

    pub fn show_index_entry(&mut self, entry: &IndexEntry) {
        let source_index = self.imagery.add_custom(&entry.name, &entry.url, entry.max_zoom);
        self.imagery.sources[source_index].attribution = if entry.attribution.is_empty() { entry.name.clone() } else { entry.attribution.clone() };
        self.imagery.active = Some(source_index);
        self.imagery.visible = true;
    }

    /// Imagery → "Imagery for this area": the index's sources covering the view centre, best first.
    pub fn imagery_area_menu(&mut self, ui: &mut egui::Ui) {
        self.update_index(ui.ctx());
        match &self.imagery_index {
            ImageryIndex::NotLoaded | ImageryIndex::Loading(_) => {
                ui.weak(tr!("Loading the imagery list…"));
            }
            ImageryIndex::Failed(error) => {
                ui.weak(tr!("Imagery list unavailable: {error}", error = error));
                if ui.button(tr!("Try again")).clicked() {
                    self.imagery_index = ImageryIndex::NotLoaded;
                }
            }
            ImageryIndex::Loaded(entries) => {
                let (lat, lon) = osm::mercator_to_latlon(self.view.center);
                let mut here: Vec<&IndexEntry> = entries.iter().filter(|entry| entry.covers(lon, lat)).collect();
                // regional sources first (worldwide ones are in every list), best first
                here.sort_by_key(|entry| (!entry.best, entry.area.is_none(), entry.name.to_lowercase()));
                let mut chosen = None;
                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    for entry in here {
                        let label = if entry.best { format!("★ {}", entry.name) } else { entry.name.clone() };
                        if ui.button(label).on_hover_text(&entry.attribution).clicked() {
                            chosen = Some(entry.clone());
                            ui.close();
                        }
                    }
                });
                if let Some(entry) = chosen {
                    self.show_index_entry(&entry);
                }
            }
        }
    }

    pub fn open_wmts_form(&mut self) {
        self.wmts_form = Some(WmtsForm::default());
    }

    pub fn wmts_dialog(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.wmts_form else { return };
        if let Some(receiver) = &form.loading {
            match receiver.try_recv() {
                Ok(Ok(layers)) => {
                    form.error = layers.is_empty().then(|| tr!("No layer of this server is in Web Mercator (EPSG:3857)").to_string());
                    (form.layers, form.layer, form.style, form.loading) = (layers, 0, 0, None);
                }
                Ok(Err(error)) => (form.error, form.loading) = (Some(error), None),
                Err(_) => ctx.request_repaint_after(Duration::from_millis(200)),
            }
        }
        let (mut add_clicked, mut cancel_clicked) = (false, false);
        let (_, close_clicked) = dialog::modal(ctx, "wmts_source", 460.0, DialogHeader::new(tr!("Add WMTS source")).icon(crate::icons::icon!("imagery"), dialog::ICON_BLUE), |ui| {
            dialog::body(ui, |ui| {
                dialog::label(ui, tr!("Server address (GetCapabilities)"));
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(form.loading.is_none() && form.url.starts_with("http"), egui::Button::new(tr!("Read layers"))).clicked() {
                            (form.loading, form.error, form.layers) = (Some(load_wmts(form.url.trim().to_string())), None, Vec::new());
                        }
                        ui.add(egui::TextEdit::singleline(&mut form.url).font(egui::TextStyle::Monospace).hint_text("https://data.geopf.fr/wmts").desired_width(ui.available_width()));
                    });
                });
                if form.loading.is_some() {
                    dialog::hint(ui, tr!("Reading the server's layers…"));
                }
                if let Some(error) = &form.error {
                    dialog::error_line(ui, error);
                }
                if !form.layers.is_empty() {
                    ui.add_space(6.0);
                    dialog::label(ui, tr!("Layer"));
                    egui::ComboBox::from_id_salt("wmts_layer").width(ui.available_width()).selected_text(&form.layers[form.layer].title).show_ui(ui, |ui| {
                        for (i, layer) in form.layers.iter().enumerate() {
                            if ui.selectable_label(form.layer == i, &layer.title).clicked() {
                                (form.layer, form.style) = (i, 0);
                            }
                        }
                    });
                    let styles = &form.layers[form.layer].urls_by_style;
                    if styles.len() > 1 {
                        dialog::label(ui, tr!("Style"));
                        egui::ComboBox::from_id_salt("wmts_style").selected_text(&styles[form.style.min(styles.len() - 1)].0).show_ui(ui, |ui| {
                            for (i, (style, _)) in styles.iter().enumerate() {
                                ui.selectable_value(&mut form.style, i, style);
                            }
                        });
                    }
                    dialog::hint(ui, tr!("Only layers in Web Mercator (EPSG:3857) are listed."));
                }
                dialog::hint(ui, tr!("Only add sources whose licence allows mapping for OSM."));
            });
            dialog::footer(ui, |ui| {
                cancel_clicked = dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape));
                add_clicked = dialog::button(ui, tr!("Add"), ButtonKind::Primary, !form.layers.is_empty()).clicked();
            });
        });
        if add_clicked {
            let layer = &form.layers[form.layer];
            let (_, url) = &layer.urls_by_style[form.style.min(layer.urls_by_style.len() - 1)];
            let (title, url, max_zoom) = (layer.title.clone(), url.clone(), layer.max_zoom);
            let source_index = self.imagery.add_custom(&title, &url, max_zoom);
            self.imagery.active = Some(source_index);
            self.imagery.visible = true;
        }
        if add_clicked || cancel_clicked || close_clicked {
            self.wmts_form = None;
        }
    }
}
