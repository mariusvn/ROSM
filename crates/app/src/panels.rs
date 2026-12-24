//! Right-hand column of stacked panels (JOSM toggle dialogs), drawn as in the design mock-up: 24 px title
//! strips (caret, semibold title, a short count, detach and close), full-width 24 px rows, and a bar of
//! icon buttons under the panels that act on their rows. Each panel can be collapsed, resized,
//! detached into its own window or closed. Panels dock where the user drops them: a column on the right or the
//! left, a band at the bottom (side by side) or a window; drag the title strip, or right-click it.

use crate::app::App;
use crate::icons::{self, icon};
use crate::map::describe;
use crate::theme;
use egui::{Align2, FontId, ImageSource, Key, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2};
use i18n::tr;
use osm::{DataSet, Kind, Primitive};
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
    Measurement,
    Filters,
    CommandStack,
}

/// Display order. `PanelId as usize` indexes the saved state, so new panels go at the end of the enum.
const DISPLAY_ORDER: [PanelId; 11] = [
    PanelId::Layers,
    PanelId::Tags,
    PanelId::Preset,
    PanelId::Selection,
    PanelId::Relations,
    PanelId::Validation,
    PanelId::Filters,
    PanelId::CommandStack,
    PanelId::Measurement,
    PanelId::Building3d,
    PanelId::View3d,
];

