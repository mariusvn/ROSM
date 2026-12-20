//! The JOSM tools that need more than a geometry function: dialogs (coordinates, terrace), "Follow line",
//! pasting the tags of the previous selection, the source tag, and the "Draw buildings" mode.

use crate::app::{App, Mode};
use crate::keymap::Action;
use egui::{Key, Pos2, Stroke};
use osm::{ops, tools, Prim};

pub enum ToolDialog {
    /// Add node, move node or lat/lon tool: coordinates typed or pasted.
    Coords { action: Action, text: String },
    Terrace { parts: String, first: String, step: String, street: String },
}

/// "43.6119 3.8772", "43.6119, 3.8772", one pair per line or all on one: lat, lon pairs, dot decimals.
pub fn parse_coords(s: &str) -> Result<Vec<[f64; 2]>, String> {
    let nums: Vec<f64> = s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter(|x| !x.is_empty()).map(|x| x.parse::<f64>().map_err(|_| format!("nombre illisible : {x}"))).collect::<Result<_, _>>()?;
    if nums.is_empty() || nums.len() % 2 != 0 {
        return Err("Donnez des paires latitude longitude".into());
    }
    nums.chunks(2)
        .map(|c| if (-90.0..=90.0).contains(&c[0]) && (-180.0..=180.0).contains(&c[1]) { Ok(osm::to_merc(c[0], c[1])) } else { Err(format!("hors limites : {} {}", c[0], c[1])) })
        .collect()
}

impl App {
    /// Runs an action from the "Outils" / "Plus d'outils" menus. Returns false for any other action.
    pub fn run_tool(&mut self, a: Action) -> bool {
        use Action::*;
        let tol = 8.0 * self.view.mpp();
        match a {
            Distribute => self.op("Répartir les nœuds", tools::distribute),
            Mirror => self.op("Miroir", tools::mirror),
            Symmetry => self.op("Symétrie", tools::symmetry),
            CreateCircle => self.op_select_new("Créer un cercle", tools::create_circle),
            CircleArc => self.op("Arc de cercle", tools::circle_arc),
            MoveOntoWay => self.op("Déplacer le nœud sur la way", |e, s| tools::move_onto_way(e, s, tol)),
            Disconnect => self.op("Détacher le nœud", tools::disconnect),
            CreateMultipolygon => self.op_select_new("Créer un multipolygone", tools::create_multipolygon),
            UpdateMultipolygon => self.op("Mettre à jour le multipolygone", tools::update_multipolygon),
            AddIntersections => self.op("Nœuds aux intersections", tools::add_intersections),
            SplitObject => self.op("Scinder l'objet", tools::split_object),
            SplitAdjacent => self.op("Scinder les ways adjacentes", tools::split_adjacent),
            ExtractNode => self.op("Extraire le nœud", tools::extract_node),
            ReplaceGeometry => self.op("Remplacer la géométrie", tools::replace_geometry),
            ReverseTerrace => self.op("Inverser les numéros", tools::reverse_terrace),
            FollowLine => self.follow_line(),
            PastePrevTags => self.paste_prev_tags(),
            AddSource => self.add_source(),
            DrawBuildings => self.set_mode(Mode::Building),
            Validate => self.validate_layer(false),
            Quick3d => {
                self.panels.show(crate::panels::PanelId::Building3d);
                self.editor3d.focus_quick = true;
            }
            AddNode | LatLonTool => self.tool_dialog = Some(ToolDialog::Coords { action: a, text: String::new() }),
            MoveNode => {
                let one = self.layer().and_then(|l| match l.sel[..] {
                    [Prim::Node(n)] => Some(l.ds.nodes[n as usize].pos),
                    _ => None,
                });
                match one {
                    Some(p) => {
                        let (lat, lon) = osm::to_latlon(p);
                        self.tool_dialog = Some(ToolDialog::Coords { action: a, text: format!("{lat:.7} {lon:.7}") });
                    }
                    None => self.error("Déplacer le nœud : sélectionnez un seul nœud"),
                }
            }
            Terrace => self.tool_dialog = Some(ToolDialog::Terrace { parts: String::new(), first: String::new(), step: "2".into(), street: String::new() }),
            _ => return false,
        }
        true
    }

