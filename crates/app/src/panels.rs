//! Right-hand column of stacked panels (JOSM toggle dialogs), drawn as in the design mock-up: 24 px title
//! strips (caret, semibold title, a short count, detach and close), full-width 24 px rows, and a bar of
//! icon buttons under the panels that act on their rows. Each panel can be collapsed, resized,
//! detached into its own window or closed. Panels dock where the user drops them: a column on the right or the
//! left, a band at the bottom (side by side) or a window; drag the title strip, or right-click it.

use crate::app::App;
use crate::icons::{self, icon};
use crate::map::describe;
use crate::theme as t;
use egui::{Align2, FontId, ImageSource, Key, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2};
use osm::{DataSet, Kind, Prim};
use presets::{Field, Target};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelId {
    Layers,
    Tags,
    Selection,
    Relations,
    Validation,
    View3d,
    Preset,
    Building3d,
}

/// Display order. `PanelId as usize` indexes the saved state, so new panels go at the end of the enum.
const IDS: [PanelId; 8] = [PanelId::Layers, PanelId::Tags, PanelId::Preset, PanelId::Selection, PanelId::Relations, PanelId::Validation, PanelId::Building3d, PanelId::View3d];

impl PanelId {
    fn title(self) -> &'static str {
        match self {
            PanelId::Layers => "Calques",
            PanelId::Tags => "Tags / Appartenances",
            PanelId::Selection => "Sélection",
            PanelId::Relations => "Relations",
            PanelId::Validation => "Résultats de validation",
            PanelId::View3d => "Vue 3D",
            PanelId::Preset => "Préréglage",
            PanelId::Building3d => "Bâtiment 3D",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dock {
    Right,
    Left,
    Bottom,
    Float,
}

impl Dock {
    const ALL: [Dock; 4] = [Dock::Right, Dock::Left, Dock::Bottom, Dock::Float];

    fn label(self) -> &'static str {
        match self {
            Dock::Right => "Colonne de droite",
            Dock::Left => "Colonne de gauche",
            Dock::Bottom => "En bas",
            Dock::Float => "Fenêtre",
        }
    }
}

#[derive(Clone, Copy)]
pub struct PanelState {
    pub open: bool,
    pub collapsed: bool,
    pub dock: Dock,
    /// Where « Rattacher » puts a window back.
    pub back: Dock,
    /// In a column.
    pub height: f32,
    /// In the bottom band.
    pub width: f32,
    /// Place in its dock.
    pub order: u8,
}

pub struct Panels {
    st: [PanelState; 8],
    /// The imagery row is the one the layer buttons act on (not the active data layer).
    pub imagery_selected: bool,
    /// Panel whose title strip is being dragged to another place.
    drag: Option<PanelId>,
    /// Title strips drawn this frame, for the drop position.
    slots: Vec<(Dock, PanelId, Rect)>,
    /// A panel just made a window, and where.
    float_at: Option<(PanelId, egui::Pos2)>,
}

impl Default for Panels {
    fn default() -> Self {
        let p = |open, height| PanelState { open, collapsed: false, dock: Dock::Right, back: Dock::Right, height, width: 360.0, order: 0 };
        // indexed by PanelId: layers, tags, selection, relations (collapsed), validation, 3D, preset, 3D building
        let mut st = [p(true, 90.0), p(true, 260.0), p(true, 120.0), PanelState { collapsed: true, ..p(true, 160.0) }, p(false, 100.0), p(false, 240.0), p(true, 260.0), p(false, 460.0)];
        for (k, id) in IDS.iter().enumerate() {
            st[*id as usize].order = k as u8;
        }
        Panels { imagery_selected: false, st, drag: None, slots: Vec::new(), float_at: None }
    }
}

impl Panels {
    /// Opens a panel and unfolds it.
    pub fn show(&mut self, id: PanelId) {
        let s = &mut self.st[id as usize];
        s.open = true;
        s.collapsed = false;
    }

    pub fn toggles(&mut self, ui: &mut Ui) {
        for id in IDS {
            ui.checkbox(&mut self.st[id as usize].open, id.title());
        }
    }

    pub fn store(&self, st: &mut dyn eframe::Storage) {
        let code = |d: Dock| Dock::ALL.iter().position(|&x| x == d).unwrap();
        let s: Vec<String> = self.st.iter().map(|p| format!("{},{},{},{},{},{},{}", p.open as u8, p.collapsed as u8, code(p.dock), p.height, p.width, p.order, code(p.back))).collect();
        st.set_string("panels", s.join(";"));
    }

    pub fn restore(&mut self, st: &dyn eframe::Storage) {
        let Some(s) = st.get_string("panels") else { return };
        let dock = |d: &str| d.parse::<usize>().ok().and_then(|i| Dock::ALL.get(i).copied()).unwrap_or(Dock::Right);
        for (i, p) in s.split(';').enumerate().take(self.st.len()) {
            let v: Vec<&str> = p.split(',').collect();
            let cur = &mut self.st[i];
            match v[..] {
                // before docking: open, collapsed, detached, height
                [o, c, d, h] => {
                    (cur.open, cur.collapsed, cur.height) = (o == "1", c == "1", h.parse().unwrap_or(150.0));
                    cur.dock = if d == "1" { Dock::Float } else { Dock::Right };
                }
                [o, c, d, h, w, k, b] => {
                    (cur.open, cur.collapsed, cur.height, cur.width) = (o == "1", c == "1", h.parse().unwrap_or(150.0), w.parse().unwrap_or(360.0));
                    (cur.dock, cur.order, cur.back) = (dock(d), k.parse().unwrap_or(0), dock(b));
                }
                _ => {}
            }
        }
    }

    /// Open panels of a dock, in order.
    fn in_dock(&self, d: Dock) -> Vec<PanelId> {
        let mut v: Vec<PanelId> = IDS.into_iter().filter(|&i| self.st[i as usize].open && self.st[i as usize].dock == d).collect();
        v.sort_by_key(|&i| self.st[i as usize].order);
        v
    }

    pub fn any(&self, d: Dock) -> bool {
        IDS.iter().any(|&i| self.st[i as usize].open && self.st[i as usize].dock == d)
    }