/// The 3D building edit mode shows the map where the 3D View panel is (titles are read without the app).
pub static MAP_IN_VIEW3D_PLACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl PanelId {
    fn title(self) -> &'static str {
        match self {
            PanelId::Layers => tr!("Layers"),
            PanelId::Tags => tr!("Tags/Memberships"),
            PanelId::Selection => tr!("Selection"),
            PanelId::Relations => tr!("Relations"),
            PanelId::Validation => tr!("Validation Results"),
            PanelId::View3d if MAP_IN_VIEW3D_PLACE.load(std::sync::atomic::Ordering::Relaxed) => tr!("Map"),
            PanelId::View3d => tr!("3D View"),
            PanelId::Preset => tr!("Preset"),
            PanelId::Building3d => tr!("3D Building"),
            PanelId::Measurement => tr!("Measured values"),
            PanelId::Filters => tr!("Filters"),
            PanelId::CommandStack => tr!("Command Stack"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dock {
    Right,
    Left,
    Bottom,
    /// A window inside the main window.
    Float,
    /// A window of its own, which can go to another screen.
    Separate,
}

impl Dock {
    /// Position in this array is the dock's code in the saved settings.
    const ALL: [Dock; 5] = [Dock::Right, Dock::Left, Dock::Bottom, Dock::Float, Dock::Separate];

    fn label(self) -> &'static str {
        match self {
            Dock::Right => tr!("Right column"),
            Dock::Left => tr!("Left column"),
            Dock::Bottom => tr!("Bottom"),
            Dock::Float => tr!("Window"),
            Dock::Separate => tr!("Separate window"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct PanelState {
    pub open: bool,
    pub collapsed: bool,
    pub dock: Dock,
    /// Where "Reattach" puts a window back.
    pub back: Dock,
    /// In a column.
    pub height: f32,
    /// In the bottom band.
    pub width: f32,
    /// Place in its dock.
    pub order: u8,
}

pub struct Panels {
    /// Indexed by `PanelId as usize`.
    states: [PanelState; 11],
    /// The imagery row is the one the layer buttons act on (not the active data layer).
    pub imagery_selected: bool,
    /// Panel whose title strip is being dragged to another place.
    dragged_panel: Option<PanelId>,
    /// Title strips drawn this frame, for the drop position.
    title_strips: Vec<(Dock, PanelId, Rect)>,
    /// A panel just made a window, and where.
    new_window_position: Option<(PanelId, egui::Pos2)>,
}

impl Default for Panels {
    fn default() -> Self {
        let panel_state = |open, height| PanelState { open, collapsed: false, dock: Dock::Right, back: Dock::Right, height, width: 360.0, order: 0 };
        // indexed by PanelId: layers, tags, selection, relations (collapsed), validation, 3D, preset, 3D building, measurement,
        // filters, command stack
        let mut states = [
            panel_state(true, 90.0),
            panel_state(true, 260.0),
            panel_state(true, 120.0),
            PanelState { collapsed: true, ..panel_state(true, 160.0) },
            panel_state(false, 100.0),
            panel_state(false, 240.0),
            panel_state(true, 260.0),
            panel_state(false, 460.0),
            panel_state(false, 130.0),
            panel_state(false, 140.0),
            panel_state(false, 160.0),
        ];
        for (order, id) in DISPLAY_ORDER.iter().enumerate() {
            states[*id as usize].order = order as u8;
        }
        Panels { imagery_selected: false, states, dragged_panel: None, title_strips: Vec::new(), new_window_position: None }
    }
}

impl Panels {
    /// Opens a panel and unfolds it.
    pub fn show(&mut self, id: PanelId) {
        let state = &mut self.states[id as usize];
        state.open = true;
        state.collapsed = false;
    }

    /// (open, collapsed), to put back with `set_open_state`.
    pub fn open_state(&self, id: PanelId) -> (bool, bool) {
        (self.states[id as usize].open, self.states[id as usize].collapsed)
    }

    pub fn set_open_state(&mut self, id: PanelId, (open, collapsed): (bool, bool)) {
        self.states[id as usize].open = open;
        self.states[id as usize].collapsed = collapsed;
    }

    /// Opens a closed panel, closes an open one (the panel shortcuts, as JOSM's toggle dialogs).
    pub fn toggle(&mut self, id: PanelId) {
        let state = &mut self.states[id as usize];
        state.open = !state.open;
        state.collapsed = false;
    }

    pub fn toggles(&mut self, ui: &mut Ui) {
        for id in DISPLAY_ORDER {
            ui.checkbox(&mut self.states[id as usize].open, id.title());
        }
    }

    pub fn store(&self, storage: &mut dyn eframe::Storage) {
        let dock_code = |dock: Dock| Dock::ALL.iter().position(|&candidate| candidate == dock).unwrap();
        let serialized: Vec<String> = self
            .states
            .iter()
            .map(|state| format!("{},{},{},{},{},{},{}", state.open as u8, state.collapsed as u8, dock_code(state.dock), state.height, state.width, state.order, dock_code(state.back)))
            .collect();
        storage.set_string("panels", serialized.join(";"));
    }

    pub fn restore(&mut self, storage: &dyn eframe::Storage) {
        let Some(serialized) = storage.get_string("panels") else { return };
        let parse_dock = |code: &str| code.parse::<usize>().ok().and_then(|i| Dock::ALL.get(i).copied()).unwrap_or(Dock::Right);
        for (i, panel_text) in serialized.split(';').enumerate().take(self.states.len()) {
            let fields: Vec<&str> = panel_text.split(',').collect();
            let state = &mut self.states[i];
            match fields[..] {
                // format from before docking: open, collapsed, detached, height
                [open, collapsed, detached, height] => {
                    (state.open, state.collapsed, state.height) = (open == "1", collapsed == "1", height.parse().unwrap_or(150.0));
                    state.dock = if detached == "1" { Dock::Float } else { Dock::Right };
                }
                [open, collapsed, dock, height, width, order, back] => {
                    (state.open, state.collapsed, state.height, state.width) = (open == "1", collapsed == "1", height.parse().unwrap_or(150.0), width.parse().unwrap_or(360.0));
                    (state.dock, state.order, state.back) = (parse_dock(dock), order.parse().unwrap_or(0), parse_dock(back));
                }
                _ => {}
            }
        }
    }

    /// Open panels of a dock, in order.
    fn open_panels_in(&self, dock: Dock) -> Vec<PanelId> {
        let mut panels: Vec<PanelId> = DISPLAY_ORDER.into_iter().filter(|&id| self.states[id as usize].open && self.states[id as usize].dock == dock).collect();
        panels.sort_by_key(|&id| self.states[id as usize].order);
        panels
    }

    pub fn any(&self, dock: Dock) -> bool {
        DISPLAY_ORDER.iter().any(|&id| self.states[id as usize].open && self.states[id as usize].dock == dock)
    }

    /// Puts a panel in a dock, before the `index`-th open panel there.
    fn move_to(&mut self, id: PanelId, dock: Dock, index: usize) {
        let open_others = self.open_panels_in(dock).into_iter().filter(|&other| other != id).collect::<Vec<_>>();
        let mut all_in_dock: Vec<PanelId> = DISPLAY_ORDER.into_iter().filter(|&other| other != id && self.states[other as usize].dock == dock).collect();
        all_in_dock.sort_by_key(|&other| self.states[other as usize].order);
        let insert_at = open_others.get(index).and_then(|before| all_in_dock.iter().position(|other| other == before)).unwrap_or(all_in_dock.len());
        all_in_dock.insert(insert_at, id);
        for (order, other) in all_in_dock.into_iter().enumerate() {
            self.states[other as usize].order = order as u8;
        }
        let state = &mut self.states[id as usize];
        state.dock = dock;
        state.open = true;
        if !matches!(dock, Dock::Float | Dock::Separate) {
            state.back = dock;
        }
    }
}

pub fn target(dataset: &DataSet, prim: Primitive) -> Target {
    match prim {
        Primitive::Node(_) => Target::Node,
        Primitive::Way(way) if dataset.ways[way as usize].is_closed() => Target::ClosedWay,
        Primitive::Way(_) => Target::Way,
        Primitive::Relation(_) if dataset.tag(prim, "type") == Some("multipolygon") => Target::Multipolygon,
        Primitive::Relation(_) => Target::Relation,
    }
}

// ---------------- small drawing helpers ----------------

fn body_font() -> FontId {
    FontId::proportional(12.0)
}

/// "1 way", "3 nodes".
fn kind_count_label(kind: Kind, count: usize) -> String {
    let count_text = i18n::group_digits(count as i64);
    match (kind, i18n::is_plural(count)) {
        (Kind::Node, false) => tr!("{count} node", count = count_text),
        (Kind::Node, true) => tr!("{count} nodes", count = count_text),
        (Kind::Way, false) => tr!("{count} way", count = count_text),
        (Kind::Way, true) => tr!("{count} ways", count = count_text),
        (Kind::Relation, false) => tr!("{count} relation", count = count_text),
        (Kind::Relation, true) => tr!("{count} relations", count = count_text),
    }
}

/// "way 482 913 207".
fn kind_with_id_label(kind: Kind, id: i64) -> String {
    let id_text = i18n::group_digits(id);
    match kind {
        Kind::Node => tr!("node {id}", id = id_text),
        Kind::Way => tr!("way {id}", id = id_text),
        Kind::Relation => tr!("relation {id}", id = id_text),
    }
}

/// "1 way", "3 nodes", "5 objects".
fn selection_count_label(selection: &[Primitive]) -> String {
    match selection.first() {
        None => String::new(),
        Some(first) if selection.iter().all(|prim| prim.kind() == first.kind()) => kind_count_label(first.kind(), selection.len()),
        _ => tr!("{count} objects", count = i18n::group_digits(selection.len() as i64)),
    }
}

pub(crate) fn prim_icon(dataset: &DataSet, prim: Primitive) -> ImageSource<'static> {
    match prim {
        Primitive::Node(_) if !dataset.tags(prim).is_empty() => icon!("poi"),
        Primitive::Node(_) => icon!("node"),
        Primitive::Way(_) if dataset.tag(prim, "building").is_some_and(|value| value != "no") => icon!("building"),
        Primitive::Way(way) if dataset.ways[way as usize].is_closed() && !dataset.tags(prim).is_empty() => icon!("area"),
        Primitive::Way(way) if dataset.ways[way as usize].is_closed() => icon!("closed-way"),
        Primitive::Way(_) => icon!("way"),
        Primitive::Relation(_) if dataset.tag(prim, "type") == Some("multipolygon") => icon!("multipolygon"),
        Primitive::Relation(_) => icon!("relation"),
    }
}

/// "Résidence Port Royal (5 nodes)": name, else preset, else kind and id; then the size.
pub(crate) fn prim_row_label(dataset: &DataSet, presets: &presets::Presets, prim: Primitive) -> String {
    let base = dataset
        .tag(prim, "name")
        .or_else(|| dataset.tag(prim, "ref"))
        .map(str::to_string)
        .or_else(|| presets.best(target(dataset, prim), &|key| dataset.tag(prim, key).map(str::to_string)).map(|i| presets.items[i].name.clone()))
        .unwrap_or_else(|| kind_with_id_label(prim.kind(), dataset.meta(prim).id));
    match prim {
        Primitive::Way(way_index) => {
            let way = &dataset.ways[way_index as usize];
            let distinct_node_count = way.nodes.len() - usize::from(way.is_closed() && way.nodes.len() > 1);
            format!("{base} ({})", kind_count_label(Kind::Node, distinct_node_count))
        }
        Primitive::Relation(relation_index) => {
            let member_count = dataset.relations[relation_index as usize].members.len();
            let members = if i18n::is_plural(member_count) { tr!("{count} members", count = member_count) } else { tr!("{count} member", count = member_count) };
            format!("{base} ({members})")
        }
        Primitive::Node(_) => base,
    }
}

/// Text cut with "…" to fit `width`, vertically centred on `pos`. Returns where it was drawn.
fn paint_text_fit(ui: &Ui, pos: egui::Pos2, text: &str, font: FontId, color: egui::Color32, width: f32) -> Rect {
    let job = egui::text::LayoutJob { wrap: egui::text::TextWrapping::truncate_at_width(width.max(10.0)), ..egui::text::LayoutJob::simple_singleline(text.to_string(), font, color) };
    let galley = ui.painter().layout_job(job);
    let text_rect = Rect::from_min_size(egui::pos2(pos.x, pos.y - galley.size().y / 2.0), galley.size());
    ui.painter().galley(text_rect.min, galley, color);
    text_rect
}

/// One full-width 24 px list row: icon, label, a note aligned right.
pub(crate) fn list_row(ui: &mut Ui, selected: bool, icon_source: ImageSource<'static>, label: &str, note: &str, strong: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    let background = if selected { theme::SEL_BG } else if response.hovered() { theme::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, background);
    icons::paint(ui, icon_source, egui::pos2(rect.left() + 15.0, rect.center().y), 14.0, if selected { theme::SEL_ICON } else { theme::ICON });
    let mut label_right = rect.right() - 8.0;
    if !note.is_empty() {
        let note_galley = ui.painter().layout_no_wrap(note.to_string(), body_font(), if selected { theme::SEL_NOTE } else { theme::WEAK });
        label_right -= note_galley.size().x;
        ui.painter().galley(egui::pos2(label_right, rect.center().y - note_galley.size().y / 2.0), note_galley, theme::WEAK);
        label_right -= 8.0;
    }
    let font = if strong { theme::semibold(12.0) } else { body_font() };
    let label_left = rect.left() + 30.0;
    paint_text_fit(ui, egui::pos2(label_left, rect.center().y), label, font, if selected { theme::SEL_TEXT } else { theme::TEXT }, label_right - label_left);
    response
}

/// Weak one-line message inside a panel, for other modules.
pub fn message(ui: &mut Ui, text: &str) {
    weak_message(ui, text);
}

/// One line of body text cut to `width`.
pub fn fit_text(ui: &Ui, pos: egui::Pos2, text: &str, color: egui::Color32, width: f32) {
    paint_text_fit(ui, pos, text, body_font(), color, width);
}

/// Weak one-line message inside a panel ("Nothing selected").
fn weak_message(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    paint_text_fit(ui, egui::pos2(rect.left() + 8.0, rect.center().y), text, body_font(), theme::WEAK, rect.width() - 16.0);
}

/// Bar of 24 px icon buttons under a panel, with a hairline on top.
pub(crate) fn button_bar(ui: &mut Ui, add_buttons: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0_f32, theme::BORDER));
    let inner = rect.shrink2(Vec2::new(6.0, 5.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.spacing_mut().item_spacing.x = 4.0;
    add_buttons(&mut child);
}

// ---------------- the column ----------------

/// Short count shown after the panel title.
fn title_detail(app: &App, id: PanelId) -> String {
    let Some(layer) = app.layer() else { return String::new() };
    match id {
        PanelId::Tags => match layer.selection[..] {
            [] => String::new(),
            [prim] => kind_with_id_label(prim.kind(), layer.dataset.meta(prim).id),
            _ => selection_count_label(&layer.selection),
        },
        PanelId::Selection => selection_count_label(&layer.selection),
        PanelId::Relations => (0..layer.dataset.relations.len() as u32).filter(|&relation| layer.dataset.is_live(Primitive::Relation(relation))).count().to_string(),
        PanelId::Preset => current_preset(app).map(|i| app.presets.items[i].name.clone()).unwrap_or_default(),
        PanelId::Validation => crate::validation::detail(app),
        _ => String::new(),
    }
}

fn title_strip(app: &mut App, ui: &mut Ui, id: PanelId) {
    let state = app.panels.states[id as usize];
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click_and_drag());
    app.panels.title_strips.push((state.dock, id, rect));
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::HEADER);
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0_f32, theme::BORDER));
    // caret: down when open, right when collapsed
    let caret_center = egui::pos2(rect.left() + 10.5, rect.center().y);
    let caret_points = if state.collapsed {
        vec![caret_center + Vec2::new(-2.0, -3.5), caret_center + Vec2::new(2.5, 0.0), caret_center + Vec2::new(-2.0, 3.5)]
    } else {
        vec![caret_center + Vec2::new(-3.5, -2.0), caret_center + Vec2::new(3.5, -2.0), caret_center + Vec2::new(0.0, 2.5)]
    };
    painter.add(Shape::convex_polygon(caret_points, theme::WEAK, Stroke::NONE));
    let buttons_left = rect.right() - 6.0 - 42.0;
    let title_rect = paint_text_fit(ui, egui::pos2(rect.left() + 21.0, rect.center().y), id.title(), theme::semibold(12.0), theme::MENU_TEXT, buttons_left - rect.left() - 27.0);
    let detail = title_detail(app, id);
    if !detail.is_empty() {
        paint_text_fit(ui, egui::pos2(title_rect.right() + 6.0, rect.center().y), &detail, body_font(), theme::WEAK, buttons_left - title_rect.right() - 10.0);
    }
    // i-th 20 px button from the right edge
    let button_rect = |i: f32| Rect::from_min_size(egui::pos2(rect.right() - 6.0 - 20.0 * (i + 1.0) - 2.0 * i, rect.top() + 2.0), Vec2::splat(20.0));
    let state_mut = &mut app.panels.states[id as usize];
    if icons::button_at(ui, button_rect(0.0), ui.id().with(("close", id as usize)), icon!("close"), tr!("Close panel"), true, false).clicked() {
        state_mut.open = false;
    }
    let detach_clicked = icons::button_at(ui, button_rect(1.0), ui.id().with(("detach", id as usize)), icon!("detach"), tr!("Detach panel"), true, false).clicked();
    if response.clicked() {
        state_mut.collapsed = !state_mut.collapsed;
    }
    if detach_clicked {
        app.panels.move_to(id, Dock::Float, usize::MAX);
    }
    if response.drag_started() {
        app.panels.dragged_panel = Some(id);
    }
    response.on_hover_text(tr!("Click: collapse · drag: move the panel (column, bottom, window) · right-click: dock")).context_menu(|ui| {
        for dock in Dock::ALL {
            if ui.add_enabled(dock != state.dock, egui::Button::new(dock.label())).clicked() {
                app.panels.move_to(id, dock, usize::MAX);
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
        for id in app.panels.open_panels_in(dock) {
            let state = app.panels.states[id as usize];
            title_strip(app, ui, id);
            if state.collapsed {
                continue;
            }
            egui::ScrollArea::vertical().id_salt(id as usize).auto_shrink([false, true]).max_height(state.height).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                panel_body(app, ui, id);
            });
            panel_footer(app, ui, id);
            // the section's bottom border doubles as a handle to resize it
            let (handle_rect, handle) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::drag());
            let handle_hot = handle.hovered() || handle.dragged();
            ui.painter().hline(handle_rect.x_range(), handle_rect.top() + 0.5, Stroke::new(1.0_f32, if handle_hot { theme::SEL_BORDER } else { theme::BORDER }));
            if handle_hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            if handle.dragged() {
                let height = &mut app.panels.states[id as usize].height;
                *height = (*height + handle.drag_delta().y).clamp(40.0, 1200.0);
            }
        }
    });
}