    /// Like `op`, then selects what the action created (the newest relation, else way, else node).
    pub fn op_select_new(&mut self, name: &str, f: impl FnOnce(&mut osm::Edit, &[Prim]) -> ops::R) {
        let Some(l) = self.layer() else { return self.op(name, f) };
        let before = (l.ds.nodes.len(), l.ds.ways.len(), l.ds.rels.len());
        self.op(name, f);
        let Some(l) = self.layer_mut() else { return };
        let created = if l.ds.rels.len() > before.2 {
            Some(Prim::Rel(l.ds.rels.len() as u32 - 1))
        } else if l.ds.ways.len() > before.1 {
            Some(Prim::Way(l.ds.ways.len() as u32 - 1))
        } else if l.ds.nodes.len() > before.0 {
            Some(Prim::Node(l.ds.nodes.len() as u32 - 1))
        } else {
            None
        };
        if let Some(p) = created.filter(|&p| l.ds.is_live(p)) {
            l.sel = vec![p];
        }
    }

    /// F: while drawing along an existing way, adds its next node.
    fn follow_line(&mut self) {
        let Some(w) = self.map.draw_way_last() else { return self.error("Suivre la ligne : dessinez d'abord deux nœuds le long d'une way (mode dessin)") };
        let Some(l) = self.layer() else { return };
        let ds = &l.ds;
        let nodes = &ds.ways[w as usize].nodes;
        let (a, b) = (nodes[nodes.len() - 2], nodes[nodes.len() - 1]);
        let next = ds.parent_ways(b).into_iter().filter(|&o| o != w).find_map(|o| {
            let on = &ds.ways[o as usize].nodes;
            let n = on.len();
            (0..n).find_map(|i| {
                if on[i] != b {
                    return None;
                }
                let prev = if i > 0 { Some(on[i - 1]) } else if ds.ways[o as usize].is_closed() { Some(on[n - 2]) } else { None };
                let after = if i + 1 < n { Some(on[i + 1]) } else if ds.ways[o as usize].is_closed() { Some(on[1]) } else { None };
                if prev == Some(a) { after } else if after == Some(a) { prev } else { None }
            })
        });
        let Some(next) = next.filter(|n| !nodes.contains(n) || Some(*n) == nodes.first().copied()) else {
            return self.error("Suivre la ligne : les deux derniers nœuds ne suivent aucune way");
        };
        self.op("Suivre la ligne", |e, _| {
            let mut list = e.ds().ways[w as usize].nodes.clone();
            list.push(next);
            e.set_way_nodes(w, list);
            Ok(())
        });
        self.map.set_draw_last(next);
    }

    /// Remembers the last non-empty selection, for Shift+R.
    pub fn track_selection(&mut self) {
        let cur = self.layer().map(|l| (l.uid.clone(), l.sel.clone()));
        if let Some(cur) = cur.filter(|c| !c.1.is_empty()) {
            if self.sel_now.as_ref() != Some(&cur) {
                self.sel_prev = self.sel_now.replace(cur);
            }
        }
    }

    fn paste_prev_tags(&mut self) {
        let Some((uid, prev)) = self.sel_prev.clone() else { return self.error("Pas de sélection précédente") };
        let Some(l) = self.layer().filter(|l| l.uid == uid) else { return self.error("La sélection précédente est dans un autre calque") };
        let mut tags: Vec<(String, String)> = Vec::new();
        for p in prev.into_iter().filter(|&p| l.ds.is_live(p)) {
            for (k, v) in l.ds.tag_pairs(p) {
                if !tags.iter().any(|t| t.0 == k) {
                    tags.push((k, v));
                }
            }
        }
        if tags.is_empty() {
            return self.error("La sélection précédente n'a pas de tags");
        }
        self.op("Coller les tags précédents", |e, sel| {
            for &p in sel {
                for (k, v) in &tags {
                    e.set_tag(p, k, Some(v));
                }
            }
            Ok(())
        });
    }

