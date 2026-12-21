//! Measurement mode and the "Measured values" panel, after JOSM's measurement plugin: left clicks lay a path,
//! right click removes its last point; the panel gives that path's length and the length, area, radius and
//! angle of the selection.

use crate::app::App;
use egui::{Color32, PointerButton, Pos2, Stroke, Ui};
use i18n::tr;
use osm::{DataSet, Primitive};

/// JOSM's LatLon.greatCircleDistance radius (WGS84 semi-major axis).
const EARTH_RADIUS: f64 = 6_378_137.0;
/// The plugin's local projection for areas.
const AREA_EARTH_RADIUS: f64 = 6_367_000.0;
/// The plugin draws its path in green.
const PATH_COLOR: Color32 = Color32::from_rgb(0, 255, 0);

/// Great-circle distance in metres between two Mercator points.
fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let ((lat1, lon1), (lat2, lon2)) = (osm::mercator_to_latlon(a), osm::mercator_to_latlon(b));
    let (lat1, lat2) = (lat1.to_radians(), lat2.to_radians());
    let half_dlat = (lat2 - lat1) / 2.0;
    let half_dlon = (lon2 - lon1).to_radians() / 2.0;
    let h = half_dlat.sin().powi(2) + lat1.cos() * lat2.cos() * half_dlon.sin().powi(2);
    2.0 * EARTH_RADIUS * h.sqrt().min(1.0).asin()
}

/// Heading from `a` to `b`, degrees clockwise from north (the plugin's angleBetween, -180..180).
fn heading(a: [f64; 2], b: [f64; 2]) -> f64 {
    let ((lat1, lon1), (lat2, lon2)) = (osm::mercator_to_latlon(a), osm::mercator_to_latlon(b));
    let (lat1, lat2, dlon) = (lat1.to_radians(), lat2.to_radians(), (lon2 - lon1).to_radians());
    (lat2.cos() * dlon.sin()).atan2(lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos()).to_degrees()
}

/// Area in m² of a closed ring of Mercator points (the plugin's shoelace on a local projection).
fn ring_area(points: &[[f64; 2]]) -> f64 {
    let projected = |point: [f64; 2]| {
        let (lat, lon) = osm::mercator_to_latlon(point);
        let metres_per_degree = std::f64::consts::PI * AREA_EARTH_RADIUS / 180.0;
        (lat * metres_per_degree, lon * metres_per_degree * lat.to_radians().cos())
    };
    let doubled: f64 = points
        .windows(2)
        .map(|pair| {
            let ((x1, y1), (x2, y2)) = (projected(pair[0]), projected(pair[1]));
            x2 * y1 - y2 * x1
        })
        .sum();
    (doubled / 2.0).abs()
}

pub fn path_length(path: &[[f64; 2]]) -> f64 {
    path.windows(2).map(|pair| distance(pair[0], pair[1])).sum()
}

/// What the panel shows for the selection: length (m), area (m²), radius (m), angle (degrees).
#[derive(Default, Debug, PartialEq)]
pub struct SelectionValues {
    pub length: f64,
    pub area: f64,
    pub radius: f64,
    pub angle: f64,
}

/// As the plugin: ways first; else the nodes in selection order; else the multipolygons' area.
pub fn selection_values(dataset: &DataSet, selection: &[Primitive]) -> SelectionValues {
    let position = |node: u32| dataset.nodes[node as usize].pos;
    let mut values = SelectionValues::default();
    let ways: Vec<u32> = selection.iter().filter_map(|prim| if let Primitive::Way(way) = *prim { Some(way) } else { None }).collect();
    if !ways.is_empty() {
        for &way in &ways {
            let points: Vec<[f64; 2]> = dataset.ways[way as usize].nodes.iter().map(|&node| position(node)).collect();
            for pair in points.windows(2) {
                values.length += distance(pair[0], pair[1]);
                values.angle = heading(pair[0], pair[1]);
            }
            if dataset.ways[way as usize].is_closed() {
                values.area += ring_area(&points);
            }
        }
        if ways.len() == 1 && values.area > 0.0 {
            values.radius = values.length / std::f64::consts::TAU;
        }
        return values;
    }
    let nodes: Vec<[f64; 2]> = selection.iter().filter_map(|prim| if let Primitive::Node(node) = *prim { Some(position(node)) } else { None }).collect();
    if !nodes.is_empty() {
        for pair in nodes.windows(2) {
            values.length += distance(pair[0], pair[1]);
            values.angle = heading(pair[0], pair[1]);
        }
        return values;
    }
    for &prim in selection {
        let Primitive::Relation(relation) = prim else { continue };
        if !matches!(dataset.tag(prim, "type"), Some("multipolygon" | "boundary")) {
            continue;
        }
        for (ring, outer) in osm::multipolygon_rings(dataset, relation) {
            let mut points: Vec<[f64; 2]> = ring.iter().map(|&node| position(node)).collect();
            points.push(points[0]);
            values.area += if outer { ring_area(&points) } else { -ring_area(&points) };
        }
    }
    values
}