    /// Puts a panel in a dock, before the `index`-th open panel there.
    fn move_to(&mut self, id: PanelId, d: Dock, index: usize) {
        let open = self.in_dock(d).into_iter().filter(|&p| p != id).collect::<Vec<_>>();
        let mut all: Vec<PanelId> = IDS.into_iter().filter(|&p| p != id && self.st[p as usize].dock == d).collect();
        all.sort_by_key(|&p| self.st[p as usize].order);
        let at = open.get(index).and_then(|o| all.iter().position(|p| p == o)).unwrap_or(all.len());
        all.insert(at, id);
        for (k, p) in all.into_iter().enumerate() {
            self.st[p as usize].order = k as u8;
        }
        let st = &mut self.st[id as usize];
        st.dock = d;
        st.open = true;
        if d != Dock::Float {
            st.back = d;
        }
    }
}

pub fn target(ds: &DataSet, p: Prim) -> Target {
    match p {
        Prim::Node(_) => Target::Node,
        Prim::Way(w) if ds.ways[w as usize].is_closed() => Target::ClosedWay,
        Prim::Way(_) => Target::Way,
        Prim::Rel(_) if ds.tag(p, "type") == Some("multipolygon") => Target::Multipolygon,
        Prim::Rel(_) => Target::Relation,
    }
}

// ---------------- small drawing helpers ----------------

fn body_font() -> FontId {
    FontId::proportional(12.0)
}

/// "482 913 207"
fn group3(id: i64) -> String {
    let d = id.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    if id < 0 { format!("-{out}") } else { out }
}

fn kind_name(k: Kind, n: usize) -> &'static str {
    match (k, n > 1) {
        (Kind::Node, false) => "nœud",
        (Kind::Node, true) => "nœuds",
        (Kind::Way, false) => "voie",
        (Kind::Way, true) => "voies",
        (Kind::Rel, false) => "relation",
        (Kind::Rel, true) => "relations",
    }
}

/// "1 voie", "3 nœuds", "5 objets".
fn count_label(sel: &[Prim]) -> String {
    match sel.first() {
        None => String::new(),
        Some(p) if sel.iter().all(|q| q.kind() == p.kind()) => format!("{} {}", group3(sel.len() as i64), kind_name(p.kind(), sel.len())),
        _ => format!("{} objets", group3(sel.len() as i64)),
    }
}

fn prim_icon(ds: &DataSet, p: Prim) -> ImageSource<'static> {
    match p {
        Prim::Node(_) if !ds.tags(p).is_empty() => icon!("poi"),
        Prim::Node(_) => icon!("node"),
        Prim::Way(_) if ds.tag(p, "building").is_some_and(|v| v != "no") => icon!("building"),
        Prim::Way(w) if ds.ways[w as usize].is_closed() && !ds.tags(p).is_empty() => icon!("area"),
        Prim::Way(w) if ds.ways[w as usize].is_closed() => icon!("closed-way"),
        Prim::Way(_) => icon!("way"),
        Prim::Rel(_) if ds.tag(p, "type") == Some("multipolygon") => icon!("multipolygon"),
        Prim::Rel(_) => icon!("relation"),
    }
}

/// "Résidence Port Royal (5 nœuds)": name, else preset, else kind and id; then the size.
fn row_label(ds: &DataSet, presets: &presets::Presets, p: Prim) -> String {
    let base = ds
        .tag(p, "name")
        .or_else(|| ds.tag(p, "ref"))
        .map(str::to_string)
        .or_else(|| presets.best(target(ds, p), &|k| ds.tag(p, k).map(str::to_string)).map(|i| presets.items[i].name.clone()))
        .unwrap_or_else(|| format!("{} {}", kind_name(p.kind(), 1), group3(ds.meta(p).id)));
    match p {
        Prim::Way(w) => {
            let way = &ds.ways[w as usize];
            let n = way.nodes.len() - usize::from(way.is_closed() && way.nodes.len() > 1);
            format!("{base} ({n} {})", kind_name(Kind::Node, n))
        }
        Prim::Rel(r) => {
            let n = ds.rels[r as usize].members.len();
            format!("{base} ({n} membre{})", if n > 1 { "s" } else { "" })
        }
        Prim::Node(_) => base,
    }
}

/// Text cut with "…" to fit `width`.
fn text_fit(ui: &Ui, pos: egui::Pos2, text: &str, font: FontId, color: egui::Color32, width: f32) -> Rect {
    let job = egui::text::LayoutJob { wrap: egui::text::TextWrapping::truncate_at_width(width.max(10.0)), ..egui::text::LayoutJob::simple_singleline(text.to_string(), font, color) };
    let g = ui.painter().layout_job(job);
    let r = Rect::from_min_size(egui::pos2(pos.x, pos.y - g.size().y / 2.0), g.size());
    ui.painter().galley(r.min, g, color);
    r
}

/// One full-width 24 px list row: icon, label, a note aligned right.
fn row(ui: &mut Ui, selected: bool, src: ImageSource<'static>, label: &str, note: &str, strong: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    let bg = if selected { t::SEL_BG } else if resp.hovered() { t::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, bg);
    icons::paint(ui, src, egui::pos2(rect.left() + 15.0, rect.center().y), 14.0, if selected { t::SEL_ICON } else { t::ICON });
    let mut right = rect.right() - 8.0;
    if !note.is_empty() {
        let g = ui.painter().layout_no_wrap(note.to_string(), body_font(), if selected { t::SEL_NOTE } else { t::WEAK });
        right -= g.size().x;
        ui.painter().galley(egui::pos2(right, rect.center().y - g.size().y / 2.0), g, t::WEAK);
        right -= 8.0;
    }
    let font = if strong { t::semibold(12.0) } else { body_font() };
    let x = rect.left() + 30.0;
    text_fit(ui, egui::pos2(x, rect.center().y), label, font, if selected { t::SEL_TEXT } else { t::TEXT }, right - x);
    resp
}

/// Weak one-line message inside a panel, for other modules.
pub fn message(ui: &mut Ui, text: &str) {
    empty(ui, text);
}

/// One line of body text cut to `width`.
pub fn fit_text(ui: &Ui, pos: egui::Pos2, text: &str, color: egui::Color32, width: f32) {
    text_fit(ui, pos, text, body_font(), color, width);
}

/// Weak one-line message inside a panel ("Rien de sélectionné").
fn empty(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    text_fit(ui, egui::pos2(rect.left() + 8.0, rect.center().y), text, body_font(), t::WEAK, rect.width() - 16.0);
}

