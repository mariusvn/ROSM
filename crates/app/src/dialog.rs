//! Dialog chrome from the mock-up ("Éditeur OSM sombre — dialogues"): a title strip with an optional
//! icon and close button, a padded body, a darker footer strip holding the buttons, and the three
//! button kinds (plain, primary blue, danger red text). Every popup of the app uses it.

use crate::icons;
use crate::theme as t;
use egui::{Color32, CornerRadius, Frame, ImageSource, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const BG: Color32 = c(0x1d1f23);
const OUTLINE: Color32 = c(0x383c43);
const HEAD: Color32 = c(0x23262b);
const HEAD_LINE: Color32 = c(0x2e3137);
const FOOT: Color32 = c(0x1a1c20);
pub const TITLE: Color32 = c(0xe4e7eb);
/// Field labels.
pub const LABEL: Color32 = c(0xc3c8cf);
/// Help lines under fields.
pub const HINT: Color32 = c(0x80868f);
/// Names quoted in a sentence (layer, object).
pub const STRONG: Color32 = c(0xe6e9ec);
pub const BOX_LINE: Color32 = c(0x2e3137);
pub const OK: Color32 = c(0x8fd19a);
pub const DANGER: Color32 = c(0xf0a39d);
pub const ICON_BLUE: Color32 = t::SEL_ICON;
pub const ICON_RED: Color32 = c(0xf08a84);

pub struct Head<'a> {
    pub title: &'a str,
    pub icon: Option<(ImageSource<'static>, Color32)>,
    /// Draw the × button (the recovery question has none: it must be answered).
    pub close: bool,
}

impl<'a> Head<'a> {
    pub fn new(title: &'a str) -> Self {
        Head { title, icon: None, close: true }
    }
    pub fn icon(mut self, src: ImageSource<'static>, color: Color32) -> Self {
        self.icon = Some((src, color));
        self
    }
    pub fn no_close(mut self) -> Self {
        self.close = false;
        self
    }
}

pub fn frame() -> Frame {
    Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1.0_f32, OUTLINE))
        .corner_radius(4)
        .shadow(egui::epaint::Shadow { offset: [0, 12], blur: 32, spread: 0, color: Color32::from_black_alpha(140) })
}

/// Modal dialog. `add` lays out `body` and `footer`. Returns its result and whether × was clicked.
pub fn modal<R>(ctx: &egui::Context, id: &str, width: f32, head: Head, add: impl FnOnce(&mut Ui) -> R) -> (R, bool) {
    egui::Modal::new(egui::Id::new(id)).frame(frame()).show(ctx, |ui| inside(ui, width, &head, add)).inner
}

/// Non-modal window (imagery offset, shortcuts) in the same frame; × or Escape clear `open`.
pub fn window(ctx: &egui::Context, id: &str, width: f32, head: Head, open: &mut bool, add: impl FnOnce(&mut Ui)) {
    let r = egui::Window::new(id)
        .title_bar(false)
        .resizable(false)
        .frame(frame())
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| inside(ui, width, &head, add).1);
    if r.and_then(|r| r.inner).unwrap_or(false) {
        *open = false;
    }
}

fn inside<R>(ui: &mut Ui, width: f32, head: &Head, add: impl FnOnce(&mut Ui) -> R) -> (R, bool) {
    ui.set_width(width);
    ui.spacing_mut().item_spacing.y = 0.0;
    let closed = header(ui, head);
    (add(ui), closed)
}

fn header(ui: &mut Ui, head: &Head) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, HEAD);
    p.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0_f32, HEAD_LINE));
    let mut x = rect.left() + 12.0;
    if let Some((src, color)) = &head.icon {
        icons::paint(ui, src.clone(), egui::pos2(x + 8.0, rect.center().y), 16.0, *color);
        x += 24.0;
    }
    ui.painter().text(egui::pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, head.title, t::semibold(12.0), TITLE);
    head.close && {
        let b = Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(24.0));
        icons::button_at(ui, b, ui.id().with("dialog_close"), icons::icon!("close"), "Fermer", true, false).clicked()
    }
}

/// The padded content area.
pub fn body<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .inner_margin(Margin { left: 14, right: 14, top: 12, bottom: 14 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            add(ui)
        })
        .inner
}

/// The button strip. Laid out right to left: add the rightmost button (Annuler) first; `left` items
/// added after `spacer` sit at the left edge.
pub fn footer<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let r = Frame::new()
        .fill(FOOT)
        .corner_radius(CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 })
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add).inner
        });
    let rect = r.response.rect;
    ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0_f32, c(0x2b2e34)));
    r.inner
}

/// Pushes what follows to the left edge of a footer.
pub fn spacer(ui: &mut Ui, left_width: f32) {
    ui.add_space((ui.available_width() - left_width).max(0.0));
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Plain,
    Primary,
    Danger,
}

