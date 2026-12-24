//! Filters (JOSM's Filter panel, Ctrl+Shift+F) and the level filter: objects matching a search are hidden or
//! greyed out. Greyed and hidden objects cannot be selected. Kept in a global, like the wireframe switch, so the
//! tile builder and the picking code read it without a reference to the app; changing it rebuilds the tiles.

use crate::app::App;
use crate::icons::{self, icon};
use egui::Ui;
use i18n::tr;
use osm::search::Query;
use osm::{DataSet, Primitive};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::RwLock;

/// One line of the Filters panel.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub text: String,
    pub enabled: bool,
    /// Hide the matching objects; otherwise grey them out.
    pub hide: bool,
    /// Applies to the objects that do not match.
    pub inverted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Visibility {
    Shown,
    Greyed,
    Hidden,
}

struct Active {
    filters: Vec<(Query, bool, bool)>,
    /// Shown level ("0", "-1"): objects on other levels are hidden.
    level: Option<String>,
}

static ACTIVE: RwLock<Active> = RwLock::new(Active { filters: Vec::new(), level: None });
static ANY_ACTIVE: AtomicBool = AtomicBool::new(false);
static VERSION: AtomicU64 = AtomicU64::new(0);

/// Changes each time the filters do: part of the tile cache key.
pub fn version() -> u64 {
    VERSION.load(Ordering::Relaxed)
}

/// Applies the panel's filters and the level; returns the filters that do not parse, with their error.
pub fn set(filters: &[Filter], level: Option<String>) -> Vec<(usize, String)> {
    let mut errors = Vec::new();
    let mut compiled = Vec::new();
    for (i, filter) in filters.iter().enumerate().filter(|(_, filter)| filter.enabled && !filter.text.trim().is_empty()) {
        match Query::parse(&filter.text) {
            Ok(query) => compiled.push((query, filter.hide, filter.inverted)),
            Err(error) => errors.push((i, error)),
        }
    }
    let mut active = ACTIVE.write().unwrap();
    ANY_ACTIVE.store(!compiled.is_empty() || level.is_some(), Ordering::Relaxed);
    *active = Active { filters: compiled, level };
    VERSION.fetch_add(1, Ordering::Relaxed);
    errors
}

/// `level` ("0;1", "-1", "0-2") includes `wanted`.
fn level_includes(level: &str, wanted: &str) -> bool {
    let Ok(wanted_number) = wanted.parse::<f64>() else { return level.split(';').any(|part| part.trim() == wanted) };
    level.split(';').map(str::trim).any(|part| {
        // a range "0-2", the minus of "-1" being a sign
        match part.char_indices().skip(1).find(|&(_, c)| c == '-') {
            Some((dash, _)) => match (part[..dash].trim().parse::<f64>(), part[dash + 1..].trim().parse::<f64>()) {
                (Ok(low), Ok(high)) => (low..=high).contains(&wanted_number),
                _ => false,
            },
            None => part.parse::<f64>() == Ok(wanted_number),
        }
    })
}

fn own_visibility(active: &Active, dataset: &DataSet, prim: Primitive) -> Visibility {
    if let (Some(wanted), Some(level)) = (&active.level, dataset.tag(prim, "level")) {
        if !level_includes(level, wanted) {
            return Visibility::Hidden;
        }
    }
    let mut visibility = Visibility::Shown;
    for (query, hide, inverted) in &active.filters {
        if query.matches(dataset, prim) != *inverted {
            visibility = visibility.max(if *hide { Visibility::Hidden } else { Visibility::Greyed });
        }
    }
    visibility
}

/// How `prim` is drawn. An untagged node of ways follows the most visible of its ways.
pub fn visibility(dataset: &DataSet, prim: Primitive) -> Visibility {
    // the 3D building edit mode: only its building can be picked
    let scope_visibility = match &dataset.edit_scope {
        Some(scope) if !scope.allows(prim) => Visibility::Greyed,
        _ => Visibility::Shown,
    };
    if !ANY_ACTIVE.load(Ordering::Relaxed) {
        return scope_visibility;
    }
    let active = ACTIVE.read().unwrap();
    if let Primitive::Node(node) = prim {
        if dataset.tags(prim).is_empty() && dataset.node_use(node) > 0 {
            let by_ways = dataset.parent_ways(node).into_iter().map(|way| own_visibility(&active, dataset, Primitive::Way(way))).min().unwrap_or(Visibility::Shown);
            return by_ways.max(scope_visibility);
        }
    }
    own_visibility(&active, dataset, prim).max(scope_visibility)
}