/// The bottom band: its panels side by side, each as wide as the user made it (the last takes the rest).
pub fn bottom_band(app: &mut App, ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let ids = app.panels.open_panels_in(Dock::Bottom);
    let panel_count = ids.len();
    let mut x = rect.left();
    for (k, id) in ids.into_iter().enumerate() {
        let width_reserved_for_rest = (panel_count - k - 1) as f32 * 164.0;
        let width = if k + 1 == panel_count { rect.right() - x } else { app.panels.states[id as usize].width.clamp(160.0, (rect.right() - x - width_reserved_for_rest).max(160.0)) };
        let panel_rect = Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(x + width, rect.bottom()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(panel_rect).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(panel_rect.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing = Vec2::ZERO;
        child.set_max_width(width);
        title_strip(app, &mut child, id);
        if !app.panels.states[id as usize].collapsed {
            if id == PanelId::View3d {
                panel_body(app, &mut child, id);
            } else {
                let body_height = child.available_height() - footer_height(id);
                egui::ScrollArea::vertical().id_salt(("bottom", id as usize)).auto_shrink([false, false]).max_height(body_height).show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    panel_body(app, ui, id);
                });
            }
            panel_footer(app, &mut child, id);
        }
        x += width;
        if k + 1 < panel_count {
            // the gap between two panels resizes the left one
            let handle_rect = Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(x + 4.0, rect.bottom()));
            let handle = ui.interact(handle_rect, ui.id().with(("bottom-split", id as usize)), Sense::drag());
            let handle_hot = handle.hovered() || handle.dragged();
            ui.painter().vline(x + 2.0, rect.y_range(), Stroke::new(1.0_f32, if handle_hot { theme::SEL_BORDER } else { theme::BORDER }));
            if handle_hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if handle.dragged() {
                app.panels.states[id as usize].width = (width + handle.drag_delta().x).max(160.0);
            }
            x += 4.0;
        }
    }
    ui.allocate_rect(rect, Sense::hover());
}

fn footer_height(id: PanelId) -> f32 {
    if matches!(id, PanelId::Layers | PanelId::Tags | PanelId::Relations) { 34.0 } else { 0.0 }
}

/// While a title strip is dragged: the drop zones, the place it would go, and the move on release.
pub fn drop_overlay(app: &mut App, ctx: &egui::Context) {
    let title_strips = std::mem::take(&mut app.panels.title_strips);
    let Some(id) = app.panels.dragged_panel else { return };
    let Some(pointer) = ctx.pointer_latest_pos() else { return };
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.panels.dragged_panel = None;
        return;
    }
    let window = ctx.content_rect();
    let (top, bottom) = (window.top() + 60.0, window.bottom() - 24.0);
    let side_zone_width = (window.width() * 0.18).clamp(160.0, 360.0);
    let zones = [
        (Dock::Left, Rect::from_min_max(egui::pos2(window.left(), top), egui::pos2(window.left() + side_zone_width, bottom))),
        (Dock::Right, Rect::from_min_max(egui::pos2(window.right() - side_zone_width, top), egui::pos2(window.right(), bottom))),
        (Dock::Bottom, Rect::from_min_max(egui::pos2(window.left() + side_zone_width, bottom - (bottom - top) * 0.28), egui::pos2(window.right() - side_zone_width, bottom))),
    ];
    let target_dock = zones.iter().find(|zone| zone.1.contains(pointer)).map_or(Dock::Float, |zone| zone.0);
    // place in the dock: before the first title strip past the pointer
    let horizontal = target_dock == Dock::Bottom;
    let mut other_strips: Vec<Rect> = title_strips.iter().filter(|strip| strip.0 == target_dock && strip.1 != id).map(|strip| strip.2).collect();
    other_strips.sort_by(|a, b| if horizontal { a.left().total_cmp(&b.left()) } else { a.top().total_cmp(&b.top()) });
    let index = other_strips.iter().filter(|strip| if horizontal { strip.center().x < pointer.x } else { strip.center().y < pointer.y }).count();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dock-overlay")));
    for (dock, zone) in zones {
        let is_target = dock == target_dock;
        painter.rect(
            zone.shrink(4.0),
            4.0,
            if is_target { theme::ACCENT.gamma_multiply(0.22) } else { egui::Color32::from_black_alpha(40) },
            Stroke::new(if is_target { 2.0 } else { 1.0_f32 }, if is_target { theme::ACCENT } else { theme::BORDER }),
            egui::StrokeKind::Inside,
        );
        painter.text(zone.center(), Align2::CENTER_CENTER, dock.label(), theme::semibold(13.0), if is_target { theme::SEL_TEXT } else { theme::WEAK });
    }
    if target_dock != Dock::Float {
        if let Some(strip) = other_strips.get(index).or(other_strips.last()) {
            let after = index >= other_strips.len();
            let insertion_line = if horizontal {
                let x = if after { strip.right() } else { strip.left() };
                [egui::pos2(x, strip.top()), egui::pos2(x, bottom)]
            } else {
                let y = if after { strip.bottom() } else { strip.top() };
                [egui::pos2(strip.left(), y), egui::pos2(strip.right(), y)]
            };
            painter.line_segment(insertion_line, Stroke::new(3.0_f32, theme::ACCENT));
        }
    } else {
        painter.rect_stroke(Rect::from_min_size(pointer - Vec2::new(40.0, 10.0), Vec2::new(320.0, 240.0)), 4.0, Stroke::new(1.5_f32, theme::ACCENT), egui::StrokeKind::Inside);
    }
    let ghost = Rect::from_min_size(pointer + Vec2::new(12.0, 8.0), Vec2::new(180.0, 22.0));
    painter.rect(ghost, 3.0, theme::HEADER, Stroke::new(1.0_f32, theme::ACCENT), egui::StrokeKind::Inside);
    painter.text(ghost.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, id.title(), theme::semibold(12.0), theme::MENU_TEXT);
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    if ctx.input(|i| i.pointer.primary_released()) {
        app.panels.dragged_panel = None;
        if target_dock == Dock::Float {
            app.panels.new_window_position = Some((id, pointer - Vec2::new(40.0, 10.0)));
        }
        app.panels.move_to(id, target_dock, index);
    }
    ctx.request_repaint();
}

pub fn detached(app: &mut App, ctx: &egui::Context) {
    let new_window_position = app.panels.new_window_position.take();
    for id in app.panels.open_panels_in(Dock::Float) {
        let state = app.panels.states[id as usize];
        let mut open = true;
        let mut dock_requested: Option<Dock> = None;
        let mut window = egui::Window::new(id.title())
            .id(egui::Id::new(("panel", id as usize)))
            .open(&mut open)
            .default_size([320.0, state.height + footer_height(id) + 34.0])
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(0));
        if let Some((_, position)) = new_window_position.filter(|placed| placed.0 == id) {
            window = window.current_pos(position);
        }
        window.show(ctx, |ui| dock_requested = window_contents(app, ui, id));
        app.panels.states[id as usize].open = open;
        if let Some(dock) = dock_requested {
            app.panels.move_to(id, dock, usize::MAX);
        }
    }
    for id in app.panels.open_panels_in(Dock::Separate) {
        let state = app.panels.states[id as usize];
        let viewport_id = egui::ViewportId::from_hash_of(("panel", id as usize));
        // hidden until painted once, as eframe does for the main window: Windows shows a new window at a
        // default size for a moment otherwise
        let painted_id = egui::Id::new(("painted", viewport_id));
        let painted = ctx.data(|data| data.get_temp::<bool>(painted_id)).unwrap_or(false);
        if !painted {
            ctx.data_mut(|data| data.insert_temp(painted_id, true));
            ctx.request_repaint();
        }
        let viewport = egui::ViewportBuilder::default().with_title(id.title()).with_inner_size([360.0, state.height.max(300.0)]).with_visible(painted);
        let (dock_requested, closed) = ctx.show_viewport_immediate(viewport_id, viewport, |ui, _| {
            let mut dock_requested = None;
            egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL)).show_inside(ui, |ui| dock_requested = window_contents(app, ui, id));
            (dock_requested, ui.input(|input| input.viewport().close_requested()))
        });
        if closed {
            app.panels.states[id as usize].open = false;
        }
        if let Some(dock) = dock_requested {
            app.panels.move_to(id, dock, usize::MAX);
        }
    }
}

/// A detached panel and its button bar; returns where the user asked to put it.
fn window_contents(app: &mut App, ui: &mut Ui, id: PanelId) -> Option<Dock> {
    let state = app.panels.states[id as usize];
    let mut dock_requested = None;
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    if id == PanelId::View3d {
        // fills the window as the user sized it: inside a scroll area it would grow without end
        panel_body(app, ui, id);
    } else {
        // the bars below get their height first, and content that is too wide is cut: the window would grow to fit
        // both, at every frame
        let available = ui.available_rect_before_wrap();
        let mut body = ui.new_child(UiBuilder::new().max_rect(available).layout(egui::Layout::top_down(egui::Align::Min)));
        body.set_clip_rect(ui.clip_rect().intersect(Rect::everything_left_of(available.right())));
        egui::ScrollArea::vertical().max_height((available.height() - footer_height(id) - 34.0).max(40.0)).show(&mut body, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            panel_body(app, ui, id);
        });
        ui.allocate_space(Vec2::new(available.width(), body.min_rect().height()));
    }
    panel_footer(app, ui, id);
    button_bar(ui, |ui| {
        if ui.button(tr!("Reattach")).on_hover_text(state.back.label()).clicked() {
            dock_requested = Some(if matches!(state.back, Dock::Float | Dock::Separate) { Dock::Right } else { state.back });
        }
        ui.menu_button(tr!("Dock…"), |ui| {
            for dock in [Dock::Right, Dock::Left, Dock::Bottom] {
                if ui.button(dock.label()).clicked() {
                    dock_requested = Some(dock);
                }
            }
        });
        if state.dock == Dock::Separate {
            if ui.button(tr!("Into the main window")).on_hover_text(tr!("Floating window inside the main window")).clicked() {
                dock_requested = Some(Dock::Float);
            }
        } else if ui.button(tr!("Separate window")).on_hover_text(tr!("Window of its own, for another screen")).clicked() {
            dock_requested = Some(Dock::Separate);
        }
    });
    dock_requested
}

fn panel_body(app: &mut App, ui: &mut Ui, id: PanelId) {
    match id {
        PanelId::Layers => layers(app, ui),
        PanelId::Tags => tags_panel(app, ui),
        PanelId::Preset => preset_panel(app, ui),
        PanelId::Selection => selection(app, ui),
        PanelId::Relations => crate::relations::panel(app, ui),
        PanelId::Validation => crate::validation::panel(app, ui),
        PanelId::Building3d => crate::building3d::panel(app, ui),
        PanelId::Measurement => crate::measurement::panel(app, ui),
        PanelId::Filters => crate::filters::panel(app, ui),
        PanelId::CommandStack => command_stack(app, ui),
        PanelId::View3d => {
            let state = app.panels.states[PanelId::View3d as usize];
            // in a column: the section's height; at the bottom: all of it; in a window: what the window leaves
            // above its button bar. Floored: a fraction of a pixel more than offered makes a window grow each frame
            let view_height = match state.dock {
                Dock::Float | Dock::Separate => (ui.available_height() - 34.0 - 1.0).floor(),
                Dock::Bottom => (ui.available_height() - 1.0).floor(),
                _ => state.height,
            };
            // the 3D building edit mode shows the map here, its 3D taking the main viewport
            if app.edit3d.is_some() {
                crate::edit3d::map_slot(app, ui, view_height);
            } else {
                crate::view3d::panel(app, ui, view_height);
            }
        }
    }
}

