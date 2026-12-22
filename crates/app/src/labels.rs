//! Text and symbols over the map, from zoom ~16: street names along their longest visible segment, names
//! of areas and points, house numbers, point-of-interest icons and one-way arrows. Labels are placed
//! greedily by importance and never overlap (a coarse screen grid keeps the check cheap).

use crate::icons::icon;
use crate::view::View;
use egui::{epaint::TextShape, Color32, FontId, ImageSource, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use osm::{DataSet, Primitive};

/// Labels appear below this many real metres per point (about zoom 16).
const LABEL_MAX_METRES_PER_POINT: f64 = 2.4;
/// Icons and house numbers below this (about zoom 17).
const ICON_MAX_METRES_PER_POINT: f64 = 1.2;

/// Halo offsets around a label, one pixel in each of the 8 directions.
const HALO_OFFSETS: [Vec2; 8] = [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0)];

/// Label colours: light on the dark JOSM map, carto's dark text on white halos on the preview map.
struct LabelPalette {
    street: Color32,
    major_road: Color32,
    area: Color32,
    vegetation: Color32,
    water: Color32,
    house_number: Color32,
    halo: Color32,
    oneway_arrow: Color32,
}

fn label_palette() -> LabelPalette {
    let rgb = Color32::from_rgb;
    match crate::style::theme() {
        crate::style::Theme::Josm => LabelPalette {
            street: rgb(0xc4, 0xc9, 0xd0),
            major_road: rgb(0xe2, 0xd2, 0xb4),
            area: rgb(0xb9, 0xaa, 0xa1),
            vegetation: rgb(0x8f, 0xbf, 0x95),
            water: rgb(0x7d, 0x9f, 0xcf),
            house_number: rgb(0x8f, 0x95, 0x9e),
            halo: rgb(0x13, 0x15, 0x18),
            oneway_arrow: Color32::from_rgba_unmultiplied(230, 232, 236, 210),
        },
        crate::style::Theme::Carto => LabelPalette {
            street: rgb(0x22, 0x22, 0x22),
            major_road: rgb(0x22, 0x22, 0x22),
            area: rgb(0x55, 0x55, 0x55),
            vegetation: rgb(0x24, 0x6a, 0x33),
            water: rgb(0x4d, 0x80, 0xb3),
            house_number: rgb(0x66, 0x66, 0x66),
            halo: Color32::from_rgba_unmultiplied(255, 255, 255, 200),
            oneway_arrow: rgb(0x80, 0x80, 0x80),
        },
    }
}

/// Screen boxes already used by labels, bucketed in 64-point cells.
struct OccupiedBoxes {
    by_cell: ahash::AHashMap<(i32, i32), Vec<Rect>>,
}

impl OccupiedBoxes {
    fn cells_covering(rect: Rect) -> impl Iterator<Item = (i32, i32)> {
        let cell = |coordinate: f32| (coordinate / 64.0).floor() as i32;
        let (x0, x1, y0, y1) = (cell(rect.min.x), cell(rect.max.x), cell(rect.min.y), cell(rect.max.y));
        (x0..=x1).flat_map(move |x| (y0..=y1).map(move |y| (x, y)))
    }

    /// Claims `rect` if nothing overlaps it.
    fn claim(&mut self, rect: Rect) -> bool {
        if Self::cells_covering(rect).any(|cell| self.by_cell.get(&cell).is_some_and(|boxes| boxes.iter().any(|other| other.intersects(rect)))) {
            return false;
        }
        for cell in Self::cells_covering(rect) {
            self.by_cell.entry(cell).or_default().push(rect);
        }
        true
    }
}

/// Text with a halo, rotated by `angle` around its centre `center`. Returns false when it does not fit.
fn draw_halo_text(painter: &Painter, occupied: &mut OccupiedBoxes, center: Pos2, angle: f32, text: &str, font: FontId, color: Color32) -> bool {
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    let size = galley.size();
    let rotation = egui::emath::Rot2::from_angle(angle);
    let half_diagonal = rotation * (size / 2.0);
    // box of the rotated text, a little padded
    let (half_width, half_height) = ((angle.cos().abs() * size.x + angle.sin().abs() * size.y) / 2.0, (angle.sin().abs() * size.x + angle.cos().abs() * size.y) / 2.0);
    if !occupied.claim(Rect::from_center_size(center, Vec2::new(half_width * 2.0 + 4.0, half_height * 2.0 + 2.0))) {
        return false;
    }
    let top_left = center - half_diagonal;
    let halo = label_palette().halo;
    for offset in HALO_OFFSETS {
        painter.add(TextShape::new(top_left + offset, galley.clone(), halo).with_override_text_color(halo).with_angle(angle));
    }
    painter.add(TextShape::new(top_left, galley, color).with_angle(angle));
    true
}