/// Rebuilds the tiles after something read by `visibility` outside the filters changed (the edit scope).
pub fn refresh() {
    VERSION.fetch_add(1, Ordering::Relaxed);
}

/// Objects the mouse can pick and the selection tools can take.
pub fn selectable(dataset: &DataSet, prim: Primitive) -> bool {
    visibility(dataset, prim) == Visibility::Shown
}

/// Grey of the same opacity: how greyed-out objects are drawn.
pub fn greyed(color: u32) -> u32 {
    (color & 0xff00_0000) | 0x0080_8080
}

/// Levels found in the layer, sorted, for the level filter.
pub fn levels(dataset: &DataSet) -> Vec<String> {
    let mut levels: Vec<String> = dataset
        .live_prims()
        .filter_map(|prim| dataset.tag(prim, "level"))
        .flat_map(|level| level.split(';').map(|part| part.trim().to_string()).collect::<Vec<_>>())
        .filter(|level| !level.is_empty() && level.parse::<f64>().is_ok())
        .collect();
    levels.sort_by(|a, b| a.parse::<f64>().unwrap_or(0.0).total_cmp(&b.parse::<f64>().unwrap_or(0.0)));
    levels.dedup();
    levels
}

/// The Filters panel: one line per filter (on, hide or grey, inverted, search text), add and remove.
pub fn panel(app: &mut App, ui: &mut Ui) {
    let mut changed = false;
    let mut remove = None;
    for (i, filter) in app.filters.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            changed |= ui.checkbox(&mut filter.enabled, "").on_hover_text(tr!("Enabled")).changed();
            if ui.selectable_label(filter.hide, tr!("Hide")).on_hover_text(tr!("Hide the matching objects; otherwise they are greyed out")).clicked() {
                filter.hide = !filter.hide;
                changed = true;
            }
            if ui.selectable_label(filter.inverted, tr!("Invert")).on_hover_text(tr!("Apply to the objects that do not match")).clicked() {
                filter.inverted = !filter.inverted;
                changed = true;
            }
            let field = ui.add(egui::TextEdit::singleline(&mut filter.text).hint_text(tr!("search, e.g. building=*")).desired_width(ui.available_width() - 30.0));
            if app.filter_errors.iter().any(|(index, _)| *index == i) {
                crate::dialog::mark_invalid(ui, &field);
            }
            changed |= field.lost_focus();
            if icons::button(ui, 22.0, icon!("remove"), tr!("Remove the filter"), true, false).clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        app.filters.remove(i);
        changed = true;
    }
    for (_, error) in &app.filter_errors {
        crate::dialog::error_line(ui, error);
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr!("Add filter")).clicked() {
            app.filters.push(Filter { text: String::new(), enabled: true, hide: true, inverted: false });
        }
        if app.filters.is_empty() {
            crate::dialog::hint(ui, &crate::keymap::with_local_key_names(tr!("Hide or grey out the objects matching a search (same syntax as Ctrl+F).")));
        }
    });
    if changed {
        app.apply_filters();
    }
}

impl App {
    pub fn apply_filters(&mut self) {
        self.filter_errors = set(&self.filters, self.level_filter.clone());
        self.map.reset();
    }

    /// Filters as saved: one per line, "enabled hide inverted text" as 0/1 flags.
    pub fn filters_to_string(&self) -> String {
        self.filters.iter().map(|filter| format!("{} {} {} {}", filter.enabled as u8, filter.hide as u8, filter.inverted as u8, filter.text)).collect::<Vec<_>>().join("\n")
    }

    pub fn filters_from_string(text: &str) -> Vec<Filter> {
        text.lines()
            .filter_map(|line| {
                let mut parts = line.splitn(4, ' ');
                let mut flag = || parts.next().map(|part| part == "1");
                let (enabled, hide, inverted) = (flag()?, flag()?, flag()?);
                Some(Filter { enabled, hide, inverted, text: parts.next().unwrap_or_default().to_string() })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_ranges() {
        assert!(level_includes("0;1", "1") && level_includes("-1", "-1") && level_includes("0-2", "1") && level_includes("-2--1", "-1"));
        assert!(!level_includes("0;1", "2") && !level_includes("-1", "1"));
    }

    #[test]
    fn filters_round_trip() {
        let filters = vec![Filter { text: "building=* type:way".into(), enabled: true, hide: false, inverted: true }];
        let app_text = filters.iter().map(|filter| format!("{} {} {} {}", filter.enabled as u8, filter.hide as u8, filter.inverted as u8, filter.text)).collect::<Vec<_>>().join("\n");
        assert_eq!(App::filters_from_string(&app_text), filters);
    }
}