pub fn button(ui: &mut Ui, text: &str, kind: Kind, enabled: bool) -> Response {
    button_key(ui, text, None, kind, enabled)
}

/// A button with its keyboard shortcut written in it ("Envoyer  Ctrl+Entrée").
pub fn button_key(ui: &mut Ui, text: &str, key: Option<&str>, kind: Kind, enabled: bool) -> Response {
    ui.scope(|ui| {
        let kind = if enabled { kind } else { Kind::Plain };
        let w = &mut ui.visuals_mut().widgets;
        let (rest, hover, down, fg) = match kind {
            Kind::Primary => ((c(0x2d5b94), c(0x3f74b6)), (c(0x3467a7), c(0x3f74b6)), (c(0x284f80), c(0x3f74b6)), Color32::WHITE),
            Kind::Danger => ((c(0x2a2d33), c(0x3b4047)), (c(0x3a2a2b), c(0x5a3b3c)), (c(0x2f2223), c(0x5a3b3c)), DANGER),
            Kind::Plain => ((c(0x2a2d33), c(0x3b4047)), (c(0x32363d), c(0x454a52)), (c(0x25282d), c(0x454a52)), c(0xdfe3e8)),
        };
        for (s, (bg, line)) in [(&mut w.inactive, rest), (&mut w.hovered, hover), (&mut w.active, down)] {
            s.weak_bg_fill = bg;
            s.bg_fill = bg;
            s.bg_stroke = Stroke::new(1.0_f32, line);
            s.fg_stroke = Stroke::new(1.0_f32, fg);
            s.corner_radius = CornerRadius::same(3);
        }
        ui.spacing_mut().button_padding = egui::vec2(12.0, 2.0);
        let mut b = egui::Button::new(if enabled { RichText::new(text) } else { RichText::new(text).color(t::DISABLED) }).min_size(Vec2::new(0.0, 24.0));
        if let Some(k) = key {
            let kc = if kind == Kind::Primary { c(0xb5cdea) } else { t::WEAK };
            b = b.shortcut_text(RichText::new(k).size(11.0).color(kc));
        }
        ui.add_enabled(enabled, b)
    })
    .inner
}

pub fn label(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(RichText::new(text).color(LABEL))
}

pub fn hint(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(RichText::new(text).color(HINT))
}

/// Field label with a note on the right ("Commentaire ... obligatoire").
pub fn label_note(ui: &mut Ui, text: &str, note: &str) {
    ui.horizontal(|ui| {
        label(ui, text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(note).size(11.0).color(c(0x7d838c))));
    });
}

/// A bordered list (unsaved layers, autosave files); `add` draws `row`s.
pub fn list_box<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .stroke(Stroke::new(1.0_f32, BOX_LINE))
        .corner_radius(2)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui)
        })
        .inner
}

/// One 24 px row of a `list_box`: optional icon, text, weak note on the right.
pub fn row(ui: &mut Ui, first: bool, icon: Option<ImageSource<'static>>, text: &str, mono: bool, note: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    if !first {
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0_f32, c(0x2b2e34)));
    }
    let mut x = rect.left() + 8.0;
    if let Some(src) = icon {
        icons::paint(ui, src, egui::pos2(x + 7.0, rect.center().y), 14.0, ICON_BLUE);
        x += 22.0;
    }
    let font = if mono { egui::FontId::monospace(11.5) } else { egui::FontId::proportional(12.0) };
    let p = ui.painter();
    p.text(egui::pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, text, font, t::TEXT);
    p.text(rect.right_center() - Vec2::new(8.0, 0.0), egui::Align2::RIGHT_CENTER, note, egui::FontId::proportional(12.0), HINT);
}

/// Coloured box for warnings and errors (border, tinted fill), with a title line and its icon.
pub fn alert<R>(ui: &mut Ui, error: bool, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (line, fill, fg, src) = if error { (c(0x6a3433), c(0x2a1b1c), c(0xf08a84), icons::icon!("error")) } else { (c(0x5a4a2a), c(0x262118), t::WARN, icons::icon!("warning")) };
    Frame::new()
        .stroke(Stroke::new(1.0_f32, line))
        .fill(fill)
        .corner_radius(2)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                icons::paint(ui, src, r.center(), 14.0, fg);
                ui.label(RichText::new(title).font(t::semibold(12.0)).color(fg));
            });
            ui.indent("alert", add).inner
        })
        .inner
}

/// Error line under a form (icon + red text).
pub fn error_line(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
        icons::paint(ui, icons::icon!("error"), r.center(), 14.0, ICON_RED);
        ui.label(RichText::new(text).color(ICON_RED));
    });
}

/// Red outline on a field whose value is refused.
pub fn mark_invalid(ui: &Ui, r: &Response) {
    ui.painter().rect_stroke(r.rect, 2.0, Stroke::new(1.0_f32, c(0xc0504d)), StrokeKind::Inside);
}

