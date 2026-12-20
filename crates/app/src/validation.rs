//! Validation results: the panel (grouped by problem, click to select and zoom, one-click fixes) and the
//! checks run before an upload.

use crate::app::App;
use crate::theme as t;
use egui::{Sense, Ui, Vec2};
use osm::validate::{self, Code, Fix, Issue, Severity};
use osm::{ops, Prim};

/// Last validation run, for the active layer it was run on.
pub struct Results {
    pub layer: String,
    /// Data generation and merge count it was run on: older results are flagged as outdated.
    pub generation: (u64, u64),
    /// Whole layer, or only what an upload would send.
    pub changes_only: bool,
    pub issues: Vec<Issue>,
    /// Groups the user collapsed.
    pub closed: Vec<Code>,
}

impl App {
    /// Shift+V: checks the whole active layer and shows the results panel.
    pub fn validate_layer(&mut self, changes_only: bool) {
        let Some(l) = self.layer() else { return self.error("Aucun calque à valider") };
        let scope = changes_only.then(|| validate::changed_scope(&l.ds));
        let t0 = std::time::Instant::now();
        let issues = validate::validate(&l.ds, scope.as_ref());
        let (uid, generation) = (l.uid.clone(), (l.ds.generation, l.ds.merges));
        let (e, w) = count(&issues);
        self.info(format!("Validation : {e} erreur(s), {w} avertissement(s) en {} ms", t0.elapsed().as_millis()));
        self.validation = Some(Results { layer: uid, generation, changes_only, issues, closed: Vec::new() });
        self.panels.show(crate::panels::PanelId::Validation);
    }

    fn select_issue(&mut self, prims: &[Prim]) {
        if let Some(l) = self.layer_mut() {
            l.sel = prims.iter().copied().filter(|&p| l.ds.is_live(p)).collect();
        }
        self.zoom_selection();
    }

    fn fix_issues(&mut self, list: Vec<Issue>) {
        let n = list.len();
        let name = if n == 1 { "Correction de validation".to_string() } else { format!("{n} corrections de validation") };
        // one undo step for the whole batch; issues already solved by an earlier fix are skipped
        self.op(&name, |e, _| {
            for i in &list {
                let live: Vec<Prim> = i.prims.iter().copied().filter(|&p| e.ds().is_live(p)).collect();
                let r = match i.fix {
                    Some(Fix::MergeNodes) if live.len() > 1 => ops::merge_nodes(e, &live),
                    Some(Fix::Delete) if !live.is_empty() => ops::delete(e, &live),
                    _ => Ok(()),
                };
                r?;
            }
            Ok(())
        });
        // the list is now out of date: run it again on the same scope
        if let Some(r) = &self.validation {
            let changes_only = r.changes_only;
            self.validate_layer(changes_only);
        }
    }
}

pub fn count(issues: &[Issue]) -> (usize, usize) {
    let e = issues.iter().filter(|i| i.severity() == Severity::Error).count();
    (e, issues.len() - e)
}

/// Short note after the panel title.
pub fn detail(app: &App) -> String {
    match &app.validation {
        Some(r) => {
            let (e, w) = count(&r.issues);
            format!("{e} err. · {w} avert.")
        }
        None => String::new(),
    }
}

pub fn panel(app: &mut App, ui: &mut Ui) {
    let current = app.layer().map(|l| (l.uid.clone(), (l.ds.generation, l.ds.merges)));
    let mut run = None;
    let mut pick: Option<Vec<Prim>> = None;
    let mut fix: Option<Vec<Issue>> = None;
    let mut toggle: Option<Code> = None;
    match &app.validation {
        None => {
            crate::panels::message(ui, "Aucune validation lancée (Maj+V)");
        }
        Some(r) if current.as_ref().is_none_or(|c| c.0 != r.layer) => {
            crate::panels::message(ui, "Résultats d'un autre calque");
        }
        Some(r) => {
            if current.is_some_and(|c| c.1 != r.generation) {
                crate::panels::message(ui, "Données modifiées depuis : relancez la validation");
            }
            if r.issues.is_empty() {
                crate::panels::message(ui, if r.changes_only { "Aucun problème dans les modifications" } else { "Aucun problème trouvé" });
            }
            let mut codes: Vec<Code> = r.issues.iter().map(|i| i.code).collect();
            codes.dedup();
            for code in codes {
                let group: Vec<&Issue> = r.issues.iter().filter(|i| i.code == code).collect();
                let open = !r.closed.contains(&code);
                let fixable: Vec<Issue> = group.iter().filter(|i| i.fix.is_some()).map(|&i| i.clone()).collect();
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(rect, 0.0, t::HOVER);
                }
                let color = if code.severity() == Severity::Error { t::ERROR } else { t::WARN };
                let c = rect.left_center() + Vec2::new(11.0, 0.0);
                let tri = if open { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(3.0, 0.0), c + Vec2::new(-2.0, 4.0)] };
                ui.painter().add(egui::Shape::convex_polygon(tri, t::WEAK, egui::Stroke::NONE));
                ui.painter().circle_filled(rect.left_center() + Vec2::new(24.0, 0.0), 4.0, color);
                ui.painter().text(rect.left_center() + Vec2::new(34.0, 0.0), egui::Align2::LEFT_CENTER, format!("{}  ({})", code.title(), group.len()), t::semibold(12.0), t::TEXT);
                if resp.clicked() {
                    toggle = Some(code);
                }
                if !fixable.is_empty() {
                    let b = egui::Rect::from_min_size(egui::pos2(rect.right() - 92.0, rect.top() + 2.0), Vec2::new(86.0, 20.0));
                    if ui.put(b, egui::Button::new("Tout corriger").small()).clicked() {
                        fix = Some(fixable);
                    }
                }
                if !open {
                    continue;
                }
                for i in group.iter().take(500) {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 0.0, t::HOVER);
                    }
                    let right = if i.fix.is_some() { rect.right() - 76.0 } else { rect.right() - 8.0 };
                    crate::panels::fit_text(ui, egui::pos2(rect.left() + 34.0, rect.center().y), &i.message, t::TEXT, right - rect.left() - 38.0);
                    if i.fix.is_some() {
                        let b = egui::Rect::from_min_size(egui::pos2(rect.right() - 70.0, rect.top() + 1.0), Vec2::new(64.0, 20.0));
                        if ui.put(b, egui::Button::new("Corriger").small()).clicked() {
                            fix = Some(vec![(*i).clone()]);
                        }
                    }
                    if resp.clicked() {
                        pick = Some(i.prims.clone());
                    }
                }
                if group.len() > 500 {
                    crate::panels::message(ui, &format!("… et {} autres", group.len() - 500));
                }
            }
        }
    }
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        if ui.button("Valider le calque").on_hover_text("Maj+V").clicked() {
            run = Some(false);
        }
        if ui.button("Valider les modifications").clicked() {
            run = Some(true);
        }
    });
    if let (Some(code), Some(r)) = (toggle, app.validation.as_mut()) {
        if let Some(k) = r.closed.iter().position(|&c| c == code) {
            r.closed.remove(k);
        } else {
            r.closed.push(code);
        }
    }
    if let Some(p) = pick {
        app.select_issue(&p);
    }
    if let Some(list) = fix {
        app.fix_issues(list);
    }
    if let Some(changes_only) = run {
        app.validate_layer(changes_only);
    }
}