fn panel_footer(app: &mut App, ui: &mut Ui, id: PanelId) {
    match id {
        PanelId::Layers => layers_bar(app, ui),
        PanelId::Tags => tags_bar(app, ui),
        PanelId::Relations => crate::relations::bar(app, ui),
        _ => {}
    }
}

// ---------------- layers ----------------

/// The visibility check box of a layer row.
fn paint_visibility_checkbox(ui: &Ui, checkbox_rect: Rect, checked: bool, hovered: bool) {
    if checked {
        ui.painter().rect_filled(checkbox_rect, 2.0, theme::ACCENT);
        let center = checkbox_rect.center();
        ui.painter().add(Shape::line(vec![center + Vec2::new(-3.5, 0.0), center + Vec2::new(-1.0, 2.5), center + Vec2::new(3.5, -2.5)], Stroke::new(1.5_f32, egui::Color32::WHITE)));
    } else {
        ui.painter().rect(checkbox_rect, 2.0, theme::FIELD, Stroke::new(1.0_f32, if hovered { theme::WEAK } else { theme::DISABLED }), egui::StrokeKind::Inside);
    }
}

/// Background imagery, under the data layers: visibility, name, opacity (mouse wheel on the row).
fn imagery_row(app: &mut App, ui: &mut Ui) {
    let Some(source) = app.imagery.active.and_then(|i| app.imagery.sources.get(i)).cloned() else { return };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    let selected = app.panels.imagery_selected;
    if selected {
        ui.painter().rect_filled(rect, 0.0, theme::SEL_BG);
    }
    if response.hovered() {
        if !selected {
            ui.painter().rect_filled(rect, 0.0, theme::HOVER);
        }
        let navigation = crate::navigation::Navigation::read(ui);
        // from end to end in 250 points of two-finger scroll
        let opacity_change = 0.05 * navigation.wheel_notches as f32 + navigation.scroll.y / 250.0;
        if opacity_change != 0.0 {
            let imagery = &mut app.imagery;
            imagery.opacity = (imagery.opacity + opacity_change).clamp(0.1, 1.0);
        }
    }
    let checkbox_rect = Rect::from_center_size(egui::pos2(rect.left() + 14.5, rect.center().y), Vec2::splat(13.0));
    let checkbox = ui.interact(checkbox_rect.expand(3.0), ui.id().with("imagery_visible"), Sense::click()).on_hover_text(tr!("Imagery visible"));
    let visible = app.imagery.visible;
    paint_visibility_checkbox(ui, checkbox_rect, visible, checkbox.hovered());
    let text_color = if selected { theme::SEL_TEXT } else if visible { theme::TEXT } else { theme::WEAK };
    icons::paint(ui, icon!("imagery"), egui::pos2(rect.left() + 36.0, rect.center().y), 14.0, if selected { theme::SEL_ICON } else { text_color });
    let note = tr!("opacity {percent}%", percent = (app.imagery.opacity * 100.0).round());
    let note_galley = ui.painter().layout_no_wrap(note, body_font(), theme::WEAK);
    let note_left = rect.right() - 8.0 - note_galley.size().x;
    ui.painter().galley(egui::pos2(note_left, rect.center().y - note_galley.size().y / 2.0), note_galley, theme::WEAK);
    let font = if selected { theme::semibold(12.0) } else { body_font() };
    paint_text_fit(ui, egui::pos2(rect.left() + 51.0, rect.center().y), &source.name, font, text_color, note_left - rect.left() - 59.0);
    let row_clicked = response.on_hover_text(tr!("Mouse wheel: opacity. Source, offset: Imagery menu.")).clicked();
    if checkbox.clicked() {
        app.imagery.visible = !visible;
    } else if row_clicked {
        app.panels.imagery_selected = true;
    }
}

/// What was clicked on the row of a layer that is only shown.
enum ShownLayerClick {
    Visibility,
    Name,
    Remove,
}

/// Row of a layer that is only shown (GPX track, notes): visibility, name, a note and a button to remove it.
fn shown_layer_row(ui: &mut Ui, id: egui::Id, icon: egui::ImageSource<'static>, name: &str, note: &str, visible: bool) -> Option<ShownLayerClick> {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, theme::HOVER);
    }
    let checkbox_rect = Rect::from_center_size(egui::pos2(rect.left() + 14.5, rect.center().y), Vec2::splat(13.0));
    let checkbox = ui.interact(checkbox_rect.expand(3.0), id.with("visible"), Sense::click()).on_hover_text(tr!("Layer visible"));
    paint_visibility_checkbox(ui, checkbox_rect, visible, checkbox.hovered());
    let text_color = if visible { theme::TEXT } else { theme::WEAK };
    icons::paint(ui, icon, egui::pos2(rect.left() + 36.0, rect.center().y), 14.0, text_color);
    let remove_rect = Rect::from_center_size(egui::pos2(rect.right() - 14.0, rect.center().y), Vec2::splat(20.0));
    let remove = icons::button_at(ui, remove_rect, id.with("remove"), icon!("close"), tr!("Remove this layer"), true, false);
    let note_galley = ui.painter().layout_no_wrap(note.to_string(), body_font(), theme::WEAK);
    let note_left = remove_rect.left() - 6.0 - note_galley.size().x;
    ui.painter().galley(egui::pos2(note_left, rect.center().y - note_galley.size().y / 2.0), note_galley, theme::WEAK);
    paint_text_fit(ui, egui::pos2(rect.left() + 51.0, rect.center().y), name, body_font(), text_color, note_left - rect.left() - 59.0);
    if checkbox.clicked() {
        Some(ShownLayerClick::Visibility)
    } else if remove.clicked() {
        Some(ShownLayerClick::Remove)
    } else {
        response.on_hover_text(tr!("Click: zoom to this layer")).clicked().then_some(ShownLayerClick::Name)
    }
}

/// GPX tracks and notes, between the data layers and the imagery.
fn shown_layers(app: &mut App, ui: &mut Ui) {
    let mut removed_gpx = None;
    for (i, gpx_layer) in app.gpx_layers.iter_mut().enumerate() {
        let note = tr!("{count} pts", count = i18n::group_digits(gpx_layer.point_count() as i64));
        match shown_layer_row(ui, ui.id().with(("gpx_layer", i)), icon!("gpx-track"), &gpx_layer.name, &note, gpx_layer.visible) {
            Some(ShownLayerClick::Visibility) => gpx_layer.visible = !gpx_layer.visible,
            Some(ShownLayerClick::Remove) => removed_gpx = Some(i),
            Some(ShownLayerClick::Name) => {
                if let Some(bbox) = gpx_layer.bbox() {
                    app.view.fit(bbox);
                }
            }
            None => {}
        }
    }
    if let Some(i) = removed_gpx {
        app.gpx_layers.remove(i);
    }
    if app.notes.notes.is_empty() {
        return;
    }
    let note = tr!("{count} notes", count = app.notes.notes.len());
    match shown_layer_row(ui, ui.id().with("notes_layer"), icon!("note"), tr!("Notes"), &note, app.notes.visible) {
        Some(ShownLayerClick::Visibility) => app.notes.visible = !app.notes.visible,
        Some(ShownLayerClick::Remove) => app.notes.clear(),
        Some(ShownLayerClick::Name) => {
            let positions = app.notes.notes.iter().map(|note| osm::latlon_to_mercator(note.lat, note.lon));
            let bbox = positions.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |bbox, position| [bbox[0].min(position[0]), bbox[1].min(position[1]), bbox[2].max(position[0]), bbox[3].max(position[1])]);
            app.view.fit(bbox);
        }
        None => {}
    }
}

fn layers(app: &mut App, ui: &mut Ui) {
    if app.layers.is_empty() && app.imagery.active.is_none() && app.gpx_layers.is_empty() && app.notes.notes.is_empty() {
        return weak_message(ui, tr!("No layer: File › New Layer"));
    }
    for i in 0..app.layers.len() {
        let active = app.active == Some(i) && !app.panels.imagery_selected;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
        let layer = &app.layers[i];
        let background = if active { theme::SEL_BG } else if response.hovered() { theme::HOVER } else { egui::Color32::TRANSPARENT };
        ui.painter().rect_filled(rect, 0.0, background);
        let checkbox_rect = Rect::from_center_size(egui::pos2(rect.left() + 14.5, rect.center().y), Vec2::splat(13.0));
        let checkbox = ui.interact(checkbox_rect.expand(3.0), ui.id().with(("layer_visible", &layer.uid)), Sense::click()).on_hover_text(tr!("Layer visible"));
        paint_visibility_checkbox(ui, checkbox_rect, layer.visible, checkbox.hovered());
        let text_color = if active { theme::SEL_TEXT } else if layer.visible { theme::TEXT } else { theme::WEAK };
        icons::paint(ui, icon!("layers"), egui::pos2(rect.left() + 36.0, rect.center().y), 14.0, if active { theme::SEL_ICON } else { text_color });
        let object_count = layer.dataset.nodes.len() + layer.dataset.ways.len() + layer.dataset.relations.len();
        let note = tr!("{count} obj.", count = i18n::group_digits(object_count as i64));
        let note_galley = ui.painter().layout_no_wrap(note, body_font(), if active { theme::SEL_NOTE } else { theme::WEAK });
        let note_left = rect.right() - 8.0 - note_galley.size().x;
        ui.painter().galley(egui::pos2(note_left, rect.center().y - note_galley.size().y / 2.0), note_galley, theme::WEAK);
        let name = format!("{}{}", layer.name, if layer.unsaved() { " *" } else { "" });
        let font = if active { theme::semibold(12.0) } else { body_font() };
        paint_text_fit(ui, egui::pos2(rect.left() + 51.0, rect.center().y), &name, font, text_color, note_left - rect.left() - 59.0);
        let (nodes, ways, relations) = (layer.dataset.nodes.len(), layer.dataset.ways.len(), layer.dataset.relations.len());
        let tooltip = if layer.unsaved() {
            tr!("{nodes} nodes, {ways} ways, {relations} relations — unsaved changes", nodes = nodes, ways = ways, relations = relations)
        } else {
            tr!("{nodes} nodes, {ways} ways, {relations} relations", nodes = nodes, ways = ways, relations = relations)
        };
        if checkbox.clicked() {
            app.layers[i].visible = !app.layers[i].visible;
        } else if response.on_hover_text(tooltip).clicked() {
            app.panels.imagery_selected = false;
            app.active = Some(i);
            app.map.reset();
        }
    }
    shown_layers(app, ui);
    imagery_row(app, ui);
}

