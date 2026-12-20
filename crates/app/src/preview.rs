//! Small picture of what a preset makes, drawn with the map's own style: an area swatch in its fill
//! colour, a line with its stroke, or the point's openstreetmap-carto symbol.

use crate::style::{self, rgba_color};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};
use presets::{Item, Type};

pub fn paint(painter: &Painter, rect: Rect, preset_item: &Item) {
    let tags = preset_item.fixed_tags();
    // (x, y) as fractions of `rect`
    let point_at = |x: f32, y: f32| Pos2::new(rect.left() + x * rect.width(), rect.top() + y * rect.height());
    let applies_to = |geometry: Type| preset_item.types.is_empty() || preset_item.types.contains(&geometry);
    let area_style = style::kv_style(tags.iter().copied(), true);
    if (applies_to(Type::ClosedWay) || applies_to(Type::Multipolygon)) && area_style.fill.is_some() {
        let corners = vec![point_at(0.12, 0.28), point_at(0.8, 0.1), point_at(0.9, 0.78), point_at(0.24, 0.9)];
        // the map's fill is see-through; the swatch needs to read on its own (raw bytes: Color32 is premultiplied)
        let [red, green, blue, alpha] = area_style.fill.unwrap().to_le_bytes();
        let fill = Color32::from_rgba_unmultiplied(red, green, blue, alpha.max(210));
        painter.add(Shape::convex_polygon(corners, fill, Stroke::new(1.2_f32, rgba_color(area_style.color))));
        return;
    }
    if applies_to(Type::Way) && !tags.is_empty() {
        let line_style = style::kv_style(tags.iter().copied(), false);
        let line_points = [point_at(0.08, 0.82), point_at(0.42, 0.42), point_at(0.92, 0.18)];
        // carto widths are rows of a per-zoom table (negative)
        let stroke_width = if line_style.width < 0.0 { 3.0 } else { (line_style.width * 0.9).clamp(1.2, 3.6) };
        if line_style.casing != 0 {
            painter.add(Shape::line(line_points.to_vec(), Stroke::new(stroke_width + 2.0, rgba_color(line_style.casing))));
        }
        let stroke = Stroke::new(stroke_width, rgba_color(line_style.color));
        if line_style.dash > 0.0 {
            painter.extend(Shape::dashed_line(&line_points, stroke, 3.0, 2.0));
        } else {
            painter.add(Shape::line(line_points.to_vec(), stroke));
        }
        return;
    }
    if applies_to(Type::Node) {
        let tag_value = |key: &str| tags.iter().find(|tag| tag.0 == key).map(|tag| tag.1);
        match crate::labels::poi_for(&tag_value) {
            Some((icon_source, color)) => crate::icons::paint_with(painter, icon_source, rect.shrink(1.0), color),
            None => {
                painter.circle_filled(rect.center(), rect.width() * 0.2, Color32::from_rgb(95, 143, 208));
            }
        }
        return;
    }
    crate::icons::paint_with(painter, crate::icons::icon!("relation"), rect.shrink(1.0), crate::theme::ICON);
}