/// Bar of 24 px icon buttons under a panel, with a hairline on top.
fn button_bar(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0_f32, t::BORDER));
    let inner = rect.shrink2(Vec2::new(6.0, 5.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.spacing_mut().item_spacing.x = 4.0;
    add(&mut child);
}

// ---------------- the column ----------------

/// Short count shown after the panel title.
fn detail(app: &App, id: PanelId) -> String {
    let Some(l) = app.layer() else { return String::new() };
    match id {
        PanelId::Tags => match l.sel[..] {
            [] => String::new(),
            [p] => format!("{} {}", kind_name(p.kind(), 1), group3(l.ds.meta(p).id)),
            _ => count_label(&l.sel),
        },
        PanelId::Selection => count_label(&l.sel),
        PanelId::Relations => (0..l.ds.rels.len() as u32).filter(|&r| l.ds.is_live(Prim::Rel(r))).count().to_string(),
        PanelId::Preset => current_preset(app).map(|i| app.presets.items[i].name.clone()).unwrap_or_default(),
        PanelId::Validation => crate::validation::detail(app),
        _ => String::new(),
    }
}

fn header(app: &mut App, ui: &mut Ui, id: PanelId) {
    let s = app.panels.st[id as usize];
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click_and_drag());
    app.panels.slots.push((s.dock, id, rect));
    let p = ui.painter();
    p.rect_filled(rect, 0.0, t::HEADER);
    p.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0_f32, t::BORDER));
    // caret: down when open, right when collapsed
    let c = egui::pos2(rect.left() + 10.5, rect.center().y);
    let pts = if s.collapsed { vec![c + Vec2::new(-2.0, -3.5), c + Vec2::new(2.5, 0.0), c + Vec2::new(-2.0, 3.5)] } else { vec![c + Vec2::new(-3.5, -2.0), c + Vec2::new(3.5, -2.0), c + Vec2::new(0.0, 2.5)] };
    p.add(Shape::convex_polygon(pts, t::WEAK, Stroke::NONE));
    let buttons_left = rect.right() - 6.0 - 42.0;
    let title = text_fit(ui, egui::pos2(rect.left() + 21.0, rect.center().y), id.title(), t::semibold(12.0), t::MENU_TEXT, buttons_left - rect.left() - 27.0);
    let d = detail(app, id);
    if !d.is_empty() {
        text_fit(ui, egui::pos2(title.right() + 6.0, rect.center().y), &d, body_font(), t::WEAK, buttons_left - title.right() - 10.0);
    }
    let b = |i: f32| Rect::from_min_size(egui::pos2(rect.right() - 6.0 - 20.0 * (i + 1.0) - 2.0 * i, rect.top() + 2.0), Vec2::splat(20.0));
    let st = &mut app.panels.st[id as usize];
    if icons::button_at(ui, b(0.0), ui.id().with(("close", id as usize)), icon!("close"), "Fermer le panneau", true, false).clicked() {
        st.open = false;
    }
    let detach = icons::button_at(ui, b(1.0), ui.id().with(("detach", id as usize)), icon!("detach"), "Détacher le panneau", true, false).clicked();
    if resp.clicked() {
        st.collapsed = !st.collapsed;
    }
    if detach {
        app.panels.move_to(id, Dock::Float, usize::MAX);
    }
    if resp.drag_started() {
        app.panels.drag = Some(id);
    }
    resp.on_hover_text("Clic : replier · glisser : déplacer le panneau (colonne, bas, fenêtre) · clic droit : ancrer").context_menu(|ui| {
        for d in Dock::ALL {
            if ui.add_enabled(d != s.dock, egui::Button::new(d.label())).clicked() {
                app.panels.move_to(id, d, usize::MAX);
                ui.close();
            }
        }
    });
}

pub fn column(app: &mut App, ui: &mut Ui, dock: Dock) {
    // the panels live in a child that does not report its size to the side panel: whatever they hold (a long
    // value, a wide form), the column keeps the width the user gave it and the overflow is cut
    let rect = ui.available_rect_before_wrap();
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    column_inner(app, &mut child, dock);
    ui.allocate_rect(rect, Sense::hover());
}

fn column_inner(app: &mut App, ui: &mut Ui, dock: Dock) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let width = ui.available_width();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        // content never widens the column: long texts get cut
        ui.set_max_width(width);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for id in app.panels.in_dock(dock) {
            let s = app.panels.st[id as usize];
            header(app, ui, id);
            if s.collapsed {
                continue;
            }
            egui::ScrollArea::vertical().id_salt(id as usize).auto_shrink([false, true]).max_height(s.height).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                body(app, ui, id);
            });
            footer(app, ui, id);
            // the section's bottom border doubles as a handle to resize it
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::drag());
            let hot = resp.hovered() || resp.dragged();
            ui.painter().hline(r.x_range(), r.top() + 0.5, Stroke::new(1.0_f32, if hot { t::SEL_BORDER } else { t::BORDER }));
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            if resp.dragged() {
                let h = &mut app.panels.st[id as usize].height;
                *h = (*h + resp.drag_delta().y).clamp(40.0, 1200.0);
            }
        }
    });
}

/// The bottom band: its panels side by side, each as wide as the user made it (the last takes the rest).
pub fn bottom_band(app: &mut App, ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let ids = app.panels.in_dock(Dock::Bottom);
    let n = ids.len();
    let mut x = rect.left();
    for (k, id) in ids.into_iter().enumerate() {
        let rest = (n - k - 1) as f32 * 164.0;
        let w = if k + 1 == n { rect.right() - x } else { app.panels.st[id as usize].width.clamp(160.0, (rect.right() - x - rest).max(160.0)) };
        let r = Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(x + w, rect.bottom()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(r.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing = Vec2::ZERO;
        child.set_max_width(w);
        header(app, &mut child, id);
        if !app.panels.st[id as usize].collapsed {
            if id == PanelId::View3d {
                body(app, &mut child, id);
            } else {
                let h = child.available_height() - footer_height(id);
                egui::ScrollArea::vertical().id_salt(("bottom", id as usize)).auto_shrink([false, false]).max_height(h).show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    body(app, ui, id);
                });
            }
            footer(app, &mut child, id);
        }
        x += w;
        if k + 1 < n {
            // the gap between two panels resizes the left one
            let handle = Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(x + 4.0, rect.bottom()));
            let resp = ui.interact(handle, ui.id().with(("bottom-split", id as usize)), Sense::drag());
            let hot = resp.hovered() || resp.dragged();
            ui.painter().vline(x + 2.0, rect.y_range(), Stroke::new(1.0_f32, if hot { t::SEL_BORDER } else { t::BORDER }));
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if resp.dragged() {
                app.panels.st[id as usize].width = (w + resp.drag_delta().x).max(160.0);
            }
            x += 4.0;
        }
    }
    ui.allocate_rect(rect, Sense::hover());
}

fn footer_height(id: PanelId) -> f32 {
    if matches!(id, PanelId::Layers | PanelId::Tags) { 34.0 } else { 0.0 }
}