fn layers_bar(app: &mut App, ui: &mut Ui) {
    if app.imagery.active.is_none() {
        app.panels.imagery_selected = false;
    }
    let imagery_selected = app.panels.imagery_selected;
    let (layer_count, active_layer) = (app.layers.len(), app.active.filter(|_| !imagery_selected));
    button_bar(ui, |ui| {
        if icons::button(ui, 24.0, icon!("arrow-up"), tr!("Move layer up"), active_layer.is_some_and(|i| i > 0), false).clicked() {
            let i = active_layer.unwrap();
            app.layers.swap(i, i - 1);
            app.active = Some(i - 1);
        }
        if icons::button(ui, 24.0, icon!("arrow-down"), tr!("Move layer down"), active_layer.is_some_and(|i| i + 1 < layer_count), false).clicked() {
            let i = active_layer.unwrap();
            app.layers.swap(i, i + 1);
            app.active = Some(i + 1);
        }
        let merge_button = icons::button(ui, 24.0, icon!("merge-layers"), tr!("Merge this layer into another layer"), active_layer.is_some() && layer_count > 1, false);
        egui::Popup::menu(&merge_button).show(|ui| {
            let source = active_layer.unwrap_or_default();
            for target in (0..layer_count).filter(|&i| i != source) {
                if ui.button(&app.layers[target].name).clicked() {
                    app.merge_layer(source, target);
                }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tooltip = if imagery_selected { tr!("Remove imagery") } else { tr!("Delete layer") };
            if icons::button(ui, 24.0, icon!("delete"), tooltip, active_layer.is_some() || imagery_selected, false).clicked() {
                if imagery_selected {
                    app.imagery.active = None;
                    app.panels.imagery_selected = false;
                } else {
                    app.pending.push(crate::keymap::Action::CloseLayer);
                }
            }
        });
    });
}

// ---------------- command stack ----------------

/// JOSM's Command Stack: the undo history, oldest first, then what can be redone (dimmed). A click goes back
/// or forward to just after that command.
fn command_stack(app: &mut App, ui: &mut Ui) {
    let Some(layer_index) = app.active else { return weak_message(ui, tr!("No layer")) };
    let dataset = &app.layers[layer_index].dataset;
    if dataset.undo_stack.is_empty() && dataset.redo_stack.is_empty() {
        return weak_message(ui, tr!("Nothing done yet in this layer"));
    }
    let undo_count = dataset.undo_stack.len();
    let names: Vec<(String, bool)> =
        dataset.undo_stack.iter().map(|command| (command.name.clone(), true)).chain(dataset.redo_stack.iter().rev().map(|command| (command.name.clone(), false))).collect();
    let mut wanted_undo_count = None;
    for (i, (name, done)) in names.iter().enumerate() {
        // the current state is the last command done
        let response = list_row(ui, i + 1 == undo_count, icon!("history"), name, if *done { "" } else { tr!("undone") }, false);
        if !done {
            ui.painter().rect_filled(response.rect, 0.0, theme::PANEL.gamma_multiply(0.5));
        }
        if response.on_hover_text(tr!("Click: go back to just after this command")).clicked() {
            wanted_undo_count = Some(i + 1);
        }
    }
    if let Some(wanted) = wanted_undo_count {
        let layer = &mut app.layers[layer_index];
        while layer.dataset.undo_stack.len() > wanted && layer.dataset.undo().is_some() {}
        while layer.dataset.undo_stack.len() < wanted && layer.dataset.redo().is_some() {}
        let dataset = &layer.dataset;
        layer.selection.retain(|&prim| dataset.is_live(prim));
        app.map.reset();
    }
}

// ---------------- selection ----------------

/// Rows listed at most in the selection panel.
const SELECTION_ROW_LIMIT: usize = 500;

fn selection(app: &mut App, ui: &mut Ui) {
    let Some(layer_index) = app.active.filter(|&i| !app.layers[i].selection.is_empty()) else {
        return weak_message(ui, tr!("Nothing selected"));
    };
    let layer = &app.layers[layer_index];
    let mut picked = None;
    for &prim in layer.selection.iter().take(SELECTION_ROW_LIMIT) {
        if list_row(ui, true, prim_icon(&layer.dataset, prim), &prim_row_label(&layer.dataset, &app.presets, prim), "", false).on_hover_text(describe(&layer.dataset, &app.presets, prim)).clicked() {
            picked = Some(prim);
        }
    }
    if layer.selection.len() > SELECTION_ROW_LIMIT {
        weak_message(ui, &tr!("… and {count} more", count = layer.selection.len() - SELECTION_ROW_LIMIT));
    }
    if let Some(prim) = picked {
        app.layers[layer_index].selection = vec![prim];
    }
}

// ---------------- tags ----------------

struct TagRow {
    /// Key as it is in the data, so that a renamed key can be found.
    original_key: String,
    key: String,
    value: String,
    /// The selected objects have different values for this key.
    mixed: bool,
}

#[derive(Default)]
pub struct TagsState {
    rows: Vec<TagRow>,
    /// (layer index, selection, data version) the rows were built for.
    built_for: Option<(usize, Vec<Primitive>, u64)>,
    new_key: String,
    new_value: String,
    /// Text being typed in the preset form's fields, by key.
    form_buffers: BTreeMap<String, String>,
    pub forced_preset: Option<usize>,
    /// Text field to focus next frame (a truncated cell that was clicked, or a bar button).
    focus_request: Option<egui::Id>,
    /// Selected rows (Ctrl+click adds, Shift+click a range), the one clicked or edited last at the end: Ctrl+C
    /// and the delete button act on all of them, the edit button on the last.
    selected_rows: Vec<usize>,
    /// The empty "new tag" row is shown (always when there is no tag).
    adding_tag: bool,
    /// Tag typed last in the table: offered in an empty "new tag" key field, to tag one object after another.
    last_entered_tag: Option<(String, String)>,
    /// Completion being chosen: field, text it was offered for, highlighted suggestion.
    completion: Option<(egui::Id, String, usize)>,
    /// Tags of the layer, for completion, with the layer's uid and data version they were read from.
    layer_vocabulary: Option<((String, u64), TagVocabulary)>,
    /// Tags of the presets, offered after the layer's: a new world or an empty layer has none of its own. Those of the
    /// server in use, then rosm's own.
    preset_vocabularies: Option<[TagVocabulary; 2]>,
}

/// Keys, and the values of each, most used first.
#[derive(Default)]
struct TagVocabulary {
    keys: Vec<String>,
    values_by_key: BTreeMap<String, Vec<String>>,
}

impl TagsState {
    /// key=value lines of the selected rows in table order, for Ctrl+C (None when no row is selected; rows whose
    /// values differ between the objects are left out).
    pub fn selected_tags(&self) -> Option<String> {
        if self.selected_rows.is_empty() {
            return None;
        }
        let lines: Vec<String> = (0..self.rows.len()).filter(|row| self.selected_rows.contains(row)).map(|row| &self.rows[row]).filter(|row| !row.mixed).map(|row| format!("{}={}", row.original_key, row.value)).collect();
        Some(lines.join("\n"))
    }

    /// The map was clicked: Ctrl+C copies objects again.
    pub fn unselect_rows(&mut self) {
        self.selected_rows.clear();
    }

    fn last_selected_row(&self) -> Option<usize> {
        self.selected_rows.last().copied()
    }

    /// A row was clicked: Ctrl toggles it, Shift selects the range from the row clicked last, else only it.
    fn click_row(&mut self, row: usize, modifiers: egui::Modifiers) {
        if modifiers.command {
            if let Some(position) = self.selected_rows.iter().position(|&selected| selected == row) {
                self.selected_rows.remove(position);
            } else {
                self.selected_rows.push(row);
            }
        } else if let (true, Some(anchor)) = (modifiers.shift, self.last_selected_row()) {
            self.selected_rows = if anchor <= row { (anchor..=row).collect() } else { (row..=anchor).rev().collect() };
        } else {
            self.selected_rows = vec![row];
        }
    }

    /// The server's presets changed: what was read from the previous ones, or points to them, is forgotten.
    pub fn presets_changed(&mut self) {
        self.preset_vocabularies = None;
        self.forced_preset = None;
    }

    /// Opens the "new tag" row with the keyboard in its key field.
    pub fn focus_new_tag(&mut self) {
        self.adding_tag = true;
        self.focus_request = Some(cell_id(None, "k"));
    }
}

/// `row` is None for the "new tag" row; `column` is "k" or "v".
fn cell_id(row: Option<usize>, column: &str) -> egui::Id {
    egui::Id::new(("tag_cell", row, column))
}

/// Value of `key` across the selection: (common value, whether values differ).
fn common_tag_value(dataset: &DataSet, selection: &[Primitive], key: &str) -> (Option<String>, bool) {
    let mut values = selection.iter().map(|&prim| dataset.tag(prim, key));
    let first = values.next().flatten();
    let mixed = values.any(|value| value != first);
    (first.map(str::to_string), mixed)
}

impl TagVocabulary {
    fn of_layer(dataset: &DataSet) -> TagVocabulary {
        let all_tags = dataset.nodes.iter().map(|node| &node.tags).chain(dataset.ways.iter().map(|way| &way.tags)).chain(dataset.relations.iter().map(|relation| &relation.tags));
        TagVocabulary::count(all_tags.flat_map(|tags| &tags.0).map(|&(key, value)| (dataset.strings.str(key), Some(dataset.strings.str(value)))))
    }

    fn of_presets(items: &[presets::Item]) -> TagVocabulary {
        TagVocabulary::count(items.iter().flat_map(|item| &item.fields).flat_map(Field::known_tags))
    }

    /// From every use of a key, with its value when it is known.
    fn count<'a>(uses: impl Iterator<Item = (&'a str, Option<&'a str>)>) -> TagVocabulary {
        let mut usage: BTreeMap<&str, (usize, BTreeMap<&str, usize>)> = BTreeMap::new();
        for (key, value) in uses {
            let key_usage = usage.entry(key).or_default();
            key_usage.0 += 1;
            if let Some(value) = value {
                *key_usage.1.entry(value).or_default() += 1;
            }
        }
        let mut keys: Vec<(&str, usize)> = usage.iter().map(|(key, key_usage)| (*key, key_usage.0)).collect();
        keys.sort_by(|a, b| b.1.cmp(&a.1));
        let keys = keys.into_iter().map(|key| key.0.to_string()).collect();
        let values_by_key = usage
            .into_iter()
            .map(|(key, (_, value_counts))| {
                let mut values: Vec<(&str, usize)> = value_counts.into_iter().collect();
                values.sort_by(|a, b| b.1.cmp(&a.1));
                (key.to_string(), values.into_iter().take(200).map(|value| value.0.to_string()).collect())
            })
            .collect();
        TagVocabulary { keys, values_by_key }
    }

    fn values(&self, key: &str) -> &[String] {
        self.values_by_key.get(key).map_or(&[], |values| &values[..])
    }
}

