//! Line icons from `assets/icons` (16 × 16 grid, white strokes, tinted when drawn) and the icon button
//! of the mock-up: transparent at rest, hover and pressed states with a 1 px border.

use crate::theme as t;
use egui::{ImageSource, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

macro_rules! icon {
    ($n:literal) => {
        egui::ImageSource::Bytes {
            uri: std::borrow::Cow::Borrowed(concat!("bytes://icons/", $n, ".svg")),
            bytes: egui::load::Bytes::Static(include_bytes!(concat!("../assets/icons/", $n, ".svg"))),
        }
    };
}
pub(crate) use icon;

/// Paints an icon tinted with `color`, `size` points square, centred on `at`.
pub fn paint(ui: &Ui, src: ImageSource<'static>, at: egui::Pos2, size: f32, color: egui::Color32) {
    egui::Image::new(src).tint(color).paint_at(ui, Rect::from_center_size(at, Vec2::splat(size)));
}

/// Paints an icon with a painter (clipped to its area, unlike `paint`), once its texture is loaded.
pub fn paint_with(painter: &egui::Painter, src: ImageSource<'static>, rect: Rect, color: egui::Color32) {
    if let Ok(egui::load::TexturePoll::Ready { texture }) = egui::Image::new(src).load_for_size(painter.ctx(), rect.size()) {
        painter.image(texture.id, rect, Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), color);
    }
}

/// Icon button in a given rect. `pressed`: a tool that is on (mode palette).
pub fn button_at(ui: &mut Ui, rect: Rect, id: egui::Id, src: ImageSource<'static>, tip: &str, enabled: bool, pressed: bool) -> Response {
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let (bg, fg) = if !enabled {
        (None, t::DISABLED)
    } else if pressed {
        (Some((t::SEL_BG, t::SEL_BORDER)), t::SEL_TEXT)
    } else if resp.is_pointer_button_down_on() {
        (Some((t::PRESSED, t::HOVER_BORDER)), t::ICON)
    } else if resp.hovered() {
        (Some((t::HOVER, t::HOVER_BORDER)), t::ICON)
    } else {
        (None, t::ICON)
    };
    let p = ui.painter();
    if let Some((fill, stroke)) = bg {
        p.rect(rect, 3.0, fill, Stroke::new(1.0_f32, stroke), StrokeKind::Inside);
    }
    if resp.has_focus() {
        p.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, t::FOCUS), StrokeKind::Inside);
    }
    let size = if rect.width() >= 24.0 { 16.0 } else { 10.0 };
    paint(ui, src, rect.center(), size, fg);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    if enabled { resp.on_hover_text(tip) } else { resp.on_disabled_hover_text(tip) }
}

/// Icon button laid out in the current ui, `size` points square (28 toolbar, 24 panel bars, 20 title strips).
pub fn button(ui: &mut Ui, size: f32, src: ImageSource<'static>, tip: &str, enabled: bool, pressed: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let id = ui.id().with(("icon_button", tip));
    button_at(ui, rect, id, src, tip, enabled, pressed)
}