/// While a title strip is dragged: the drop zones, the place it would go, and the move on release.
pub fn drop_overlay(app: &mut App, ctx: &egui::Context) {
    let slots = std::mem::take(&mut app.panels.slots);
    let Some(id) = app.panels.drag else { return };
    let Some(p) = ctx.pointer_latest_pos() else { return };
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.panels.drag = None;
        return;
    }
    let w = ctx.content_rect();
    let (top, bottom) = (w.top() + 60.0, w.bottom() - 24.0);
    let band = (w.width() * 0.18).clamp(160.0, 360.0);
    let zones = [
        (Dock::Left, Rect::from_min_max(egui::pos2(w.left(), top), egui::pos2(w.left() + band, bottom))),
        (Dock::Right, Rect::from_min_max(egui::pos2(w.right() - band, top), egui::pos2(w.right(), bottom))),
        (Dock::Bottom, Rect::from_min_max(egui::pos2(w.left() + band, bottom - (bottom - top) * 0.28), egui::pos2(w.right() - band, bottom))),
    ];
    let target = zones.iter().find(|z| z.1.contains(p)).map_or(Dock::Float, |z| z.0);
    // place in the dock: before the first title strip past the pointer
    let horizontal = target == Dock::Bottom;
    let mut others: Vec<Rect> = slots.iter().filter(|s| s.0 == target && s.1 != id).map(|s| s.2).collect();
    others.sort_by(|a, b| if horizontal { a.left().total_cmp(&b.left()) } else { a.top().total_cmp(&b.top()) });
    let index = others.iter().filter(|r| if horizontal { r.center().x < p.x } else { r.center().y < p.y }).count();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dock-overlay")));
    for (d, r) in zones {
        let on = d == target;
        painter.rect(r.shrink(4.0), 4.0, if on { t::ACCENT.gamma_multiply(0.22) } else { egui::Color32::from_black_alpha(40) }, Stroke::new(if on { 2.0 } else { 1.0_f32 }, if on { t::ACCENT } else { t::BORDER }), egui::StrokeKind::Inside);
        painter.text(r.center(), Align2::CENTER_CENTER, d.label(), t::semibold(13.0), if on { t::SEL_TEXT } else { t::WEAK });
    }
    if target != Dock::Float {
        if let Some(r) = others.get(index).or(others.last()) {
            let after = index >= others.len();
            let line = if horizontal {
                let x = if after { r.right() } else { r.left() };
                [egui::pos2(x, r.top()), egui::pos2(x, bottom)]
            } else {
                let y = if after { r.bottom() } else { r.top() };
                [egui::pos2(r.left(), y), egui::pos2(r.right(), y)]
            };
            painter.line_segment(line, Stroke::new(3.0_f32, t::ACCENT));
        }
    } else {
        painter.rect_stroke(Rect::from_min_size(p - Vec2::new(40.0, 10.0), Vec2::new(320.0, 240.0)), 4.0, Stroke::new(1.5_f32, t::ACCENT), egui::StrokeKind::Inside);
    }
    let ghost = Rect::from_min_size(p + Vec2::new(12.0, 8.0), Vec2::new(180.0, 22.0));
    painter.rect(ghost, 3.0, t::HEADER, Stroke::new(1.0_f32, t::ACCENT), egui::StrokeKind::Inside);
    painter.text(ghost.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, id.title(), t::semibold(12.0), t::MENU_TEXT);
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    if ctx.input(|i| i.pointer.primary_released()) {
        app.panels.drag = None;
        if target == Dock::Float {
            app.panels.float_at = Some((id, p - Vec2::new(40.0, 10.0)));
        }
        app.panels.move_to(id, target, index);
    }
    ctx.request_repaint();
}

pub fn detached(app: &mut App, ctx: &egui::Context) {
    let place = app.panels.float_at.take();
    for id in app.panels.in_dock(Dock::Float) {
        let s = app.panels.st[id as usize];
        let mut open = true;
        let mut dock: Option<Dock> = None;
        let mut win = egui::Window::new(id.title()).id(egui::Id::new(("panel", id as usize))).open(&mut open).default_size([320.0, s.height]).frame(egui::Frame::window(&ctx.global_style()).inner_margin(0));
        if let Some((_, at)) = place.filter(|f| f.0 == id) {
            win = win.current_pos(at);
        }
        win.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if id == PanelId::View3d {
                // fills the window as the user sized it: inside a scroll area it would grow without end
                body(app, ui, id);
            } else {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    body(app, ui, id);
                });
            }
            footer(app, ui, id);
            button_bar(ui, |ui| {
                if ui.button("Rattacher").on_hover_text(s.back.label()).clicked() {
                    dock = Some(if s.back == Dock::Float { Dock::Right } else { s.back });
                }
                ui.menu_button("Ancrer…", |ui| {
                    for d in [Dock::Right, Dock::Left, Dock::Bottom] {
                        if ui.button(d.label()).clicked() {
                            dock = Some(d);
                        }
                    }
                });
            });
        });
        app.panels.st[id as usize].open = open;
        if let Some(d) = dock {
            app.panels.move_to(id, d, usize::MAX);
        }
    }
}

fn body(app: &mut App, ui: &mut Ui, id: PanelId) {
    match id {
        PanelId::Layers => layers(app, ui),
        PanelId::Tags => tags_panel(app, ui),
        PanelId::Preset => preset_panel(app, ui),
        PanelId::Selection => selection(app, ui),
        PanelId::Relations => relations(app, ui),
        PanelId::Validation => crate::validation::panel(app, ui),
        PanelId::Building3d => crate::building3d::panel(app, ui),
        PanelId::View3d => {
            let s = app.panels.st[PanelId::View3d as usize];
            // in a column: the section's height; at the bottom: all of it; in a window: what the window leaves
            // above its button bar. Floored: a fraction of a pixel more than offered makes a window grow each frame
            let h = match s.dock {
                Dock::Float => (ui.available_height() - 34.0 - 1.0).floor(),
                Dock::Bottom => (ui.available_height() - 1.0).floor(),
                _ => s.height,
            };
            crate::view3d::panel(app, ui, h);
        }
    }
}

fn footer(app: &mut App, ui: &mut Ui, id: PanelId) {
    match id {
        PanelId::Layers => layers_bar(app, ui),
        PanelId::Tags => tags_bar(app, ui),
        _ => {}
    }
}

// ---------------- layers ----------------

/// The visibility check box of a layer row.
fn check(ui: &Ui, cb: Rect, on: bool, hovered: bool) {
    if on {
        ui.painter().rect_filled(cb, 2.0, t::ACCENT);
        let c = cb.center();
        ui.painter().add(Shape::line(vec![c + Vec2::new(-3.5, 0.0), c + Vec2::new(-1.0, 2.5), c + Vec2::new(3.5, -2.5)], Stroke::new(1.5_f32, egui::Color32::WHITE)));
    } else {
        ui.painter().rect(cb, 2.0, t::FIELD, Stroke::new(1.0_f32, if hovered { t::WEAK } else { t::DISABLED }), egui::StrokeKind::Inside);
    }
}