/// "Man Made/Man Made" → "Man Made".
pub fn group_path(group: &str) -> String {
    let mut parts: Vec<&str> = group.split('/').collect();
    parts.dedup();
    parts.join("/")
}

/// One text cell: a frameless field while edited or empty, otherwise a label cut with "…"
/// (full text in the tooltip); a click on the label starts editing.
fn tag_cell(ui: &mut Ui, id: egui::Id, text: &mut String, width: f32, hint: &str, color: egui::Color32, focus_request: &mut Option<egui::Id>) -> egui::Response {
    let editing = ui.memory(|memory| memory.has_focus(id)) || *focus_request == Some(id) || text.is_empty();
    if editing {
        let response = ui.add_sized([width, 20.0], egui::TextEdit::singleline(text).id(id).frame(egui::Frame::NONE).margin(Vec2::ZERO).hint_text(egui::RichText::new(hint).color(theme::WEAK)));
        if *focus_request == Some(id) {
            response.request_focus();
            *focus_request = None;
        }
        response
    } else {
        let may_be_truncated = text.chars().count() > 30;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click());
        paint_text_fit(ui, egui::pos2(rect.left(), rect.center().y), text, body_font(), color, width);
        if response.double_clicked() {
            *focus_request = Some(id);
            ui.ctx().request_repaint();
        }
        if may_be_truncated { response.on_hover_text(text.as_str()) } else { response }
    }
}

/// key | value, 22 px, hairline under it and between the two columns. Returns the key and value cells.
fn tag_row(ui: &mut Ui, row: Option<usize>, key: &mut String, value: &mut String, hints: (&str, &str), selected: bool, focus_request: &mut Option<egui::Id>) -> (egui::Response, egui::Response) {
    let row_width = ui.available_width();
    let key_column_width = (row_width * 0.42).floor();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(row_width, 22.0), Sense::hover());
    let hovered = ui.rect_contains_pointer(rect);
    let background = if selected { theme::SEL_BG } else if hovered { theme::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, background);
    let text_color = if selected { theme::SEL_TEXT } else { theme::TEXT };
    let key_rect = Rect::from_x_y_ranges(rect.left() + 6.0..=rect.left() + key_column_width - 6.0, rect.y_range());
    let value_rect = Rect::from_x_y_ranges(rect.left() + key_column_width + 6.0..=rect.right() - 6.0, rect.y_range());
    let mut key_ui = ui.new_child(UiBuilder::new().max_rect(key_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let key_cell = tag_cell(&mut key_ui, cell_id(row, "k"), key, key_rect.width(), hints.0, text_color, focus_request);
    let mut value_ui = ui.new_child(UiBuilder::new().max_rect(value_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let value_cell = tag_cell(&mut value_ui, cell_id(row, "v"), value, value_rect.width(), hints.1, text_color, focus_request);
    let hairline = Stroke::new(1.0_f32, theme::BORDER);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, hairline);
    ui.painter().vline(rect.left() + key_column_width + 0.5, rect.y_range(), hairline);
    (key_cell, value_cell)
}

/// Completion keys of this frame, read before the cells so that up and down do not move their cursor.
#[derive(Clone, Copy)]
struct CompletionKeys {
    down: bool,
    up: bool,
    /// Right arrow with the cursor already at the end of the text (before this frame moved it).
    accept: bool,
}

impl CompletionKeys {
    fn read(ui: &Ui, row_count: usize) -> CompletionKeys {
        let Some(focused) = ui.memory(|memory| memory.focused()) else { return CompletionKeys { down: false, up: false, accept: false } };
        let rows = (0..row_count).map(Some).chain([None]);
        let is_tag_cell = rows.clone().any(|row| focused == cell_id(row, "k") || focused == cell_id(row, "v"));
        if !is_tag_cell {
            return CompletionKeys { down: false, up: false, accept: false };
        }
        let cursor_at_end = egui::TextEdit::load_state(ui.ctx(), focused).and_then(|state| state.cursor.char_range()).is_none_or(|range| range.is_empty() && range.primary.index >= ui.ctx().data(|data| data.get_temp::<usize>(focused.with("len"))).unwrap_or(0));
        ui.ctx().input_mut(|input| CompletionKeys {
            down: input.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
            up: input.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
            accept: cursor_at_end && input.key_pressed(Key::ArrowRight),
        })
    }

    /// Moves the highlighted suggestion with up and down, writes it into the field on accept; returns the
    /// highlighted one.
    fn apply(self, ctx: &egui::Context, completion: &mut Option<(egui::Id, String, usize)>, field: egui::Id, text: &mut String, suggestions: &[String]) -> usize {
        // remembered for the next frame's "cursor at the end" test
        ctx.data_mut(|data| data.insert_temp(field.with("len"), text.chars().count()));
        if suggestions.is_empty() {
            *completion = None;
            return 0;
        }
        let count = suggestions.len();
        let mut index = match completion {
            Some((id, offered_for, index)) if *id == field && offered_for == text => (*index).min(count - 1),
            _ => 0,
        };
        if self.down {
            index = (index + 1) % count;
        }
        if self.up {
            index = (index + count - 1) % count;
        }
        if self.accept {
            complete(ctx, field, text, &suggestions[index]);
            ctx.data_mut(|data| data.insert_temp(field.with("len"), text.chars().count()));
            *completion = None;
            return 0;
        }
        *completion = Some((field, text.clone(), index));
        index
    }
}

/// The suggestions under the table, the highlighted one in full colour. When they do not all fit, the first
/// ones give way ("…") so that the highlighted one stays in view.
fn suggestion_line(ui: &mut Ui, suggestions: &[String], highlighted: usize) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let width = rect.width() - 16.0;
    let job_from = |first: usize, last: usize| {
        let mut job = egui::text::LayoutJob::default();
        let format = |color| egui::TextFormat { font_id: body_font(), color, ..Default::default() };
        job.append(tr!("Up/Down: choose, Right: accept"), 0.0, format(theme::WEAK));
        job.append(if first > 0 { " · …" } else { " · " }, 0.0, format(theme::WEAK));
        for (index, suggestion) in suggestions.iter().enumerate().take(last + 1).skip(first) {
            if index > first {
                job.append(", ", 0.0, format(theme::WEAK));
            }
            job.append(suggestion, 0.0, if index == highlighted { egui::TextFormat { background: theme::SEL_BG, ..format(theme::SEL_TEXT) } } else { format(theme::TEXT) });
        }
        job
    };
    let fits = |first: usize| ui.painter().layout_job(job_from(first, highlighted)).size().x <= width;
    let first = (0..highlighted).find(|&first| fits(first)).unwrap_or(highlighted);
    let mut job = job_from(first, suggestions.len() - 1);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, theme::TEXT);
}

/// Replaces the text of a focused field by `completion`, with the cursor at its end.
fn complete(ctx: &egui::Context, field: egui::Id, text: &mut String, completion: &str) {
    *text = completion.to_string();
    let mut state = egui::TextEdit::load_state(ctx, field).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(text.chars().count()))));
    state.store(ctx, field);
}

/// Up to 10 candidates that extend what was typed, in the order of the lists, each once.
fn completions(candidate_lists: [&[String]; 3], typed: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    if typed.is_empty() {
        return found;
    }
    for candidate in candidate_lists.into_iter().flatten() {
        if found.len() == 10 {
            break;
        }
        if candidate.starts_with(typed) && candidate != typed && !found.contains(candidate) {
            found.push(candidate.clone());
        }
    }
    found
}

enum TagChange {
    Set(String, String),
    Remove(String),
    /// (old key, new key)
    Rename(String, String),
}

/// Rebuilds the rows when the selection or the data changed. Returns the active layer and selection.
fn sync_tags(app: &mut App) -> Option<(usize, Vec<Primitive>)> {
    let layer_index = app.active?;
    let selection = app.layers[layer_index].selection.clone();
    let dataset = &app.layers[layer_index].dataset;
    let tags_state = &mut app.tags;
    if selection.is_empty() {
        tags_state.forced_preset = None;
        tags_state.built_for = None;
        return Some((layer_index, selection));
    }
    let build_key = (layer_index, selection.clone(), dataset.version);
    if tags_state.built_for.as_ref() != Some(&build_key) {
        if tags_state.built_for.as_ref().is_none_or(|built| built.1 != selection) {
            tags_state.forced_preset = None;
            tags_state.selected_rows.clear();
            tags_state.adding_tag = false;
        }
        let mut keys: Vec<String> = selection.iter().flat_map(|&prim| dataset.tag_pairs(prim).into_iter().map(|pair| pair.0)).collect();
        keys.sort();
        keys.dedup();
        tags_state.rows = keys
            .into_iter()
            .map(|key| {
                let (value, mixed) = common_tag_value(dataset, &selection, &key);
                TagRow { original_key: key.clone(), key, value: if mixed { String::new() } else { value.unwrap_or_default() }, mixed }
            })
            .collect();
        let row_count = tags_state.rows.len();
        tags_state.selected_rows.retain(|&row| row < row_count);
        tags_state.form_buffers.clear();
        tags_state.built_for = Some(build_key);
    }
    Some((layer_index, selection))
}

fn apply_changes(app: &mut App, changes: Vec<TagChange>) {
    if changes.is_empty() {
        return;
    }
    app.op(tr!("Change tags"), |edit, selection| {
        for &prim in selection {
            for change in &changes {
                match change {
                    TagChange::Set(key, value) => edit.set_tag(prim, key, Some(value)),
                    TagChange::Remove(key) => edit.set_tag(prim, key, None),
                    TagChange::Rename(old_key, new_key) => {
                        if let Some(value) = edit.dataset().tag(prim, old_key).map(str::to_string) {
                            edit.set_tag(prim, old_key, None);
                            edit.set_tag(prim, new_key, Some(&value));
                        }
                    }
                }
            }
        }
        Ok(())
    });
}

