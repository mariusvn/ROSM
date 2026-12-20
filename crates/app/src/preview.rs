//! Small picture of what a preset makes, drawn with the map's own style: an area swatch in its fill
//! colour, a line with its stroke, or the point's openstreetmap-carto symbol.

use crate::style::{self, rgba_color};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};
use presets::{Item, Type};

pub fn paint(painter: &Painter, rect: Rect, it: &Item) {
    let tags = it.fixed_tags();
    let p = |x: f32, y: f32| Pos2::new(rect.left() + x * rect.width(), rect.top() + y * rect.height());
    let has = |t: Type| it.types.is_empty() || it.types.contains(&t);
    let area = style::kv_style(tags.iter().copied(), true);
    if (has(Type::ClosedWay) || has(Type::Multipolygon)) && area.fill.is_some() {
        let pts = vec![p(0.12, 0.28), p(0.8, 0.1), p(0.9, 0.78), p(0.24, 0.9)];
        // the map's fill is see-through; the swatch needs to read on its own (raw bytes: Color32 is premultiplied)
        let [r, g, b, a] = area.fill.unwrap().to_le_bytes();
        let fill = Color32::from_rgba_unmultiplied(r, g, b, a.max(210));
        painter.add(Shape::convex_polygon(pts, fill, Stroke::new(1.2_f32, rgba_color(area.color))));
        return;
    }
    if has(Type::Way) && !tags.is_empty() {
        let st = style::kv_style(tags.iter().copied(), false);
        let pts = [p(0.08, 0.82), p(0.42, 0.42), p(0.92, 0.18)];
        // carto widths are rows of a per-zoom table (negative)
        let w = if st.width < 0.0 { 3.0 } else { (st.width * 0.9).clamp(1.2, 3.6) };
        if st.casing != 0 {
            painter.add(Shape::line(pts.to_vec(), Stroke::new(w + 2.0, rgba_color(st.casing))));
        }
        let stroke = Stroke::new(w, rgba_color(st.color));
        if st.dash > 0.0 {
            painter.extend(Shape::dashed_line(&pts, stroke, 3.0, 2.0));
        } else {
            painter.add(Shape::line(pts.to_vec(), stroke));
        }
        return;
    }
    if has(Type::Node) {
        let get = |k: &str| tags.iter().find(|t| t.0 == k).map(|t| t.1);
        match crate::labels::poi_for(&get) {
            Some((src, color)) => crate::icons::paint_with(painter, src, rect.shrink(1.0), color),
            None => {
                painter.circle_filled(rect.center(), rect.width() * 0.2, Color32::from_rgb(95, 143, 208));
            }
        }
        return;
    }
    crate::icons::paint_with(painter, crate::icons::icon!("relation"), rect.shrink(1.0), crate::theme::ICON);
}