/// Symbol of a point of interest (openstreetmap-carto's, else one of ours) and its colour: carto's
/// categories, lightened for the dark map.
fn poi_symbol(dataset: &DataSet, prim: Primitive) -> Option<(ImageSource<'static>, Color32)> {
    poi_for(&|key| dataset.tag(prim, key))
}

/// `poi_symbol` of the nodes met so far, kept while the data and the theme stay the same: looking a symbol up for
/// every node on screen took most of the time of a frame.
#[derive(Default)]
pub struct SymbolCache {
    /// Layer uid, `DataSet::version`, theme.
    key: Option<(String, u64, crate::style::Theme)>,
    symbols: ahash::AHashMap<Primitive, Option<(ImageSource<'static>, Color32)>>,
}

/// `poi_symbol` from a tag lookup (`tag_value(key)`), so objects that are not in a data set can use it.
pub fn poi_for<'a>(tag_value: &dyn Fn(&str) -> Option<&'a str>) -> Option<(ImageSource<'static>, Color32)> {
    let rgb = Color32::from_rgb;
    // brightened for the dark map; carto's own colours on the preview map
    let [gastro, health, transport, shop, leisure, amenity, grey, office] = match crate::style::theme() {
        crate::style::Theme::Josm => [rgb(0xe8, 0xa0, 0x4a), rgb(0xef, 0x6b, 0x6b), rgb(0x4f, 0xb3, 0xec), rgb(0xd0, 0x7a, 0xd0), rgb(0x6c, 0xcf, 0x7a), rgb(0xc9, 0xa0, 0x6a), rgb(0xa0, 0xa4, 0xaa), rgb(0x8a, 0xa2, 0xe0)],
        crate::style::Theme::Carto => [rgb(0xc7, 0x74, 0x00), rgb(0xbf, 0x00, 0x00), rgb(0x00, 0x92, 0xda), rgb(0xac, 0x39, 0xac), rgb(0x0e, 0x85, 0x17), rgb(0x73, 0x4a, 0x08), rgb(0x66, 0x66, 0x66), rgb(0x48, 0x63, 0xa0)],
    };
    // symbols are named "key/value", sorted for binary search
    let carto_symbol = |name: &str| crate::carto_symbols::SYMBOLS.binary_search_by(|entry| entry.0.cmp(name)).ok().map(|index| crate::carto_symbols::SYMBOLS[index].1.clone());
    // tag values whose symbol has another name
    let renamed = match (tag_value("amenity"), tag_value("highway")) {
        (Some("place_of_worship"), _) => tag_value("religion").map(|religion| format!("religion/{religion}")).filter(|name| carto_symbol(name).is_some()).or(Some("amenity/place_of_worship".into())),
        (Some("bicycle_rental"), _) => Some("amenity/rental_bicycle".into()),
        (Some("car_rental"), _) => Some("amenity/rental_car".into()),
        (Some("clinic"), _) => Some("amenity/doctors".into()),
        (Some("kindergarten" | "school" | "college" | "university"), _) => None,
        (_, Some("traffic_signals")) => Some("highway/traffic_light".into()),
        _ => None,
    };
    let symbol_name = renamed.or_else(|| {
        ["amenity", "shop", "tourism", "leisure", "historic", "man_made", "highway", "natural", "barrier", "office"]
            .iter()
            .find_map(|key| tag_value(key).map(|value| format!("{key}/{value}")).filter(|name| carto_symbol(name).is_some()))
    });
    if let Some(symbol_name) = symbol_name {
        let (category, value) = symbol_name.split_once('/').unwrap_or(("", ""));
        let color = match category {
            "shop" => shop,
            "leisure" => leisure,
            "man_made" | "barrier" | "religion" => grey,
            "office" => office,
            "highway" => transport,
            "tourism" if matches!(value, "hotel" | "hostel" | "motel" | "guest_house" | "apartment" | "chalet" | "camping" | "caravan_park" | "alpinehut" | "wilderness_hut") => transport,
            "amenity" if matches!(value, "restaurant" | "fast_food" | "cafe" | "bar" | "pub" | "biergarten" | "ice_cream") => gastro,
            "amenity" if matches!(value, "pharmacy" | "hospital" | "doctors" | "dentist" | "veterinary") => health,
            "amenity" if value.starts_with("parking") || value.starts_with("rental") || matches!(value, "fuel" | "charging_station" | "bicycle_parking" | "motorcycle_parking" | "bus_station" | "taxi" | "ferry" | "car_wash") => transport,
            _ => amenity,
        };
        return carto_symbol(&symbol_name).map(|symbol| (symbol, color));
    }
    // what carto draws without a symbol (a dot, or nothing): our own icons, on the editing map only
    if crate::style::theme() == crate::style::Theme::Carto {
        return None;
    }
    Some(match (tag_value("amenity"), tag_value("highway"), tag_value("shop"), tag_value("natural")) {
        (Some("school" | "kindergarten" | "college" | "university"), ..) => (icon!("school"), amenity),
        (_, Some("crossing"), ..) => (icon!("crossing"), grey),
        (_, Some("stop"), ..) => (icon!("stop"), health),
        (_, Some("street_lamp"), ..) => (icon!("street-lamp"), grey),
        (_, _, Some(_), _) => (icon!("shop"), shop),
        (.., Some("tree")) => (icon!("tree"), leisure),
        _ if tag_value("railway") == Some("tram_stop") => (icon!("tram"), transport),
        _ if tag_value("public_transport") == Some("platform") => (icon!("bus-stop"), transport),
        _ if tag_value("entrance").is_some() => (icon!("entrance"), grey),
        _ if tag_value("barrier").is_some() => (icon!("barrier"), grey),
        _ if tag_value("amenity").is_some() || tag_value("tourism").is_some() || tag_value("leisure").is_some() || tag_value("office").is_some() || tag_value("craft").is_some() => (icon!("poi"), amenity),
        _ => return None,
    })
}