pub fn tags_panel(app: &mut App, ui: &mut Ui) {
    let Some((layer_index, selection)) = sync_tags(app) else { return weak_message(ui, tr!("No layer")) };
    if selection.is_empty() {
        return weak_message(ui, tr!("Nothing selected"));
    }
    let dataset = &app.layers[layer_index].dataset;
    let tags_state = &mut app.tags;
    // rebuilt only while a text field has focus: it scans the whole layer
    if ui.ctx().egui_wants_keyboard_input() {
        // every layer counts its versions from 0: the version alone does not tell two layers apart
        let read_from = (app.layers[layer_index].uid.clone(), dataset.version);
        if tags_state.layer_vocabulary.as_ref().is_none_or(|(built_from, _)| *built_from != read_from) {
            tags_state.layer_vocabulary = Some((read_from, TagVocabulary::of_layer(dataset)));
        }
        tags_state.preset_vocabularies.get_or_insert_with(|| {
            let (own_items, server_items) = app.presets.own_and_server_items();
            [server_items, own_items].map(TagVocabulary::of_presets)
        });
    }
    let mut changes: Vec<TagChange> = Vec::new();

    // column titles
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let key_column_width = (rect.width() * 0.42).floor();
    ui.painter().rect_filled(rect, 0.0, theme::TABLE_HEAD);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0_f32, theme::TABLE_HEAD_LINE));
    ui.painter().vline(rect.left() + key_column_width + 0.5, rect.y_range(), Stroke::new(1.0_f32, theme::BORDER));
    ui.painter().text(egui::pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, tr!("Key"), body_font(), theme::WEAK);
    ui.painter().text(egui::pos2(rect.left() + key_column_width + 6.0, rect.center().y), Align2::LEFT_CENTER, tr!("Value"), body_font(), theme::WEAK);

    let no_vocabulary = TagVocabulary::default();
    let layer_vocabulary = tags_state.layer_vocabulary.as_ref().map_or(&no_vocabulary, |(_, vocabulary)| vocabulary);
    let [server_vocabulary, own_vocabulary] = tags_state.preset_vocabularies.as_ref().map_or([&no_vocabulary; 2], |vocabularies| vocabularies.each_ref());
    let vocabularies = [layer_vocabulary, server_vocabulary, own_vocabulary];
    let complete_key = |typed: &str| completions(vocabularies.map(|vocabulary| &vocabulary.keys[..]), typed);
    let complete_value = |key: &str, typed: &str| completions(vocabularies.map(|vocabulary| vocabulary.values(key)), typed);
    let keys = CompletionKeys::read(ui, tags_state.rows.len());
    let mut suggestions: Vec<String> = Vec::new();
    let mut highlighted_suggestion = 0;
    let focus_request = &mut tags_state.focus_request;
    let mut row_clicked = None;
    for (row_index, row) in tags_state.rows.iter_mut().enumerate() {
        let value_hint = if row.mixed { tr!("<different>") } else { "" };
        let (key_cell, value_cell) = tag_row(ui, Some(row_index), &mut row.key, &mut row.value, ("", value_hint), tags_state.selected_rows.contains(&row_index), focus_request);
        // like JOSM: a click selects the row (Ctrl+C then copies its tag), a double click edits the cell
        if key_cell.clicked() || value_cell.clicked() {
            row_clicked = Some(row_index);
        } else if key_cell.has_focus() || value_cell.has_focus() {
            tags_state.selected_rows = vec![row_index];
        }
        if key_cell.has_focus() {
            suggestions = complete_key(&row.key);
            highlighted_suggestion = keys.apply(ui.ctx(), &mut tags_state.completion, key_cell.id, &mut row.key, &suggestions);
        }
        if value_cell.has_focus() {
            suggestions = complete_value(&row.key, &row.value);
            highlighted_suggestion = keys.apply(ui.ctx(), &mut tags_state.completion, value_cell.id, &mut row.value, &suggestions);
        }
        if key_cell.lost_focus() && row.key != row.original_key && !row.key.trim().is_empty() {
            changes.push(TagChange::Rename(row.original_key.clone(), row.key.trim().to_string()));
        }
        if value_cell.lost_focus() && !(row.mixed && row.value.is_empty()) {
            if row.value.trim().is_empty() {
                changes.push(TagChange::Remove(row.original_key.clone()));
            } else {
                changes.push(TagChange::Set(row.key.trim().to_string(), row.value.trim().to_string()));
            }
        }
    }
    if tags_state.adding_tag || tags_state.rows.is_empty() {
        let (key_cell, value_cell) = tag_row(ui, None, &mut tags_state.new_key, &mut tags_state.new_value, (tr!("key"), tr!("value")), false, &mut tags_state.focus_request);
        if key_cell.has_focus() {
            let last_tag = tags_state.last_entered_tag.as_ref().map(|(key, value)| format!("{key}={value}"));
            suggestions = match (&last_tag, tags_state.new_key.is_empty()) {
                (Some(last_tag), true) => vec![last_tag.clone()],
                _ => complete_key(&tags_state.new_key),
            };
            highlighted_suggestion = keys.apply(ui.ctx(), &mut tags_state.completion, key_cell.id, &mut tags_state.new_key, &suggestions);
            // the last tag accepted: added at once, key and value
            if let (Some(last_tag), Some((key, value))) = (&last_tag, &tags_state.last_entered_tag)
                && tags_state.new_key == *last_tag
            {
                changes.push(TagChange::Set(key.clone(), value.clone()));
                tags_state.new_key.clear();
                tags_state.new_value.clear();
                tags_state.adding_tag = false;
                suggestions.clear();
            }
        }
        if value_cell.has_focus() {
            suggestions = complete_value(tags_state.new_key.trim(), &tags_state.new_value);
            highlighted_suggestion = keys.apply(ui.ctx(), &mut tags_state.completion, value_cell.id, &mut tags_state.new_value, &suggestions);
        }
        if value_cell.lost_focus() && !tags_state.new_key.trim().is_empty() && !tags_state.new_value.trim().is_empty() {
            changes.push(TagChange::Set(tags_state.new_key.trim().to_string(), tags_state.new_value.trim().to_string()));
            tags_state.new_key.clear();
            tags_state.new_value.clear();
            tags_state.adding_tag = false;
        } else if (key_cell.lost_focus() || value_cell.lost_focus()) && tags_state.new_key.is_empty() && tags_state.new_value.is_empty() && tags_state.focus_request.is_none() {
            tags_state.adding_tag = false;
        }
    }
    if let Some(row) = row_clicked {
        tags_state.click_row(row, ui.input(|input| input.modifiers));
    }
    // leaving a value field unchanged also sends a Set: only a change counts as entered
    let entered = |key: &str, value: &str| selection.iter().any(|&prim| dataset.tag(prim, key) != Some(value));
    if let Some(TagChange::Set(key, value)) = changes.iter().rev().find(|change| matches!(change, TagChange::Set(key, value) if entered(key, value))) {
        tags_state.last_entered_tag = Some((key.clone(), value.clone()));
    }
    if !suggestions.is_empty() {
        suggestion_line(ui, &suggestions, highlighted_suggestion);
    }

    // memberships
    let membership_line = |ui: &mut Ui, text: &str| {
        let (line_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
        paint_text_fit(ui, egui::pos2(line_rect.left() + 8.0, line_rect.center().y), text, body_font(), theme::WEAK, line_rect.width() - 16.0);
    };
    let parent_relations = if let [prim] = selection[..] { dataset.parent_relations(prim) } else { Vec::new() };
    if parent_relations.is_empty() {
        membership_line(ui, if selection.len() == 1 { tr!("Not a member of any relation") } else { tr!("Memberships: select a single object") });
    } else {
        let member = selection[0];
        let (member_kind, member_id) = (member.kind(), dataset.meta(member).id);
        for relation in parent_relations {
            let role = dataset.relations[relation as usize].members.iter().find(|m| m.kind == member_kind && m.id == member_id).map(|m| dataset.strings.str(m.role)).unwrap_or("");
            let relation_label = prim_row_label(dataset, &app.presets, Primitive::Relation(relation));
            let text = if role.is_empty() { tr!("Member of {relation}", relation = relation_label) } else { tr!("Member of {relation}, role \"{role}\"", relation = relation_label, role = role) };
            membership_line(ui, &text);
        }
    }
    apply_changes(app, changes);
}

fn tags_bar(app: &mut App, ui: &mut Ui) {
    let has_selection = app.layer().is_some_and(|layer| !layer.selection.is_empty());
    let selected_row = app.tags.last_selected_row().filter(|&row| has_selection && row < app.tags.rows.len());
    let mut remove_rows = false;
    button_bar(ui, |ui| {
        if icons::button(ui, 24.0, icon!("add"), tr!("Add tag"), has_selection, false).clicked() {
            app.tags.adding_tag = true;
            app.tags.focus_request = Some(cell_id(None, "k"));
        }
        if icons::button(ui, 24.0, icon!("edit"), tr!("Edit tag"), selected_row.is_some(), false).clicked() {
            app.tags.focus_request = selected_row.map(|row| cell_id(Some(row), "v"));
        }
        if icons::button(ui, 24.0, icon!("delete"), tr!("Delete tag"), selected_row.is_some(), false).clicked() {
            remove_rows = true;
        }
    });
    if remove_rows {
        let rows = std::mem::take(&mut app.tags.selected_rows);
        let removals = rows.iter().filter_map(|&row| app.tags.rows.get(row)).map(|row| TagChange::Remove(row.original_key.clone())).collect();
        apply_changes(app, removals);
    }
}

// ---------------- preset form ----------------

/// The preset the user forced with "Change…", if it still applies, else the best match for the first selected object.
fn current_preset(app: &App) -> Option<usize> {
    let layer = app.layer()?;
    let &first = layer.selection.first()?;
    let preset_target = target(&layer.dataset, first);
    app.tags
        .forced_preset
        .filter(|&i| app.presets.items[i].applies_to(preset_target))
        .or_else(|| app.presets.best(preset_target, &|key| layer.dataset.tag(first, key).map(str::to_string)))
}

