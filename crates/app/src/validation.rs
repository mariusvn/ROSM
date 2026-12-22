//! Validation results: the panel (grouped by problem, click to select and zoom, one-click fixes) and the
//! checks run before an upload.

use crate::app::App;
use crate::theme;
use egui::{Sense, Ui, Vec2};
use osm::validate::{self, IssueCode, Fix, Issue, Severity};
use i18n::tr;
use osm::{ops, Primitive};

/// Last validation run, for the active layer it was run on.
pub struct Results {
    pub layer_uid: String,
    /// Data generation and merge count it was run on: older results are flagged as outdated.
    pub generation: (u64, u64),
    /// Whole layer, or only what an upload would send.
    pub changes_only: bool,
    pub issues: Vec<Issue>,
    pub collapsed_codes: Vec<IssueCode>,
    /// Issues left out because they are on the ignore list.
    pub ignored_count: usize,
}

impl App {
    /// Shift+V: checks the whole active layer and shows the results panel.
    pub fn validate_layer(&mut self, changes_only: bool) {
        let Some(layer) = self.layer() else { return self.error(tr!("No layer to validate")) };
        let scope = changes_only.then(|| validate::changed_scope(&layer.dataset));
        let started = std::time::Instant::now();
        let mut issues = validate::validate(&layer.dataset, scope.as_ref());
        let ignored_count = issues.len();
        issues.retain(|issue| !self.ignored_issues.contains(&issue.ignore_key(&layer.dataset)));
        let ignored_count = ignored_count - issues.len();
        let (layer_uid, generation) = (layer.uid.clone(), (layer.dataset.generation, layer.dataset.merges));
        let (errors, warnings) = count(&issues);
        self.info(tr!(
            "Validation: {errors} error(s), {warnings} warning(s) in {milliseconds} ms",
            errors = errors,
            warnings = warnings,
            milliseconds = started.elapsed().as_millis()
        ));
        self.validation = Some(Results { layer_uid, generation, changes_only, issues, collapsed_codes: Vec::new(), ignored_count });
        self.panels.show(crate::panels::PanelId::Validation);
    }

    fn select_issue(&mut self, prims: &[Primitive]) {
        if let Some(layer) = self.layer_mut() {
            layer.selection = prims.iter().copied().filter(|&prim| layer.dataset.is_live(prim)).collect();
        }
        self.zoom_selection();
    }

    /// Puts issues on the ignore list (kept between sessions, as JOSM's) and takes them out of the results.
    fn ignore_issues(&mut self, issues_to_ignore: Vec<Issue>) {
        let Some(layer_index) = self.active else { return };
        let dataset = &self.layers[layer_index].dataset;
        let keys: Vec<String> = issues_to_ignore.iter().map(|issue| issue.ignore_key(dataset)).collect();
        for key in &keys {
            if !self.ignored_issues.contains(key) {
                self.ignored_issues.push(key.clone());
            }
        }
        if let Some(results) = self.validation.as_mut() {
            let before = results.issues.len();
            results.issues.retain(|issue| !keys.contains(&issue.ignore_key(dataset)));
            results.ignored_count += before - results.issues.len();
        }
    }

    fn fix_issues(&mut self, issues_to_fix: Vec<Issue>) {
        let name = if issues_to_fix.len() == 1 { tr!("Validation fix").to_string() } else { tr!("{count} validation fixes", count = issues_to_fix.len()) };
        // one undo step for the whole batch; issues already solved by an earlier fix are skipped
        self.op(&name, |edit, _| {
            for issue in &issues_to_fix {
                let live_prims: Vec<Primitive> = issue.prims.iter().copied().filter(|&prim| edit.dataset().is_live(prim)).collect();
                match issue.fix {
                    Some(Fix::MergeNodes) if live_prims.len() > 1 => ops::merge_nodes(edit, &live_prims)?,
                    Some(Fix::Delete) if !live_prims.is_empty() => ops::delete(edit, &live_prims)?,
                    Some(Fix::TagCheck(rule_index)) if live_prims.len() == 1 => osm::tag_checker::fix(edit, live_prims[0], rule_index),
                    Some(Fix::TrimTags) if live_prims.len() == 1 => {
                        let trimmed: Vec<(String, String)> = edit.dataset().tag_pairs(live_prims[0]).into_iter().map(|(key, value)| (key.trim().to_string(), value.trim().to_string())).collect();
                        let tags = edit.intern_tags(&trimmed);
                        edit.set_tags(live_prims[0], tags);
                    }
                    _ => {}
                }
            }
            Ok(())
        });
        // the list is now out of date: run it again on the same scope
        if let Some(results) = &self.validation {
            let changes_only = results.changes_only;
            self.validate_layer(changes_only);
        }
    }
}