/// Background imagery, under the data layers: visibility, name, opacity (mouse wheel on the row).
fn imagery_row(app: &mut App, ui: &mut Ui) {
    let Some(src) = app.imagery.active.and_then(|i| app.imagery.sources.get(i)).cloned() else { return };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    let selected = app.panels.imagery_selected;
    if selected {
        ui.painter().rect_filled(rect, 0.0, t::SEL_BG);
    }
    if resp.hovered() {
        if !selected {
            ui.painter().rect_filled(rect, 0.0, t::HOVER);
        }
        let d: f32 = ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum());
        if d != 0.0 {
            let im = &mut app.imagery;
            im.opacity = (im.opacity + 0.05 * d.signum()).clamp(0.1, 1.0);
        }
    }
    let cb = Rect::from_center_size(egui::pos2(rect.left() + 14.5, rect.center().y), Vec2::splat(13.0));
    let cr = ui.interact(cb.expand(3.0), ui.id().with("imagery_visible"), Sense::click()).on_hover_text("Imagerie visible");
    let on = app.imagery.visible;
    check(ui, cb, on, cr.hovered());
    let fg = if selected { t::SEL_TEXT } else if on { t::TEXT } else { t::WEAK };
    icons::paint(ui, icon!("imagery"), egui::pos2(rect.left() + 36.0, rect.center().y), 14.0, if selected { t::SEL_ICON } else { fg });
    let note = format!("opacité {} %", (app.imagery.opacity * 100.0).round());
    let g = ui.painter().layout_no_wrap(note, body_font(), t::WEAK);
    let nx = rect.right() - 8.0 - g.size().x;
    ui.painter().galley(egui::pos2(nx, rect.center().y - g.size().y / 2.0), g, t::WEAK);
    let font = if selected { t::semibold(12.0) } else { body_font() };
    text_fit(ui, egui::pos2(rect.left() + 51.0, rect.center().y), &src.name, font, fg, nx - rect.left() - 59.0);
    let clicked = resp.on_hover_text("Molette : opacité. Source, décalage : menu Imagerie.").clicked();
    if cr.clicked() {
        app.imagery.visible = !on;
    } else if clicked {
        app.panels.imagery_selected = true;
    }
}

fn layers(app: &mut App, ui: &mut Ui) {
    if app.layers.is_empty() && app.imagery.active.is_none() {
        return empty(ui, "Aucun calque : Fichier › Nouveau calque");
    }
    for i in 0..app.layers.len() {
        let active = app.active == Some(i) && !app.panels.imagery_selected;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
        let l = &app.layers[i];
        let bg = if active { t::SEL_BG } else if resp.hovered() { t::HOVER } else { egui::Color32::TRANSPARENT };
        ui.painter().rect_filled(rect, 0.0, bg);
        // visibility check box
        let cb = Rect::from_center_size(egui::pos2(rect.left() + 14.5, rect.center().y), Vec2::splat(13.0));
        let cr = ui.interact(cb.expand(3.0), ui.id().with(("layer_visible", &l.uid)), Sense::click()).on_hover_text("Calque visible");
        check(ui, cb, l.visible, cr.hovered());
        let fg = if active { t::SEL_TEXT } else if l.visible { t::TEXT } else { t::WEAK };
        icons::paint(ui, icon!("layers"), egui::pos2(rect.left() + 36.0, rect.center().y), 14.0, if active { t::SEL_ICON } else { fg });
        let note = format!("{} obj.", group3((l.ds.nodes.len() + l.ds.ways.len() + l.ds.rels.len()) as i64));
        let g = ui.painter().layout_no_wrap(note, body_font(), if active { t::SEL_NOTE } else { t::WEAK });
        let nx = rect.right() - 8.0 - g.size().x;
        ui.painter().galley(egui::pos2(nx, rect.center().y - g.size().y / 2.0), g, t::WEAK);
        let name = format!("{}{}", l.name, if l.unsaved() { " *" } else { "" });
        let font = if active { t::semibold(12.0) } else { body_font() };
        text_fit(ui, egui::pos2(rect.left() + 51.0, rect.center().y), &name, font, fg, nx - rect.left() - 59.0);
        let tip = format!("{} nœuds, {} voies, {} relations{}", l.ds.nodes.len(), l.ds.ways.len(), l.ds.rels.len(), if l.unsaved() { " — modifications non enregistrées" } else { "" });
        if cr.clicked() {
            app.layers[i].visible = !app.layers[i].visible;
        } else if resp.on_hover_text(tip).clicked() {
            app.panels.imagery_selected = false;
            app.active = Some(i);
            app.map.reset();
        }
    }
    imagery_row(app, ui);
}

fn layers_bar(app: &mut App, ui: &mut Ui) {
    if app.imagery.active.is_none() {
        app.panels.imagery_selected = false;
    }
    let img = app.panels.imagery_selected;
    let (n, a) = (app.layers.len(), app.active.filter(|_| !img));
    button_bar(ui, |ui| {
        if icons::button(ui, 24.0, icon!("arrow-up"), "Monter le calque", a.is_some_and(|a| a > 0), false).clicked() {
            let i = a.unwrap();
            app.layers.swap(i, i - 1);
            app.active = Some(i - 1);
        }
        if icons::button(ui, 24.0, icon!("arrow-down"), "Descendre le calque", a.is_some_and(|a| a + 1 < n), false).clicked() {
            let i = a.unwrap();
            app.layers.swap(i, i + 1);
            app.active = Some(i + 1);
        }
        icons::button(ui, 24.0, icon!("merge-layers"), "Fusionner les calques (à venir)", false, false);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tip = if img { "Retirer l'imagerie" } else { "Supprimer le calque" };
            if icons::button(ui, 24.0, icon!("delete"), tip, a.is_some() || img, false).clicked() {
                if img {
                    app.imagery.active = None;
                    app.panels.imagery_selected = false;
                } else {
                    app.pending.push(crate::keymap::Action::CloseLayer);
                }
            }
        });
    });
}

// ---------------- selection, relations ----------------

fn selection(app: &mut App, ui: &mut Ui) {
    let Some(li) = app.active.filter(|&li| !app.layers[li].sel.is_empty()) else {
        return empty(ui, "Rien de sélectionné");
    };
    let l = &app.layers[li];
    let mut pick = None;
    for &p in l.sel.iter().take(500) {
        if row(ui, true, prim_icon(&l.ds, p), &row_label(&l.ds, &app.presets, p), "", false).on_hover_text(describe(&l.ds, &app.presets, p)).clicked() {
            pick = Some(p);
        }
    }
    if l.sel.len() > 500 {
        empty(ui, &format!("… et {} autres", l.sel.len() - 500));
    }
    if let Some(p) = pick {
        app.layers[li].sel = vec![p];
    }
}

fn relations(app: &mut App, ui: &mut Ui) {
    let Some(li) = app.active else { return empty(ui, "Aucun calque") };
    let l = &app.layers[li];
    let mut pick = None;
    let mut n = 0;
    for r in 0..l.ds.rels.len() as u32 {
        let p = Prim::Rel(r);
        if !l.ds.is_live(p) {
            continue;
        }
        n += 1;
        let note = l.ds.tag(p, "type").unwrap_or("");
        if row(ui, l.sel.contains(&p), prim_icon(&l.ds, p), &row_label(&l.ds, &app.presets, p), note, false).clicked() {
            pick = Some(p);
        }
    }
    if n == 0 {
        empty(ui, "Aucune relation");
    }
    if let Some(p) = pick {
        app.layers[li].sel = vec![p];
    }
}

// ---------------- tags ----------------

struct Row {
    orig: String,
    key: String,
    val: String,
    mixed: bool,
}