fn preset_panel(app: &mut App, ui: &mut Ui) {
    let Some((layer_index, selection)) = sync_tags(app) else { return weak_message(ui, tr!("No layer")) };
    if selection.is_empty() {
        return weak_message(ui, tr!("Nothing selected"));
    }
    let preset = current_preset(app);
    let mut change_requested = false;
    // group, documentation link, "Change…" and its shortcut
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let mut bar = ui.new_child(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(8.0, 2.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    bar.spacing_mut().item_spacing.x = 6.0;
    match preset {
        Some(i) => {
            let preset_item = &app.presets.items[i];
            let (preview_rect, _) = bar.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            crate::preview::paint(bar.painter(), preview_rect, preset_item);
            bar.add(egui::Label::new(egui::RichText::new(group_path(&preset_item.group)).color(theme::WEAK)).truncate());
        }
        None => {
            bar.add(egui::Label::new(egui::RichText::new(tr!("No preset for this object")).color(theme::WEAK)).truncate());
        }
    }
    let preset_search_keys = app.keymap.text(ui.ctx(), crate::keymap::Action::PresetSearch);
    bar.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let button_text = {
            let mut job = egui::text::LayoutJob::default();
            job.append(tr!("Change…"), 0.0, egui::TextFormat::simple(body_font(), theme::MENU_TEXT));
            job.append(&format!("  {preset_search_keys}"), 0.0, egui::TextFormat::simple(body_font(), theme::WEAK));
            job
        };
        if ui.add(egui::Button::new(button_text).frame_when_inactive(false)).on_hover_text(tr!("Search for another preset")).clicked() {
            change_requested = true;
        }
        let documentation_url = preset.and_then(|i| app.presets.items[i].fields.iter().find_map(|field| if let Field::Link(url) = field { Some(url.clone()) } else { None }));
        if let Some(url) = documentation_url {
            if icons::button(ui, 22.0, icon!("help"), &tr!("Documentation: {url}", url = url), true, false).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    });
    if change_requested {
        app.pending.push(crate::keymap::Action::PresetSearch);
    }
    let Some(preset_index) = preset else { return };
    let mut changes = Vec::new();
    let mut linked_preset = None;
    let dataset = &app.layers[layer_index].dataset;
    egui::Frame::NONE.inner_margin(egui::Margin { left: 8, right: 8, top: 2, bottom: 6 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        let field_width = (ui.available_width() - 120.0 - 8.0).max(100.0);
        preset_form(ui, &app.presets.items[preset_index].fields, dataset, &selection, &mut app.tags.form_buffers, &mut changes, &mut linked_preset, &app.presets, field_width);
    });
    if let Some(linked_index) = linked_preset {
        app.apply_preset(linked_index);
    }
    apply_changes(app, changes);
}

/// Form label cut to its column (full text and the key in the tooltip).
fn form_label(ui: &mut Ui, text: &str, key: &str) {
    ui.allocate_ui_with_layout(Vec2::new(120.0, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_max_width(120.0);
        ui.add(egui::Label::new(text).truncate()).on_hover_text(format!("{text}\n{key}"));
    });
}

/// The fields of a preset as a two-column grid. Edits go to `changes`; a clicked "See also" link to `linked_preset`.
#[allow(clippy::too_many_arguments)]
fn preset_form(
    ui: &mut Ui,
    fields: &[Field],
    dataset: &DataSet,
    selection: &[Primitive],
    form_buffers: &mut BTreeMap<String, String>,
    changes: &mut Vec<TagChange>,
    linked_preset: &mut Option<usize>,
    presets: &presets::Presets,
    field_width: f32,
) {
    let set_tag = |changes: &mut Vec<TagChange>, key: &str, value: Option<String>| match value {
        Some(value) if !value.is_empty() => changes.push(TagChange::Set(key.to_string(), value)),
        _ => changes.push(TagChange::Remove(key.to_string())),
    };
    egui::Grid::new("preset_form").num_columns(2).spacing([8.0, 4.0]).max_col_width(field_width.max(120.0)).show(ui, |ui| {
        for field in fields {
            match field {
                Field::Key { key, value } => {
                    ui.weak(key);
                    ui.weak(value);
                }
                Field::Text { key, label, .. } => {
                    let (value, mixed) = common_tag_value(dataset, selection, key);
                    form_label(ui, label, key);
                    let buffer = form_buffers.entry(key.clone()).or_insert_with(|| if mixed { String::new() } else { value.clone().unwrap_or_default() });
                    let mut text_edit = egui::TextEdit::singleline(buffer).desired_width(field_width).clip_text(true);
                    if mixed {
                        text_edit = text_edit.hint_text(tr!("<different>"));
                    }
                    let response = ui.add(text_edit);
                    if response.lost_focus() && Some(buffer.as_str()) != value.as_deref() && !(mixed && buffer.is_empty()) {
                        set_tag(changes, key, Some(buffer.trim().to_string()));
                    }
                }
                Field::Combo { key, label, choices, .. } => {
                    let (value, mixed) = common_tag_value(dataset, selection, key);
                    form_label(ui, label, key);
                    let shown = if mixed {
                        tr!("<different>").to_string()
                    } else {
                        value.clone().map(|value| choices.iter().find(|choice| choice.value == value).map_or(value.clone(), |choice| choice.label.clone())).unwrap_or_default()
                    };
                    egui::ComboBox::from_id_salt(("combo", key)).selected_text(shown).width(field_width).height(320.0).show_ui(ui, |ui| {
                        if ui.selectable_label(value.is_none(), "—").clicked() {
                            set_tag(changes, key, None);
                        }
                        for choice in choices {
                            if ui.selectable_label(value.as_deref() == Some(choice.value.as_str()), &choice.label).clicked() {
                                set_tag(changes, key, Some(choice.value.clone()));
                            }
                        }
                    });
                }
                Field::Multi { key, label, choices, delimiter } => {
                    let (value, _) = common_tag_value(dataset, selection, key);
                    let current_values: Vec<String> = value.map(|value| value.split(*delimiter).map(str::to_string).collect()).unwrap_or_default();
                    form_label(ui, label, key);
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width(field_width);
                        for choice in choices {
                            let mut checked = current_values.contains(&choice.value);
                            if ui.checkbox(&mut checked, &choice.label).changed() {
                                let mut next_values: Vec<String> = current_values.iter().filter(|existing| **existing != choice.value).cloned().collect();
                                if checked {
                                    next_values.push(choice.value.clone());
                                }
                                set_tag(changes, key, Some(next_values.join(&delimiter.to_string())));
                            }
                        }
                    });
                }
                Field::Check { key, label, on, .. } => {
                    let (value, mixed) = common_tag_value(dataset, selection, key);
                    let mut checked = value.as_deref() == Some(on.as_str());
                    ui.label("");
                    let text = if mixed { tr!("{label} (different)", label = label) } else { label.clone() };
                    if ui.checkbox(&mut checked, text).on_hover_text(key).changed() {
                        set_tag(changes, key, checked.then(|| on.clone()));
                    }
                }
                Field::Label(text) => {
                    ui.add(egui::Label::new(egui::RichText::new(text).color(theme::WEAK)).truncate()).on_hover_text(text);
                    ui.label("");
                }
                Field::Link(_) | Field::Space => continue,
                Field::PresetLink(name) => {
                    ui.weak(tr!("See also"));
                    if ui.link(name).clicked() {
                        *linked_preset = presets.by_name(name);
                    }
                }
                Field::Optional(text) => {
                    ui.label(egui::RichText::new(text).small().color(theme::WEAK));
                    ui.label("");
                }
            }
            ui.end_row();
        }
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{CompletionKeys, TagsState, cell_id};
    use crate::app::test_app::{Settings, TestApp};
    use egui::Modifiers;
    use osm::Primitive;

    /// Texts on screen once `typed` is in a cell of the "new tag" row.
    fn type_new_tag(test: &mut TestApp, column: &str, typed: &str) -> String {
        // a new selection closes the row: it is seen first
        test.screen();
        test.app.tags.adding_tag = true;
        test.app.tags.focus_request = Some(cell_id(None, column));
        test.screen();
        test.frame(vec![egui::Event::Text(typed.to_string())]);
        test.screen()
    }

    /// Texts on screen once `typed` is the value of a new tag `key`.
    pub fn type_new_value(test: &mut TestApp, key: &str, typed: &str) -> String {
        test.app.tags.new_key = key.to_string();
        test.app.tags.new_value.clear();
        type_new_tag(test, "v", typed)
    }

    #[test]
    fn presets_complete_tags_the_layer_does_not_have() {
        let mut test = TestApp::start(&Settings::default());
        test.draw_node();
        test.app.layer_mut().unwrap().selection = vec![Primitive::Node(0)];
        assert!(type_new_tag(&mut test, "k", "highw").contains("highway"));
        assert!(type_new_value(&mut test, "highway", "residen").contains("residential"));
    }

    #[test]
    fn the_layer_completes_before_the_presets() {
        let list = |texts: &[&str]| texts.iter().map(|text| text.to_string()).collect::<Vec<_>>();
        let (layer, server, presets) = (list(&["cycleway"]), list(&["canal_street"]), list(&["corridor", "cycleway", "crossing"]));
        assert_eq!(super::completions([&layer, &server, &presets], "c"), ["cycleway", "canal_street", "corridor", "crossing"]);
    }

    #[test]
    fn each_layer_completes_with_its_own_tags() {
        let mut test = TestApp::start(&Settings::default());
        for key in ["fiction_one", "fiction_two"] {
            let mut dataset = osm::DataSet::default();
            let mut edit = dataset.edit();
            let tags = edit.intern_tags(&[(key.to_string(), "yes".to_string())]);
            edit.add_node([1000.0, 1000.0], tags);
            let bare = edit.intern_tags(&[]);
            edit.add_node([1010.0, 1000.0], bare);
            edit.commit("test");
            test.app.add_layer("layer".to_string(), dataset, None, None);
            test.app.layer_mut().unwrap().selection = vec![Primitive::Node(1)];
            test.app.tags.new_key.clear();
            assert!(type_new_tag(&mut test, "k", "fiction_").contains(key), "{key}");
        }
    }

    #[test]
    fn down_picks_and_right_accepts_a_suggestion() {
        let ctx = egui::Context::default();
        let field = egui::Id::new("cell");
        let suggestions = ["building".to_string(), "building:part".to_string(), "building:levels".to_string()];
        let (mut completion, mut text) = (None, "bui".to_string());
        let press = |down, up, accept| CompletionKeys { down, up, accept };
        assert_eq!(press(false, false, false).apply(&ctx, &mut completion, field, &mut text, &suggestions), 0);
        assert_eq!(press(true, false, false).apply(&ctx, &mut completion, field, &mut text, &suggestions), 1);
        // choosing leaves the text alone, so every suggestion stays offered
        assert_eq!(text, "bui");
        assert_eq!(press(false, true, false).apply(&ctx, &mut completion, field, &mut text, &suggestions), 0);
        assert_eq!(press(false, true, false).apply(&ctx, &mut completion, field, &mut text, &suggestions), 2);
        press(false, false, true).apply(&ctx, &mut completion, field, &mut text, &suggestions);
        assert_eq!(text, "building:levels");
    }

    #[test]
    fn row_clicks_select_like_a_list() {
        let mut tags_state = TagsState::default();
        tags_state.click_row(1, Modifiers::NONE);
        tags_state.click_row(3, Modifiers::COMMAND);
        assert_eq!(tags_state.selected_rows, [1, 3]);
        tags_state.click_row(1, Modifiers::COMMAND);
        assert_eq!(tags_state.selected_rows, [3]);
        // a range from the row clicked last; the row just clicked comes last
        tags_state.click_row(0, Modifiers::SHIFT);
        assert_eq!(tags_state.selected_rows, [3, 2, 1, 0]);
        tags_state.click_row(2, Modifiers::NONE);
        assert_eq!(tags_state.selected_rows, [2]);
    }
}