/// "12.345 m", "1.234 km": JOSM's metric distance text, 3 decimals.
fn distance_text(metres: f64) -> String {
    if metres >= 1000.0 {
        tr!("{value} km", value = i18n::format_decimal(metres / 1000.0, 3))
    } else {
        tr!("{value} m", value = i18n::format_decimal(metres, 3))
    }
}

fn area_text(square_metres: f64) -> String {
    if square_metres >= 1_000_000.0 {
        tr!("{value} km²", value = i18n::format_decimal(square_metres / 1_000_000.0, 3))
    } else {
        tr!("{value} m²", value = i18n::format_decimal(square_metres, 3))
    }
}

impl App {
    /// Measurement mode: left click adds a point to the path, right click removes the last one.
    pub fn measurement_mode(&mut self, response: &egui::Response) {
        if response.clicked_by(PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                self.measurement_path.push(self.view.latlon_to_mercator(pointer));
            }
        }
        if response.clicked_by(PointerButton::Secondary) {
            self.measurement_path.pop();
        }
        let length = path_length(&self.measurement_path);
        self.map.measure = Some(tr!("dist. {length} m", length = i18n::format_decimal(length, 1)));
    }
}

/// The path, drawn whatever the mode, as the plugin's layer.
pub fn draw_path(app: &App, painter: &egui::Painter) {
    let points: Vec<Pos2> = app.measurement_path.iter().map(|&point| app.view.to_screen(point)).collect();
    if points.len() > 1 {
        painter.add(egui::Shape::line(points.clone(), Stroke::new(1.0_f32, PATH_COLOR)));
    }
    for point in points {
        painter.circle_stroke(point, 2.0, Stroke::new(1.0_f32, PATH_COLOR));
    }
}

pub fn panel(app: &mut App, ui: &mut Ui) {
    let selected = app.layer().map(|layer| selection_values(&layer.dataset, &layer.selection)).unwrap_or_default();
    egui::Grid::new("measured_values").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
        let rows = [
            (tr!("Path Length"), distance_text(path_length(&app.measurement_path)), None),
            (tr!("Selection Length"), distance_text(selected.length), None),
            (tr!("Selection Area"), area_text(selected.area), None),
            (tr!("Selection Radius"), distance_text(selected.radius), None),
            (tr!("Angle"), format!("{} °", i18n::format_decimal(selected.angle, 1)), Some(tr!("Angle between two selected Nodes"))),
        ];
        for (label, value, tooltip) in rows {
            let label_response = ui.label(label);
            if let Some(tooltip) = tooltip {
                label_response.on_hover_text(tooltip);
            }
            ui.label(egui::RichText::new(value).monospace());
            ui.end_row();
        }
    });
    if ui.button(tr!("Reset")).on_hover_text(tr!("Reset current measurement results and delete measurement path.")).clicked() {
        app.measurement_path.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_100_metre_square_measures_400_m_and_10000_m2() {
        // 100 m in latitude degrees, and in longitude degrees at 45°
        let dlat = 100.0 / (std::f64::consts::PI * EARTH_RADIUS / 180.0);
        let dlon = dlat / 45f64.to_radians().cos();
        let corners = [(45.0, 3.0), (45.0, 3.0 + dlon), (45.0 + dlat, 3.0 + dlon), (45.0 + dlat, 3.0), (45.0, 3.0)];
        let xml: String = corners[..4].iter().enumerate().map(|(i, (lat, lon))| format!("<node id='{}' version='1' lat='{lat}' lon='{lon}'/>", i + 1)).collect::<String>()
            + "<way id='10' version='1'><nd ref='1'/><nd ref='2'/><nd ref='3'/><nd ref='4'/><nd ref='1'/></way>";
        let dataset = osm::read_osm(&format!("<osm>{xml}</osm>")).unwrap();
        let values = selection_values(&dataset, &[Primitive::Way(0)]);
        assert!((values.length - 400.0).abs() < 1.0, "{values:?}");
        assert!((values.area - 10_000.0).abs() < 150.0, "{values:?}");
        assert!((values.radius - 400.0 / std::f64::consts::TAU).abs() < 0.5);
        assert!((values.angle - 180.0).abs() < 0.1 || (values.angle + 180.0).abs() < 0.1, "last side heads south: {values:?}");
        let two_nodes = selection_values(&dataset, &[Primitive::Node(0), Primitive::Node(1)]);
        assert!((two_nodes.length - 100.0).abs() < 0.5 && (two_nodes.angle - 90.0).abs() < 0.1, "{two_nodes:?}");
    }
}