#[derive(Default)]
pub struct TagsState {
    rows: Vec<Row>,
    built_for: Option<(usize, Vec<Prim>, u64)>,
    new_key: String,
    new_val: String,
    form: BTreeMap<String, String>,
    pub forced_preset: Option<usize>,
    /// Text field to focus next frame (a truncated cell that was clicked, or a bar button).
    focus: Option<egui::Id>,
    /// Row the edit and delete buttons act on: the last one edited.
    sel_row: Option<usize>,
    /// The empty "new tag" row is shown (always when there is no tag).
    adding: bool,
    /// Key/value vocabulary of the layer for Tab completion: (version, keys, key → values)
    vocab: Option<(u64, Vec<String>, BTreeMap<String, Vec<String>>)>,
}

fn cell_id(row: Option<usize>, col: &str) -> egui::Id {
    egui::Id::new(("tag_cell", row, col))
}

/// Value of `key` across the selection: (common value, whether values differ).
fn value(ds: &DataSet, sel: &[Prim], key: &str) -> (Option<String>, bool) {
    let mut it = sel.iter().map(|&p| ds.tag(p, key));
    let first = it.next().flatten();
    let mixed = it.any(|v| v != first);
    (first.map(str::to_string), mixed)
}

fn vocab(ds: &DataSet) -> (Vec<String>, BTreeMap<String, Vec<String>>) {
    let mut count: BTreeMap<&str, (usize, BTreeMap<&str, usize>)> = BTreeMap::new();
    let all = ds.nodes.iter().map(|n| &n.tags).chain(ds.ways.iter().map(|w| &w.tags)).chain(ds.rels.iter().map(|r| &r.tags));
    for t in all {
        for &(k, v) in &t.0 {
            let e = count.entry(ds.strings.str(k)).or_default();
            e.0 += 1;
            *e.1.entry(ds.strings.str(v)).or_default() += 1;
        }
    }
    let mut keys: Vec<(&str, usize)> = count.iter().map(|(k, v)| (*k, v.0)).collect();
    keys.sort_by(|a, b| b.1.cmp(&a.1));
    let values = count
        .into_iter()
        .map(|(k, (_, vs))| {
            let mut v: Vec<(&str, usize)> = vs.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1));
            (k.to_string(), v.into_iter().take(200).map(|x| x.0.to_string()).collect())
        })
        .collect();
    (keys.into_iter().map(|k| k.0.to_string()).collect(), values)
}

/// "Man Made/Man Made" → "Man Made".
pub fn group_path(g: &str) -> String {
    let mut parts: Vec<&str> = g.split('/').collect();
    parts.dedup();
    parts.join("/")
}

/// One text cell: a frameless field while edited or empty, otherwise a label cut with "…"
/// (full text in the tooltip); a click on the label starts editing.
fn cell(ui: &mut Ui, id: egui::Id, text: &mut String, width: f32, hint: &str, color: egui::Color32, focus: &mut Option<egui::Id>) -> egui::Response {
    let editing = ui.memory(|m| m.has_focus(id)) || *focus == Some(id) || text.is_empty();
    if editing {
        let r = ui.add_sized([width, 20.0], egui::TextEdit::singleline(text).id(id).frame(egui::Frame::NONE).margin(Vec2::ZERO).hint_text(egui::RichText::new(hint).color(t::WEAK)));
        if *focus == Some(id) {
            r.request_focus();
            *focus = None;
        }
        r
    } else {
        let full = text.chars().count() > 30;
        let (rect, r) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click());
        text_fit(ui, egui::pos2(rect.left(), rect.center().y), text, body_font(), color, width);
        if r.clicked() {
            *focus = Some(id);
            ui.ctx().request_repaint();
        }
        if full { r.on_hover_text(text.as_str()) } else { r }
    }
}