    fn add_source(&mut self) {
        let Some(src) = self.imagery.active_source().map(|s| s.name.clone()) else { return self.error("Ajouter le tag source : aucune imagerie affichée") };
        self.op("Ajouter le tag source", |e, sel| {
            if sel.is_empty() {
                return Err("rien de sélectionné".into());
            }
            for &p in sel {
                let v = match e.ds().tag(p, "source") {
                    Some(old) if old.split(';').any(|x| x.trim() == src) => continue,
                    Some(old) => format!("{old};{src}"),
                    None => src.clone(),
                };
                e.set_tag(p, "source", Some(&v));
            }
            Ok(())
        });
    }

    pub fn tool_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as d, Head, Kind};
        let Some(dlg) = &mut self.tool_dialog else { return };
        let (mut ok, mut close) = (false, false);
        let title = match dlg {
            ToolDialog::Coords { action, .. } => action.label().trim_end_matches('…').to_string(),
            ToolDialog::Terrace { .. } => "Découper en maisons mitoyennes".to_string(),
        };
        let (_, x) = d::modal(ctx, "tool_dialog", 400.0, Head::new(&title), |ui| {
            let err = d::body(ui, |ui| {
                let mut err = None;
                match dlg {
                    ToolDialog::Coords { action, text } => {
                        d::hint(ui, match action {
                            Action::LatLonTool => "Une paire latitude longitude par point (un point : un nœud, plusieurs : une way ; refermée si le dernier point répète le premier)",
                            _ => "Latitude longitude, en degrés décimaux",
                        });
                        let multi = *action == Action::LatLonTool;
                        let te = if multi { egui::TextEdit::multiline(text).desired_rows(5) } else { egui::TextEdit::singleline(text) };
                        let r = ui.add(te.font(egui::TextStyle::Monospace).hint_text("43.61190 3.87720").desired_width(f32::INFINITY));
                        r.request_focus();
                        if let (Err(e), false) = (parse_coords(text), text.trim().is_empty()) {
                            d::mark_invalid(ui, &r);
                            err = Some(e);
                        }
                    }
                    ToolDialog::Terrace { parts, first, step, street } => {
                        let bad = !parts.trim().is_empty() && !parts.trim().parse::<usize>().is_ok_and(|n| (2..=100).contains(&n));
                        egui::Grid::new("terrace").num_columns(2).min_col_width(130.0).spacing([10.0, 8.0]).show(ui, |ui| {
                            d::label(ui, "Nombre de maisons");
                            let r = ui.add(egui::TextEdit::singleline(parts).hint_text("2").desired_width(64.0));
                            // first field only while nothing has the keyboard: the others must stay reachable
                            if ui.memory(|m| m.focused().is_none()) {
                                r.request_focus();
                            }
                            if bad {
                                d::mark_invalid(ui, &r);
                            }
                            ui.end_row();
                            d::label(ui, "Premier numéro");
                            ui.add(egui::TextEdit::singleline(first).hint_text("aucun").desired_width(64.0));
                            ui.end_row();
                            d::label(ui, "Pas");
                            ui.add(egui::TextEdit::singleline(step).desired_width(64.0));
                            ui.end_row();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                d::label(ui, "Rue");
                                ui.label(egui::RichText::new("addr:street").monospace().color(d::HINT));
                            });
                            ui.add(egui::TextEdit::singleline(street).desired_width(f32::INFINITY));
                            ui.end_row();
                        });
                        if bad {
                            err = Some("Entre 2 et 100 maisons".to_string());
                        }
                    }
                }
                if let Some(e) = &err {
                    ui.add_space(4.0);
                    d::error_line(ui, e);
                }
                err
            });
            d::footer(ui, |ui| {
                close = d::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape));
                ok = d::button(ui, "Appliquer", Kind::Primary, err.is_none()).clicked() || (err.is_none() && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift));
            });
        });
        if close || x {
            self.tool_dialog = None;
            return;
        }
        if !ok {
            return;
        }
        match self.tool_dialog.take().unwrap() {
            ToolDialog::Coords { action, text } => {
                let Ok(pts) = parse_coords(&text) else { return };
                match action {
                    Action::MoveNode => self.op("Déplacer le nœud", |e, sel| match sel {
                        [Prim::Node(n)] => {
                            e.move_node(*n, pts[0]);
                            Ok(())
                        }
                        _ => Err("sélectionnez un seul nœud".into()),
                    }),
                    _ => {
                        self.ensure_layer();
                        let name = if pts.len() == 1 { "Ajouter un nœud" } else { "Outil lat/lon" };
                        self.op_select_new(name, |e, _| {
                            let mut ids: Vec<u32> = Vec::new();
                            let closed = pts.len() > 3 && pts.first() == pts.last();
                            for p in &pts[..pts.len() - usize::from(closed)] {
                                ids.push(e.add_node(*p, osm::Tags::default()));
                            }
                            if ids.len() > 1 {
                                if closed {
                                    ids.push(ids[0]);
                                }
                                e.add_way(ids, osm::Tags::default());
                            }
                            Ok(())
                        });
                        if let Some(b) = osm::bbox(pts.iter().copied()) {
                            self.view.center = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
                        }
                    }
                }
            }
            ToolDialog::Terrace { parts, first, step, street } => {
                let parts = parts.trim().parse().unwrap_or(2);
                let numbers = first.trim().parse::<i64>().ok().map(|f| (f, step.trim().parse::<i64>().unwrap_or(1)));
                self.op("Découper en maisons", |e, s| tools::terrace(e, s, parts, numbers, Some(street.as_str())));
            }
        }
    }

    /// Draw buildings: first click a corner, second the other end of the front, third sets the depth.
    pub fn building_mode(&mut self, resp: &egui::Response) {
        if !resp.clicked_by(egui::PointerButton::Primary) {
            return;
        }
        let Some(at) = resp.interact_pointer_pos() else { return };
        let p = self.view.to_merc(at);
        self.map.building.push(p);
        if self.map.building.len() < 3 {
            return;
        }
        let c = tools::building_corners(self.map.building[0], self.map.building[1], self.map.building[2]);
        self.map.building.clear();
        self.ensure_layer();
        self.op_select_new("Dessiner un bâtiment", |e, _| {
            let ids: Vec<u32> = c.iter().map(|&p| e.add_node(p, osm::Tags::default())).collect();
            let tags = e.intern_tags(&[("building".to_string(), "yes".to_string())]);
            e.add_way(vec![ids[0], ids[1], ids[2], ids[3], ids[0]], tags);
            Ok(())
        });
    }

    /// Outline of the building being drawn, following the pointer.
    pub fn building_preview(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        let (Some(h), false) = (hover, self.map.building.is_empty()) else { return };
        let s = Stroke::new(1.5_f32, crate::style::SEL);
        let m = self.view.to_merc(h);
        let pts: Vec<Pos2> = match self.map.building[..] {
            [a] => vec![self.view.to_screen(a), h],
            [a, b] => {
                let c = tools::building_corners(a, b, m);
                let mut v: Vec<Pos2> = c.iter().map(|&p| self.view.to_screen(p)).collect();
                v.push(v[0]);
                v
            }
            _ => return,
        };
        painter.add(egui::Shape::line(pts, s));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn coordinates() {
        assert_eq!(super::parse_coords("43.6 3.8\n43.7, 3.9").unwrap().len(), 2);
        assert!(super::parse_coords("43.6").is_err());
        assert!(super::parse_coords("95 3").is_err());
    }
}