/// (errors, warnings)
pub fn count(issues: &[Issue]) -> (usize, usize) {
    let errors = issues.iter().filter(|issue| issue.severity() == Severity::Error).count();
    (errors, issues.len() - errors)
}

/// Short note after the panel title.
pub fn detail(app: &App) -> String {
    match &app.validation {
        Some(results) => {
            let (errors, warnings) = count(&results.issues);
            tr!("{errors} err. · {warnings} warn.", errors = errors, warnings = warnings)
        }
        None => String::new(),
    }
}

pub fn panel(app: &mut App, ui: &mut Ui) {
    let current_layer = app.layer().map(|layer| (layer.uid.clone(), (layer.dataset.generation, layer.dataset.merges)));
    let mut run_changes_only = None;
    let mut select: Option<Vec<Primitive>> = None;
    let mut fix: Option<Vec<Issue>> = None;
    let mut toggle_group: Option<IssueCode> = None;
    let mut ignore: Option<Vec<Issue>> = None;
    let mut clear_ignored = false;
    match &app.validation {
        None => {
            crate::panels::message(ui, tr!("No validation run yet (Shift+V)"));
        }
        Some(results) if current_layer.as_ref().is_none_or(|(layer_uid, _)| *layer_uid != results.layer_uid) => {
            crate::panels::message(ui, tr!("Results of another layer"));
        }
        Some(results) => {
            if current_layer.is_some_and(|(_, generation)| generation != results.generation) {
                crate::panels::message(ui, tr!("Data changed since: run the validation again"));
            }
            if results.issues.is_empty() {
                crate::panels::message(ui, if results.changes_only { tr!("No problems in the changes") } else { tr!("No problems found") });
            }
            let mut codes: Vec<IssueCode> = results.issues.iter().map(|issue| issue.code).collect();
            codes.dedup();
            for code in codes {
                let group: Vec<&Issue> = results.issues.iter().filter(|issue| issue.code == code).collect();
                let expanded = !results.collapsed_codes.contains(&code);
                let fixable: Vec<Issue> = group.iter().filter(|issue| issue.fix.is_some()).map(|&issue| issue.clone()).collect();
                let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 0.0, theme::HOVER);
                }
                let severity_color = if code.severity() == Severity::Error { theme::ERROR } else { theme::WARN };
                let arrow_center = rect.left_center() + Vec2::new(11.0, 0.0);
                let arrow = if expanded {
                    vec![arrow_center + Vec2::new(-4.0, -2.0), arrow_center + Vec2::new(4.0, -2.0), arrow_center + Vec2::new(0.0, 3.0)]
                } else {
                    vec![arrow_center + Vec2::new(-2.0, -4.0), arrow_center + Vec2::new(3.0, 0.0), arrow_center + Vec2::new(-2.0, 4.0)]
                };
                ui.painter().add(egui::Shape::convex_polygon(arrow, theme::WEAK, egui::Stroke::NONE));
                ui.painter().circle_filled(rect.left_center() + Vec2::new(24.0, 0.0), 4.0, severity_color);
                ui.painter().text(rect.left_center() + Vec2::new(34.0, 0.0), egui::Align2::LEFT_CENTER, format!("{}  ({})", code.title(), group.len()), theme::semibold(12.0), theme::TEXT);
                if response.clicked() {
                    toggle_group = Some(code);
                }
                response.context_menu(|ui| {
                    if ui.button(tr!("Ignore this group")).clicked() {
                        ignore = Some(group.iter().map(|&issue| issue.clone()).collect());
                        ui.close();
                    }
                });
                if !fixable.is_empty() {
                    let button_rect = egui::Rect::from_min_size(egui::pos2(rect.right() - 92.0, rect.top() + 2.0), Vec2::new(86.0, 20.0));
                    if ui.put(button_rect, egui::Button::new(tr!("Fix all")).small()).clicked() {
                        fix = Some(fixable);
                    }
                }
                if !expanded {
                    continue;
                }
                for issue in group.iter().take(500) {
                    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
                    if response.hovered() {
                        ui.painter().rect_filled(rect, 0.0, theme::HOVER);
                    }
                    let text_right = if issue.fix.is_some() { rect.right() - 76.0 } else { rect.right() - 8.0 };
                    crate::panels::fit_text(ui, egui::pos2(rect.left() + 34.0, rect.center().y), &issue.message, theme::TEXT, text_right - rect.left() - 38.0);
                    if issue.fix.is_some() {
                        let button_rect = egui::Rect::from_min_size(egui::pos2(rect.right() - 70.0, rect.top() + 1.0), Vec2::new(64.0, 20.0));
                        if ui.put(button_rect, egui::Button::new(tr!("Fix")).small()).clicked() {
                            fix = Some(vec![(*issue).clone()]);
                        }
                    }
                    if response.clicked() {
                        select = Some(issue.prims.clone());
                    }
                    response.on_hover_text(tr!("Click: select · right-click: ignore")).context_menu(|ui| {
                        if ui.button(tr!("Ignore")).clicked() {
                            ignore = Some(vec![(*issue).clone()]);
                            ui.close();
                        }
                    });
                }
                if group.len() > 500 {
                    crate::panels::message(ui, &tr!("… and {count} more", count = group.len() - 500));
                }
            }
        }
    }
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        if ui.button(tr!("Validate Layer")).on_hover_text(tr!("Shift+V")).clicked() {
            run_changes_only = Some(false);
        }
        if ui.button(tr!("Validate Changes")).clicked() {
            run_changes_only = Some(true);
        }
        if !app.ignored_issues.is_empty() {
            let ignored_now = app.validation.as_ref().map_or(0, |results| results.ignored_count);
            if ui.button(tr!("Clear ignore list")).on_hover_text(tr!("{count} ignored issues, {now} in these results", count = app.ignored_issues.len(), now = ignored_now)).clicked() {
                clear_ignored = true;
            }
        }
    });
    if let (Some(code), Some(results)) = (toggle_group, app.validation.as_mut()) {
        if let Some(index) = results.collapsed_codes.iter().position(|&collapsed| collapsed == code) {
            results.collapsed_codes.remove(index);
        } else {
            results.collapsed_codes.push(code);
        }
    }
    if let Some(prims) = select {
        app.select_issue(&prims);
    }
    if let Some(issues_to_fix) = fix {
        app.fix_issues(issues_to_fix);
    }
    if let Some(issues_to_ignore) = ignore {
        app.ignore_issues(issues_to_ignore);
    }
    if clear_ignored {
        app.ignored_issues.clear();
        if let Some(changes_only) = app.validation.as_ref().map(|results| results.changes_only) {
            app.validate_layer(changes_only);
        }
    }
    if let Some(changes_only) = run_changes_only {
        app.validate_layer(changes_only);
    }
}

#[cfg(test)]
mod tests {
    /// Without osm's `josm-rules` feature the table is empty: everything compiles and the validator finds less.
    #[test]
    fn josm_tag_rules_are_compiled_in() {
        assert!(!osm::tag_checker::TAG_CHECKS.is_empty());
    }
}