/// 1 when traffic goes the way's direction, -1 against it, 0 both ways.
fn oneway_direction(dataset: &DataSet, prim: Primitive) -> i8 {
    match dataset.tag(prim, "oneway") {
        Some("yes" | "true" | "1") => 1,
        Some("-1" | "reverse") => -1,
        Some("no" | "false" | "0") => 0,
        _ if dataset.tag(prim, "junction") == Some("roundabout") || matches!(dataset.tag(prim, "highway"), Some("motorway" | "motorway_link")) => 1,
        _ => 0,
    }
}

/// Chevrons along a one-way road, every 90 points, pointing the way traffic goes.
fn oneway_arrows(painter: &Painter, points: &[Pos2], direction: i8) {
    if crate::style::theme() == crate::style::Theme::Carto {
        return carto_oneway_arrows(painter, points, direction);
    }
    let stroke = Stroke::new(1.4_f32, label_palette().oneway_arrow);
    let mut until_next = 45.0f32;
    for segment in points.windows(2) {
        let (a, b) = (segment[0], segment[1]);
        let length = (b - a).length();
        if length < 1.0 {
            continue;
        }
        let forward = (b - a) / length * direction as f32;
        let normal = Vec2::new(-forward.y, forward.x);
        let mut distance = until_next;
        while distance < length {
            let center = a + (b - a) * (distance / length);
            if painter.clip_rect().contains(center) {
                let tip = center + forward * 3.5;
                painter.add(Shape::line(vec![tip - forward * 6.0 + normal * 3.5, tip, tip - forward * 6.0 - normal * 3.5], stroke));
            }
            distance += 90.0;
        }
        until_next = distance - length;
    }
}

