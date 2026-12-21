//! GPX files as layers that are only shown: tracks, routes and waypoints drawn under the data, never edited
//! nor uploaded.

use crate::view::View;
use anyhow::{Context, Result};
use egui::{Color32, Pos2, Shape, Stroke};
use quick_xml::events::Event;

const TRACK_COLOUR: Color32 = Color32::from_rgb(255, 90, 220);

pub struct GpxLayer {
    pub name: String,
    pub visible: bool,
    /// Track segments and routes, in Mercator metres.
    pub lines: Vec<Vec<[f64; 2]>>,
    /// Position (Mercator metres) and name.
    pub waypoints: Vec<([f64; 2], String)>,
}

impl GpxLayer {
    pub fn point_count(&self) -> usize {
        self.lines.iter().map(Vec::len).sum::<usize>() + self.waypoints.len()
    }

    /// Mercator box [minx, miny, maxx, maxy] of everything in the file, None when it holds no point.
    pub fn bbox(&self) -> Option<[f64; 4]> {
        let mut points = self.lines.iter().flatten().chain(self.waypoints.iter().map(|(position, _)| position));
        let first = *points.next()?;
        Some(points.fold([first[0], first[1], first[0], first[1]], |bbox, point| [bbox[0].min(point[0]), bbox[1].min(point[1]), bbox[2].max(point[0]), bbox[3].max(point[1])]))
    }
}

pub fn read(path: &std::path::Path) -> Result<GpxLayer> {
    let text = std::fs::read_to_string(path)?;
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let (lines, waypoints) = parse(&text)?;
    Ok(GpxLayer { name, visible: true, lines, waypoints })
}

type Parsed = (Vec<Vec<[f64; 2]>>, Vec<([f64; 2], String)>);

fn parse(text: &str) -> Result<Parsed> {
    let mut reader = quick_xml::Reader::from_str(text);
    let (mut lines, mut waypoints): Parsed = Default::default();
    // inside <wpt>, and inside its <name>
    let (mut in_waypoint, mut in_waypoint_name) = (false, false);
    loop {
        let event = reader.read_event().with_context(|| i18n::tr!("XML error at byte {position}", position = reader.buffer_position()))?;
        let element = match &event {
            Event::Start(element) | Event::Empty(element) => element,
            Event::End(element) => {
                match element.name().as_ref() {
                    "wpt" => in_waypoint = false,
                    "name" => in_waypoint_name = false,
                    _ => {}
                }
                continue;
            }
            Event::Text(text) if in_waypoint_name => {
                if let Some((_, name)) = waypoints.last_mut() {
                    name.push_str(&text.xml_content(quick_xml::XmlVersion::Implicit1_0));
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        let element_name = element.name();
        match element_name.as_ref() {
            "trkseg" | "rte" => lines.push(Vec::new()),
            "name" => in_waypoint_name = in_waypoint,
            point_kind @ ("trkpt" | "rtept" | "wpt") => {
                let (mut latitude, mut longitude) = (None, None);
                for attribute in element.attributes() {
                    let attribute = attribute?;
                    let value = attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0)?;
                    match attribute.key.as_ref() {
                        "lat" => latitude = value.parse::<f64>().ok(),
                        "lon" => longitude = value.parse::<f64>().ok(),
                        _ => {}
                    }
                }
                // a point without coordinates is skipped, the rest of the file still shows
                let (Some(latitude), Some(longitude)) = (latitude, longitude) else { continue };
                let position = osm::latlon_to_mercator(latitude, longitude);
                if point_kind == "wpt" {
                    waypoints.push((position, String::new()));
                    in_waypoint = matches!(event, Event::Start(_));
                } else if let Some(line) = lines.last_mut() {
                    line.push(position);
                }
            }
            _ => {}
        }
    }
    lines.retain(|line| line.len() > 1);
    Ok((lines, waypoints))
}

/// Draws the visible layers. Points closer than a pixel to the one drawn before are skipped and runs that
/// leave the screen are cut, so a long track costs what is seen of it.
pub fn draw(painter: &egui::Painter, view: &View, layers: &[GpxLayer]) {
    let clip = painter.clip_rect().expand(8.0);
    let stroke = Stroke::new(1.5_f32, TRACK_COLOUR);
    for layer in layers.iter().filter(|layer| layer.visible) {
        for line in &layer.lines {
            let mut run: Vec<Pos2> = Vec::new();
            let mut previous = view.to_screen(line[0]);
            for &point in &line[1..] {
                let current = view.to_screen(point);
                let segment_seen = egui::Rect::from_two_pos(previous, current).intersects(clip);
                if segment_seen {
                    if run.is_empty() {
                        run.push(previous);
                    }
                    if (current - *run.last().unwrap()).length_sq() >= 1.0 {
                        run.push(current);
                    }
                } else if run.len() > 1 {
                    painter.add(Shape::line(std::mem::take(&mut run), stroke));
                } else {
                    run.clear();
                }
                previous = current;
            }
            if run.len() > 1 {
                painter.add(Shape::line(run, stroke));
            }
        }
        let show_names = view.mercator_metres_per_point() < 4.0;
        for (position, name) in &layer.waypoints {
            let at = view.to_screen(*position);
            if !clip.contains(at) {
                continue;
            }
            painter.circle(at, 4.0, TRACK_COLOUR, Stroke::new(1.0_f32, Color32::WHITE));
            if show_names && !name.is_empty() {
                painter.text(at + egui::vec2(7.0, 0.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(11.0), Color32::WHITE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tracks_routes_and_waypoints() {
        let (lines, waypoints) = parse(
            r#"<gpx><wpt lat="1" lon="2"><ele>3</ele><name>Gate</name></wpt><wpt lat="1" lon="3"/>
            <trk><name>Walk</name><trkseg><trkpt lat="1" lon="2"><ele>5</ele></trkpt><trkpt lat="1.1" lon="2.1"/></trkseg>
            <trkseg><trkpt lat="9" lon="9"/></trkseg></trk>
            <rte><rtept lat="4" lon="5"/><rtept lat="4" lon="6"/><rtept lon="6"/></rte></gpx>"#,
        )
        .unwrap();
        // the one-point segment is dropped, the point without a latitude skipped
        assert_eq!(lines.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
        assert_eq!(lines[0][0], osm::latlon_to_mercator(1.0, 2.0));
        // the track's name is not a waypoint's
        assert_eq!(waypoints.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>(), ["Gate", ""]);
    }
}