/// key | value, 22 px, hairline under it and between the two columns.
fn tag_row(ui: &mut Ui, row: Option<usize>, key: &mut String, val: &mut String, hints: (&str, &str), selected: bool, focus: &mut Option<egui::Id>) -> (egui::Response, egui::Response) {
    let w = ui.available_width();
    let kw = (w * 0.42).floor();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
    let hovered = ui.rect_contains_pointer(rect);
    let bg = if selected { t::SEL_BG } else if hovered { t::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, bg);
    let fg = if selected { t::SEL_TEXT } else { t::TEXT };
    let kr = Rect::from_x_y_ranges(rect.left() + 6.0..=rect.left() + kw - 6.0, rect.y_range());
    let vr = Rect::from_x_y_ranges(rect.left() + kw + 6.0..=rect.right() - 6.0, rect.y_range());
    let mut kui = ui.new_child(UiBuilder::new().max_rect(kr).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let k = cell(&mut kui, cell_id(row, "k"), key, kr.width(), hints.0, fg, focus);
    let mut vui = ui.new_child(UiBuilder::new().max_rect(vr).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let v = cell(&mut vui, cell_id(row, "v"), val, vr.width(), hints.1, fg, focus);
    let line = Stroke::new(1.0_f32, t::BORDER);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, line);
    ui.painter().vline(rect.left() + kw + 0.5, rect.y_range(), line);
    (k, v)
}

fn complete(cands: &[String], typed: &str) -> Vec<String> {
    if typed.is_empty() {
        return Vec::new();
    }
    cands.iter().filter(|c| c.starts_with(typed) && c.as_str() != typed).take(6).cloned().collect()
}

enum Change {
    Set(String, String),
    Remove(String),
    Rename(String, String),
}

/// Rebuilds the rows when the selection or the data changed. Returns the active layer and selection.
fn sync_tags(app: &mut App) -> Option<(usize, Vec<Prim>)> {
    let li = app.active?;
    let sel = app.layers[li].sel.clone();
    let ds = &app.layers[li].ds;
    let st = &mut app.tags;
    if sel.is_empty() {
        st.forced_preset = None;
        st.built_for = None;
        return Some((li, sel));
    }
    let key = (li, sel.clone(), ds.version);
    if st.built_for.as_ref() != Some(&key) {
        if st.built_for.as_ref().is_none_or(|b| b.1 != sel) {
            st.forced_preset = None;
            st.sel_row = None;
            st.adding = false;
        }
        let mut keys: Vec<String> = sel.iter().flat_map(|&p| ds.tag_pairs(p).into_iter().map(|x| x.0)).collect();
        keys.sort();
        keys.dedup();
        st.rows = keys
            .into_iter()
            .map(|k| {
                let (v, mixed) = value(ds, &sel, &k);
                Row { orig: k.clone(), key: k, val: if mixed { String::new() } else { v.unwrap_or_default() }, mixed }
            })
            .collect();
        st.sel_row = st.sel_row.filter(|&r| r < st.rows.len());
        st.form.clear();
        st.built_for = Some(key);
    }
    Some((li, sel))
}

fn apply_changes(app: &mut App, changes: Vec<Change>) {
    if changes.is_empty() {
        return;
    }
    app.op("Modifier les tags", |e, sel| {
        for &p in sel {
            for c in &changes {
                match c {
                    Change::Set(k, v) => e.set_tag(p, k, Some(v)),
                    Change::Remove(k) => e.set_tag(p, k, None),
                    Change::Rename(a, b) => {
                        if let Some(v) = e.ds().tag(p, a).map(str::to_string) {
                            e.set_tag(p, a, None);
                            e.set_tag(p, b, Some(&v));
                        }
                    }
                }
            }
        }
        Ok(())
    });
}

pub fn tags_panel(app: &mut App, ui: &mut Ui) {
    let Some((li, sel)) = sync_tags(app) else { return empty(ui, "Aucun calque") };
    if sel.is_empty() {
        return empty(ui, "Rien de sélectionné");
    }
    let ds = &app.layers[li].ds;
    let st = &mut app.tags;
    if st.vocab.as_ref().is_none_or(|v| v.0 != ds.version) && ui.ctx().egui_wants_keyboard_input() {
        let (k, v) = vocab(ds);
        st.vocab = Some((ds.version, k, v));
    }
    let mut changes: Vec<Change> = Vec::new();

    // column titles
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let kw = (rect.width() * 0.42).floor();
    ui.painter().rect_filled(rect, 0.0, t::TABLE_HEAD);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0_f32, t::TABLE_HEAD_LINE));
    ui.painter().vline(rect.left() + kw + 0.5, rect.y_range(), Stroke::new(1.0_f32, t::BORDER));
    ui.painter().text(egui::pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, "Clé", body_font(), t::WEAK);
    ui.painter().text(egui::pos2(rect.left() + kw + 6.0, rect.center().y), Align2::LEFT_CENTER, "Valeur", body_font(), t::WEAK);

    let (keys, values) = st.vocab.as_ref().map(|v| (&v.1[..], Some(&v.2))).unwrap_or((&[], None));
    let tab = ui.input(|i| i.key_pressed(Key::Tab));
    let mut hint: Vec<String> = Vec::new();
    let focus = &mut st.focus;
    for (ri, row) in st.rows.iter_mut().enumerate() {
        let hint_v = if row.mixed { "<différent>" } else { "" };
        let (k, v) = tag_row(ui, Some(ri), &mut row.key, &mut row.val, ("", hint_v), st.sel_row == Some(ri), focus);
        if k.has_focus() || v.has_focus() {
            st.sel_row = Some(ri);
        }
        if k.has_focus() {
            hint = complete(keys, &row.key);
            if tab && !hint.is_empty() {
                row.key = hint[0].clone();
            }
        }
        if v.has_focus() {
            let vals = values.and_then(|m| m.get(&row.key)).map(|v| &v[..]).unwrap_or(&[]);
            hint = complete(vals, &row.val);
            if tab && !hint.is_empty() {
                row.val = hint[0].clone();
            }
        }
        if k.lost_focus() && row.key != row.orig && !row.key.trim().is_empty() {
            changes.push(Change::Rename(row.orig.clone(), row.key.trim().to_string()));
        }
        if v.lost_focus() && !(row.mixed && row.val.is_empty()) {
            if row.val.trim().is_empty() {
                changes.push(Change::Remove(row.orig.clone()));
            } else {
                changes.push(Change::Set(row.key.trim().to_string(), row.val.trim().to_string()));
            }
        }
    }
    if st.adding || st.rows.is_empty() {
        let (k, v) = tag_row(ui, None, &mut st.new_key, &mut st.new_val, ("clé", "valeur"), false, &mut st.focus);
        if k.has_focus() {
            hint = complete(keys, &st.new_key);
            if tab && !hint.is_empty() {
                st.new_key = hint[0].clone();
            }
        }
        if v.has_focus() {
            let vals = values.and_then(|m| m.get(st.new_key.trim())).map(|v| &v[..]).unwrap_or(&[]);
            hint = complete(vals, &st.new_val);
            if tab && !hint.is_empty() {
                st.new_val = hint[0].clone();
            }
        }
        if v.lost_focus() && !st.new_key.trim().is_empty() && !st.new_val.trim().is_empty() {
            changes.push(Change::Set(st.new_key.trim().to_string(), st.new_val.trim().to_string()));
            st.new_key.clear();
            st.new_val.clear();
            st.adding = false;
        } else if (k.lost_focus() || v.lost_focus()) && st.new_key.is_empty() && st.new_val.is_empty() && st.focus.is_none() {
            st.adding = false;
        }
    }
    if !hint.is_empty() {
        empty(ui, &format!("Tab : {}", hint.join(", ")));
    }

    // memberships
    let line = |ui: &mut Ui, text: &str| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
        text_fit(ui, egui::pos2(r.left() + 8.0, r.center().y), text, body_font(), t::WEAK, r.width() - 16.0);
    };
    let rels = if let [p] = sel[..] { ds.parent_rels(p) } else { Vec::new() };
    if rels.is_empty() {
        line(ui, if sel.len() == 1 { "Membre d'aucune relation" } else { "Appartenances : sélectionnez un seul objet" });
    } else {
        let p = sel[0];
        let (kind, id) = (p.kind(), ds.meta(p).id);
        for r in rels {
            let role = ds.rels[r as usize].members.iter().find(|m| m.kind == kind && m.id == id).map(|m| ds.strings.str(m.role)).unwrap_or("");
            let role = if role.is_empty() { String::new() } else { format!(", rôle « {role} »") };
            line(ui, &format!("Membre de {}{role}", row_label(ds, &app.presets, Prim::Rel(r))));
        }
    }
    apply_changes(app, changes);
}

fn tags_bar(app: &mut App, ui: &mut Ui) {
    let has_sel = app.layer().is_some_and(|l| !l.sel.is_empty());
    let row = app.tags.sel_row.filter(|&r| has_sel && r < app.tags.rows.len());
    let mut remove = None;
    button_bar(ui, |ui| {
        if icons::button(ui, 24.0, icon!("add"), "Ajouter un tag", has_sel, false).clicked() {
            app.tags.adding = true;
            app.tags.focus = Some(cell_id(None, "k"));
        }
        if icons::button(ui, 24.0, icon!("edit"), "Modifier le tag", row.is_some(), false).clicked() {
            app.tags.focus = row.map(|r| cell_id(Some(r), "v"));
        }
        if icons::button(ui, 24.0, icon!("delete"), "Supprimer le tag", row.is_some(), false).clicked() {
            remove = row;
        }
    });
    if let Some(r) = remove {
        let k = app.tags.rows[r].orig.clone();
        app.tags.sel_row = None;
        apply_changes(app, vec![Change::Remove(k)]);
    }
}

// ---------------- preset form ----------------

fn current_preset(app: &App) -> Option<usize> {
    let l = app.layer()?;
    let &first = l.sel.first()?;
    let tg = target(&l.ds, first);
    app.tags.forced_preset.filter(|&i| app.presets.items[i].applies_to(tg)).or_else(|| app.presets.best(tg, &|k| l.ds.tag(first, k).map(str::to_string)))
}