/// openstreetmap-carto's one-way marks: a small arrow (shaft and head) every 180 pixels.
fn carto_oneway_arrows(painter: &Painter, points: &[Pos2], direction: i8) {
    let color = Color32::from_rgb(0x55, 0x55, 0x55);
    let mut until_next = 90.0f32;
    for segment in points.windows(2) {
        let (a, b) = (segment[0], segment[1]);
        let length = (b - a).length();
        if length < 1.0 {
            continue;
        }
        let forward = (b - a) / length * direction as f32;
        let normal = Vec2::new(-forward.y, forward.x);
        let mut distance = until_next;
        while distance < length {
            let center = a + (b - a) * (distance / length);
            if painter.clip_rect().contains(center) {
                let tip = center + forward * 5.0;
                painter.line_segment([center - forward * 5.0, tip - forward * 2.0], Stroke::new(1.0_f32, color));
                painter.add(Shape::convex_polygon(vec![tip, tip - forward * 4.0 + normal * 2.0, tip - forward * 4.0 - normal * 2.0], color, Stroke::NONE));
            }
            distance += 180.0;
        }
        until_next = distance - length;
    }
}

/// Zoom from which openstreetmap.org shows this point's symbol (0 when it has no zoom rule).
fn carto_min_zoom(dataset: &DataSet, prim: Primitive) -> f32 {
    let table = crate::carto_style::POI_MINZOOM;
    let mut min_zoom = 0u8;
    for &(key, value) in &dataset.tags(prim).0 {
        let tag = format!("{}/{}", dataset.strings.str(key), dataset.strings.str(value));
        if let Ok(index) = table.binary_search_by(|entry| entry.0.cmp(tag.as_str())) {
            min_zoom = min_zoom.max(table[index].1);
        }
    }
    min_zoom as f32
}

/// A point's name as carto sets it: wrapped near 45 pixels, lines centred, under the symbol.
fn draw_wrapped_name(painter: &Painter, occupied: &mut OccupiedBoxes, top: Pos2, text: &str, font: FontId, color: Color32) -> bool {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, color, 45.0);
    job.halign = egui::Align::Center;
    let galley = painter.layout_job(job);
    let text_rect = galley.rect;
    let position = top - Vec2::new(text_rect.center().x, text_rect.min.y);
    let screen_rect = text_rect.translate(position.to_vec2());
    if !occupied.claim(screen_rect.expand2(Vec2::new(2.0, 1.0))) {
        return false;
    }
    let halo = label_palette().halo;
    for offset in HALO_OFFSETS {
        painter.add(TextShape::new(position + offset, galley.clone(), halo).with_override_text_color(halo));
    }
    painter.add(TextShape::new(position, galley, color));
    true
}