pub struct Cell {
    pub text: String,
    /// Differs between the two versions: amber.
    pub diff: bool,
    /// The tag is not there: weak italic.
    pub absent: bool,
    pub mono: bool,
}

impl Cell {
    pub fn plain(text: &str) -> Cell {
        Cell { text: text.into(), diff: false, absent: false, mono: false }
    }
    pub fn mono(text: &str) -> Cell {
        Cell { mono: true, ..Cell::plain(text) }
    }
}

/// Bordered table with a header row; `cols` are width fractions.
pub fn table<const N: usize>(ui: &mut Ui, cols: &[f32; N], head: Option<&[String; N]>, rows: &[[Cell; N]]) {
    let w = ui.available_width();
    let h = 21.0;
    let skip = usize::from(head.is_some());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h * (rows.len() + skip) as f32), Sense::hover());
    let p = ui.painter();
    let line = Stroke::new(1.0_f32, c(0x2b2e34));
    let xs: Vec<f32> = cols.iter().scan(rect.left(), |x, f| {
        let at = *x;
        *x += f * w;
        Some(at)
    }).collect();
    let font = egui::FontId::proportional(12.0);
    if let Some(head) = head {
        let head_rect = Rect::from_min_size(rect.min, Vec2::new(w, h));
        p.rect_filled(head_rect, CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, t::TABLE_HEAD);
        for (i, text) in head.iter().enumerate() {
            p.text(egui::pos2(xs[i] + 8.0, head_rect.center().y), egui::Align2::LEFT_CENTER, text, font.clone(), t::WEAK);
        }
        p.hline(rect.x_range(), head_rect.bottom() - 0.5, Stroke::new(1.0_f32, t::TABLE_HEAD_LINE));
    }
    for (r, cells) in rows.iter().enumerate() {
        let top = rect.top() + h * (r + skip) as f32;
        if r > 0 {
            p.hline(rect.x_range(), top + 0.5, line);
        }
        for (i, cell) in cells.iter().enumerate() {
            let right = xs.get(i + 1).copied().unwrap_or(rect.right());
            let cr = Rect::from_x_y_ranges(xs[i]..=right, top..=top + h);
            if cell.diff {
                p.rect_filled(cr.shrink(0.5), 0.0, c(0x3a3020));
            }
            let (fg, f) = match (cell.absent, cell.diff) {
                (true, _) => (HINT, egui::FontId::new(12.0, egui::FontFamily::Proportional)),
                (false, true) => (c(0xf0cf95), font.clone()),
                _ if cell.mono => (t::MENU_TEXT, egui::FontId::monospace(11.5)),
                _ => (t::TEXT, font.clone()),
            };
            let text = if cell.absent { RichText::new(&cell.text).italics() } else { RichText::new(&cell.text) };
            let galley = egui::WidgetText::from(text.font(f).color(fg)).into_galley(ui, Some(egui::TextWrapMode::Truncate), cr.width() - 14.0, egui::TextStyle::Body);
            p.galley(egui::pos2(cr.left() + 8.0, cr.center().y - galley.size().y / 2.0), galley, fg);
        }
    }
    for &x in &xs[1..] {
        p.vline(x, rect.y_range(), line);
    }
    p.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, BOX_LINE), StrokeKind::Inside);
}

/// Two-way segmented switch ("Carte | Coordonnées"); returns true when `second` changed.
pub fn seg(ui: &mut Ui, second: &mut bool, labels: [&str; 2]) -> bool {
    let mut changed = false;
    let font = egui::FontId::proportional(12.0);
    let widths: Vec<f32> = labels.iter().map(|l| ui.fonts_mut(|f| f.layout_no_wrap(l.to_string(), font.clone(), t::TEXT).size().x) + 24.0).collect();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(widths.iter().sum(), 22.0), Sense::hover());
    let mut x = rect.left();
    for (i, l) in labels.iter().enumerate() {
        let r = Rect::from_x_y_ranges(x..=x + widths[i], rect.y_range());
        let resp = ui.interact(r, ui.id().with(("seg", i)), Sense::click());
        let on = *second == (i == 1);
        let bg = if on { t::SEL_BG } else if resp.hovered() { t::HOVER } else { c(0x1a1c20) };
        ui.painter().rect_filled(r, 0.0, bg);
        if i > 0 {
            ui.painter().vline(x, rect.y_range(), Stroke::new(1.0_f32, c(0x34383f)));
        }
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, *l, font.clone(), if on { t::SEL_TEXT } else { c(0xaeb3ba) });
        if resp.clicked() && !on {
            *second = i == 1;
            changed = true;
        }
        x += widths[i];
    }
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0_f32, c(0x34383f)), StrokeKind::Inside);
    changed
}