fn preset_panel(app: &mut App, ui: &mut Ui) {
    let Some((li, sel)) = sync_tags(app) else { return empty(ui, "Aucun calque") };
    if sel.is_empty() {
        return empty(ui, "Rien de sélectionné");
    }
    let preset = current_preset(app);
    let mut change = false;
    // group, documentation link, "Changer… F3"
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let mut bar = ui.new_child(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(8.0, 2.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    bar.spacing_mut().item_spacing.x = 6.0;
    match preset {
        Some(i) => {
            let it = &app.presets.items[i];
            let (r, _) = bar.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            crate::preview::paint(bar.painter(), r, it);
            bar.add(egui::Label::new(egui::RichText::new(group_path(&it.group)).color(t::WEAK)).truncate());
        }
        None => {
            bar.add(egui::Label::new(egui::RichText::new("Aucun préréglage pour cet objet").color(t::WEAK)).truncate());
        }
    }
    bar.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let job = {
            let mut j = egui::text::LayoutJob::default();
            j.append("Changer…  ", 0.0, egui::TextFormat::simple(body_font(), t::MENU_TEXT));
            j.append("F3", 0.0, egui::TextFormat::simple(body_font(), t::WEAK));
            j
        };
        if ui.add(egui::Button::new(job).frame_when_inactive(false)).on_hover_text("Chercher un autre préréglage").clicked() {
            change = true;
        }
        if let Some(url) = preset.and_then(|i| app.presets.items[i].fields.iter().find_map(|f| if let Field::Link(u) = f { Some(u.clone()) } else { None })) {
            if icons::button(ui, 22.0, icon!("help"), &format!("Documentation : {url}"), true, false).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    });
    if change {
        app.pending.push(crate::keymap::Action::PresetSearch);
    }
    let Some(i) = preset else { return };
    let mut changes = Vec::new();
    let mut link = None;
    let ds = &app.layers[li].ds;
    egui::Frame::NONE.inner_margin(egui::Margin { left: 8, right: 8, top: 2, bottom: 6 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        let fw = (ui.available_width() - 120.0 - 8.0).max(100.0);
        form(ui, &app.presets.items[i].fields, ds, &sel, &mut app.tags.form, &mut changes, &mut link, &app.presets, fw);
    });
    if let Some(i) = link {
        app.apply_preset(i);
    }
    apply_changes(app, changes);
}

/// Form label cut to its column (full text and the key in the tooltip).
fn flabel(ui: &mut Ui, text: &str, key: &str) {
    ui.allocate_ui_with_layout(Vec2::new(120.0, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_max_width(120.0);
        ui.add(egui::Label::new(text).truncate()).on_hover_text(format!("{text}\n{key}"));
    });
}

#[allow(clippy::too_many_arguments)]
fn form(ui: &mut Ui, fields: &[Field], ds: &DataSet, sel: &[Prim], buf: &mut BTreeMap<String, String>, changes: &mut Vec<Change>, link: &mut Option<usize>, presets: &presets::Presets, fw: f32) {
    let set = |changes: &mut Vec<Change>, k: &str, v: Option<String>| match v {
        Some(v) if !v.is_empty() => changes.push(Change::Set(k.to_string(), v)),
        _ => changes.push(Change::Remove(k.to_string())),
    };
    egui::Grid::new("preset_form").num_columns(2).spacing([8.0, 4.0]).max_col_width(fw.max(120.0)).show(ui, |ui| {
        for f in fields {
            match f {
                Field::Key { key, value } => {
                    ui.weak(key);
                    ui.weak(value);
                }
                Field::Text { key, label, .. } => {
                    let (v, mixed) = value(ds, sel, key);
                    flabel(ui, label, key);
                    let b = buf.entry(key.clone()).or_insert_with(|| if mixed { String::new() } else { v.clone().unwrap_or_default() });
                    let mut te = egui::TextEdit::singleline(b).desired_width(fw).clip_text(true);
                    if mixed {
                        te = te.hint_text("<différent>");
                    }
                    let r = ui.add(te);
                    if r.lost_focus() && Some(b.as_str()) != v.as_deref() && !(mixed && b.is_empty()) {
                        set(changes, key, Some(b.trim().to_string()));
                    }
                }
                Field::Combo { key, label, choices, .. } => {
                    let (v, mixed) = value(ds, sel, key);
                    flabel(ui, label, key);
                    let shown = if mixed { "<différent>".to_string() } else { v.clone().map(|v| choices.iter().find(|c| c.value == v).map_or(v.clone(), |c| c.label.clone())).unwrap_or_default() };
                    egui::ComboBox::from_id_salt(("combo", key)).selected_text(shown).width(fw).height(320.0).show_ui(ui, |ui| {
                        if ui.selectable_label(v.is_none(), "—").clicked() {
                            set(changes, key, None);
                        }
                        for c in choices {
                            if ui.selectable_label(v.as_deref() == Some(c.value.as_str()), &c.label).clicked() {
                                set(changes, key, Some(c.value.clone()));
                            }
                        }
                    });
                }
                Field::Multi { key, label, choices, delimiter } => {
                    let (v, _) = value(ds, sel, key);
                    let cur: Vec<String> = v.map(|v| v.split(*delimiter).map(str::to_string).collect()).unwrap_or_default();
                    flabel(ui, label, key);
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width(fw);
                        for c in choices {
                            let mut on = cur.contains(&c.value);
                            if ui.checkbox(&mut on, &c.label).changed() {
                                let mut next: Vec<String> = cur.iter().filter(|x| **x != c.value).cloned().collect();
                                if on {
                                    next.push(c.value.clone());
                                }
                                set(changes, key, Some(next.join(&delimiter.to_string())));
                            }
                        }
                    });
                }
                Field::Check { key, label, on, .. } => {
                    let (v, mixed) = value(ds, sel, key);
                    let mut checked = v.as_deref() == Some(on.as_str());
                    ui.label("");
                    let text = if mixed { format!("{label} (différent)") } else { label.clone() };
                    if ui.checkbox(&mut checked, text).on_hover_text(key).changed() {
                        set(changes, key, checked.then(|| on.clone()));
                    }
                }
                Field::Label(text) => {
                    ui.add(egui::Label::new(egui::RichText::new(text).color(t::WEAK)).truncate()).on_hover_text(text);
                    ui.label("");
                }
                Field::Link(_) | Field::Space => continue,
                Field::PresetLink(name) => {
                    ui.weak("Voir aussi");
                    if ui.link(name).clicked() {
                        *link = presets.by_name(name);
                    }
                }
                Field::Optional(text) => {
                    ui.label(egui::RichText::new(text).small().color(t::WEAK));
                    ui.label("");
                }
            }
            ui.end_row();
        }
    });
}