pub fn draw(painter: &Painter, view: &View, layer: &crate::app::Layer, symbol_cache: &mut SymbolCache) {
    let dataset = &layer.dataset;
    let metres_per_point = view.metres_per_point();
    if metres_per_point > LABEL_MAX_METRES_PER_POINT || crate::style::wireframe() {
        return;
    }
    let cache_key = Some((layer.uid.clone(), dataset.version, crate::style::theme()));
    if symbol_cache.key != cache_key {
        *symbol_cache = SymbolCache { key: cache_key, ..Default::default() };
    }
    let palette = label_palette();
    let visible_bbox = view.visible();
    // also objects just off screen, whose labels can reach into it
    let margin = 200.0 * view.mercator_metres_per_point();
    let found: Vec<Primitive> = dataset
        .query([visible_bbox[0] - margin, visible_bbox[1] - margin, visible_bbox[2] + margin, visible_bbox[3] + margin])
        .filter(|&prim| crate::filters::visibility(dataset, prim) != crate::filters::Visibility::Hidden)
        .collect();
    let mut occupied = OccupiedBoxes { by_cell: Default::default() };
    // the scale bar and the credits stay readable
    let clip = painter.clip_rect();
    occupied.claim(Rect::from_min_size(clip.min, Vec2::new(150.0, 44.0)));
    occupied.claim(Rect::from_min_max(clip.right_bottom() - Vec2::new(480.0, 36.0), clip.right_bottom()));
    let way_screen_points = |way: u32| -> Vec<Pos2> { dataset.ways[way as usize].nodes.iter().map(|&node| view.to_screen(dataset.nodes[node as usize].pos)).collect() };
    let road_rank = |prim: Primitive| match dataset.tag(prim, "highway") {
        Some("motorway" | "trunk" | "primary") => 0,
        Some("secondary" | "tertiary") => 1,
        Some("residential" | "unclassified" | "living_street" | "pedestrian" | "service") => 2,
        Some(_) => 3,
        None => 4,
    };
    let mut ways: Vec<u32> = found.iter().filter_map(|prim| if let Primitive::Way(way) = *prim { Some(way) } else { None }).collect();
    ways.sort_by_key(|&way| road_rank(Primitive::Way(way)));

    // one-way arrows under the text
    for &way in &ways {
        let direction = oneway_direction(dataset, Primitive::Way(way));
        if direction != 0 && dataset.tag(Primitive::Way(way), "highway").is_some() {
            oneway_arrows(painter, &way_screen_points(way), direction);
        }
    }
    // street names along their longest visible segment
    let street_font = FontId::proportional(11.0);
    for &way in &ways {
        let prim = Primitive::Way(way);
        let (Some(name), Some(_)) = (dataset.tag(prim, "name"), dataset.tag(prim, "highway")) else { continue };
        if dataset.ways[way as usize].is_closed() && dataset.tag(prim, "area") == Some("yes") {
            continue;
        }
        let points = way_screen_points(way);
        // longest nearly straight run of segments (turns under 20°): a curving street still gets its name
        let mut longest_run: Option<(f32, Pos2, Pos2)> = None;
        let mut i = 0;
        while i + 1 < points.len() {
            let (mut j, mut run_length) = (i + 1, (points[i + 1] - points[i]).length());
            let run_angle = (points[i + 1] - points[i]).angle();
            while j + 1 < points.len() {
                let angle_change = (points[j + 1] - points[j]).angle() - run_angle;
                let turn = (angle_change.sin()).atan2(angle_change.cos()).abs();
                if turn > 20f32.to_radians() {
                    break;
                }
                run_length += (points[j + 1] - points[j]).length();
                j += 1;
            }
            let midpoint = points[i].lerp(points[j], 0.5);
            if painter.clip_rect().contains(midpoint) && longest_run.is_none_or(|longest| run_length > longest.0) {
                longest_run = Some((run_length, points[i], points[j]));
            }
            i = j;
        }
        let Some((run_length, run_start, run_end)) = longest_run else { continue };
        let text_width = painter.layout_no_wrap(name.to_string(), street_font.clone(), palette.street).size().x;
        if run_length < text_width + 16.0 {
            continue;
        }
        let mut angle = (run_end.y - run_start.y).atan2(run_end.x - run_start.x);
        // never upside down
        if angle > std::f32::consts::FRAC_PI_2 {
            angle -= std::f32::consts::PI;
        } else if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        let color = if road_rank(prim) == 0 { palette.major_road } else { palette.street };
        draw_halo_text(painter, &mut occupied, run_start.lerp(run_end, 0.5), angle, name, street_font.clone(), color);
    }
    // points: icon, then the name under it
    let show_icons = metres_per_point <= ICON_MAX_METRES_PER_POINT;
    let small_font = FontId::proportional(10.0);
    let carto_theme = crate::style::theme() == crate::style::Theme::Carto;
    let zoom = view.zoom_step as f32 / crate::view::STEPS_PER_LEVEL as f32;
    for &prim in &found {
        let Primitive::Node(node) = prim else { continue };
        if dataset.tags(prim).is_empty() {
            continue;
        }
        let center = view.to_screen(dataset.nodes[node as usize].pos);
        if !painter.clip_rect().contains(center) {
            continue;
        }
        let mut name_top = center + Vec2::new(0.0, 8.0);
        if carto_theme && dataset.tag(prim, "natural") == Some("tree") {
            // openstreetmap.org draws trees as canopy discs (and a trunk dot from z18), not icons
            let width_at_zoom = |row: &[f32; 21]| {
                let (lower_level, fraction) = (zoom.floor().clamp(0.0, 20.0) as usize, zoom.fract());
                row[lower_level] * (1.0 - fraction) + row[(lower_level + 1).min(20)] * fraction
            };
            let canopy_diameter = width_at_zoom(&crate::carto_style::WIDTHS[crate::carto_style::TREE]);
            painter.circle_filled(center, canopy_diameter / 2.0, Color32::from_rgba_unmultiplied(144, 193, 123, 153));
            if zoom >= 18.0 {
                let trunk_diameter = if zoom >= 19.0 { 3.0 } else { 2.0 };
                painter.circle_filled(center, trunk_diameter / 2.0, Color32::from_rgba_unmultiplied(0x6b, 0x8d, 0x5e, 102));
            }
            continue;
        }
        let mut name_color = palette.area;
        if carto_theme && carto_min_zoom(dataset, prim) > zoom {
            continue;
        }
        if let (true, Some((symbol, color))) = (show_icons, symbol_cache.symbols.entry(prim).or_insert_with(|| poi_symbol(dataset, prim)).clone()) {
            if occupied.claim(Rect::from_center_size(center, Vec2::splat(16.0))) {
                crate::icons::paint_with(painter, symbol, Rect::from_center_size(center, Vec2::splat(14.0)), color);
                name_top = center + Vec2::new(0.0, 17.0);
                name_color = color;
            }
        } else if carto_theme && show_icons && (dataset.tag(prim, "shop").is_some() || dataset.tag(prim, "office").is_some()) {
            // carto marks shops and offices it has no symbol for with a dot
            let dot_color = if dataset.tag(prim, "shop").is_some() { Color32::from_rgb(0xac, 0x39, 0xac) } else { Color32::from_rgb(0x48, 0x63, 0xa0) };
            if occupied.claim(Rect::from_center_size(center, Vec2::splat(7.0))) {
                painter.circle_filled(center, 3.0, dot_color);
                name_top = center + Vec2::new(0.0, 6.0);
                name_color = dot_color;
            }
        }
        if let (true, Some(name)) = (carto_theme, dataset.tag(prim, "name")) {
            // carto's names are its symbol's colour, wrapped and centred under it; no symbol, no name
            if name_color == palette.area {
                continue;
            }
            draw_wrapped_name(painter, &mut occupied, name_top - Vec2::new(0.0, 4.0), name, small_font.clone(), name_color);
        } else if let Some(name) = dataset.tag(prim, "name") {
            draw_halo_text(painter, &mut occupied, name_top, 0.0, name, small_font.clone(), palette.area);
        } else if let (true, Some(house_number)) = (show_icons, dataset.tag(prim, "addr:housenumber")) {
            draw_halo_text(painter, &mut occupied, center, 0.0, house_number, small_font.clone(), palette.house_number);
        }
    }
    // areas: name (or house number) in the middle, when the area is wide enough on screen
    for &way in &ways {
        let prim = Primitive::Way(way);
        if !dataset.ways[way as usize].is_closed() || dataset.tag(prim, "highway").is_some() {
            continue;
        }
        let label = dataset.tag(prim, "name").or_else(|| if show_icons { dataset.tag(prim, "addr:housenumber") } else { None });
        let Some(label) = label else { continue };
        let Some(bbox) = dataset.way_bbox(way) else { continue };
        let screen_rect = Rect::from_two_pos(view.to_screen([bbox[0], bbox[1]]), view.to_screen([bbox[2], bbox[3]]));
        let font = if dataset.tag(prim, "name").is_some() { small_font.clone() } else { FontId::proportional(9.5) };
        let text_width = painter.layout_no_wrap(label.to_string(), font.clone(), palette.area).size().x;
        if screen_rect.width() < text_width * 0.9 || screen_rect.height() < 12.0 || !painter.clip_rect().contains(screen_rect.center()) {
            continue;
        }
        let color = match (dataset.tag(prim, "leisure"), dataset.tag(prim, "landuse"), dataset.tag(prim, "natural"), dataset.tag(prim, "water")) {
            (Some("park" | "garden" | "pitch" | "playground"), ..) | (_, Some("grass" | "forest" | "meadow" | "village_green"), ..) | (_, _, Some("wood" | "scrub" | "grassland"), _) => palette.vegetation,
            (_, _, Some("water"), _) | (.., Some(_)) => palette.water,
            _ if dataset.tag(prim, "name").is_none() => palette.house_number,
            _ => palette.area,
        };
        // centre of the outline's vertices: inside for the compact shapes buildings usually are
        let way_data = &dataset.ways[way as usize];
        let vertex_count = (way_data.nodes.len() - 1).max(1) as f64;
        let vertex_centre = way_data.nodes[..way_data.nodes.len() - 1]
            .iter()
            .fold([0.0, 0.0], |sum, &node| [sum[0] + dataset.nodes[node as usize].pos[0] / vertex_count, sum[1] + dataset.nodes[node as usize].pos[1] / vertex_count]);
        draw_halo_text(painter, &mut occupied, view.to_screen(vertex_centre), 0.0, label, font, color);
    }
}
