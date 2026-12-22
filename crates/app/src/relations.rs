//! Relations panel and relation editor (JOSM's relation list and "Edit relation" dialog). The editor holds the
//! members; the relation's own tags are edited in the Tags panel, where "New relation" leaves it selected.

use crate::app::App;
use crate::dialog::{self, DialogHeader};
use crate::icons::{self, icon};
use crate::panels::{button_bar, list_row, message, prim_icon, prim_row_label};
use crate::theme;
use egui::{Sense, Vec2};
use i18n::tr;
use osm::{DataSet, Edit, Member, Primitive, Tags};

pub struct RelationEditor {
    layer_uid: String,
    relation: u32,
    selected_member: Option<usize>,
    /// Text of the role fields, rebuilt from the data while none is being typed in.
    roles: Vec<String>,
    /// Data version `roles` was built from.
    roles_version: Option<u64>,
}

pub fn panel(app: &mut App, ui: &mut egui::Ui) {
    let Some(layer_index) = app.active else { return message(ui, tr!("No layer")) };
    let layer = &app.layers[layer_index];
    let (mut picked, mut opened) = (None, None);
    let mut live_count = 0;
    for relation in 0..layer.dataset.relations.len() as u32 {
        let prim = Primitive::Relation(relation);
        if !layer.dataset.is_live(prim) {
            continue;
        }
        live_count += 1;
        let relation_type = layer.dataset.tag(prim, "type").unwrap_or("");
        let row = list_row(ui, layer.selection.contains(&prim), prim_icon(&layer.dataset, prim), &prim_row_label(&layer.dataset, &app.presets, prim), relation_type, false);
        if row.clicked() {
            picked = Some(prim);
        }
        if row.double_clicked() {
            opened = Some(relation);
        }
    }
    if live_count == 0 {
        message(ui, tr!("No relations"));
    }
    if let Some(prim) = picked {
        app.layers[layer_index].selection = vec![prim];
    }
    if let Some(relation) = opened {
        app.open_relation_editor(relation);
    }
}

/// The relation the selection is, if it is exactly one.
fn selected_relation(app: &App) -> Option<u32> {
    match app.layer()?.selection[..] {
        [Primitive::Relation(relation)] => Some(relation),
        _ => None,
    }
}

fn new_member(edit: &mut Edit, prim: Primitive, role: &str) -> Member {
    let id = edit.dataset().meta(prim).id;
    Member { kind: prim.kind(), id, role: edit.intern(role) }
}

pub fn bar(app: &mut App, ui: &mut egui::Ui) {
    let has_selection = app.layer().is_some_and(|layer| !layer.selection.is_empty());
    let relation = selected_relation(app);
    button_bar(ui, |ui| {
        if icons::button(ui, 24.0, icon!("add"), tr!("New relation with the selected objects as members"), has_selection, false).clicked() {
            app.op_select_new(tr!("Create relation"), |edit, selection| {
                let members = selection.iter().map(|&prim| new_member(edit, prim, "")).collect();
                edit.add_relation(members, Tags::default());
                Ok(())
            });
            if let Some(relation) = selected_relation(app) {
                app.open_relation_editor(relation);
                app.panels.show(crate::panels::PanelId::Tags);
                app.tags.focus_new_tag();
            }
        }
        if icons::button(ui, 24.0, icon!("edit"), tr!("Edit the selected relation"), relation.is_some(), false).clicked() {
            app.open_relation_editor(relation.unwrap());
        }
        if icons::button(ui, 24.0, icon!("members"), tr!("Select the members of the selected relation"), relation.is_some(), false).clicked() {
            let layer = app.layer_mut().unwrap();
            layer.selection = live_members(&layer.dataset, relation.unwrap());
        }
    });
}

/// Members of `relation` present in the layer, without repeats.
fn live_members(dataset: &DataSet, relation: u32) -> Vec<Primitive> {
    let mut members: Vec<Primitive> = Vec::new();
    for member in &dataset.relations[relation as usize].members {
        if let Some(prim) = dataset.by_id(member.kind, member.id).filter(|&prim| dataset.is_live(prim) && !members.contains(&prim)) {
            members.push(prim);
        }
    }
    members
}

impl App {
    pub fn open_relation_editor(&mut self, relation: u32) {
        let Some(layer) = self.layer() else { return };
        self.relation_editor = Some(RelationEditor { layer_uid: layer.uid.clone(), relation, selected_member: None, roles: Vec::new(), roles_version: None });
    }

    /// The relation editor window, while open.
    pub fn relation_editor_ui(&mut self, ctx: &egui::Context) {
        let Some(editor) = &mut self.relation_editor else { return };
        let Some(layer_index) = self.layers.iter().position(|layer| layer.uid == editor.layer_uid) else {
            self.relation_editor = None;
            return;
        };
        let current_selection = self.layers[layer_index].selection.clone();
        let layer = &mut self.layers[layer_index];
        let relation = editor.relation;
        if !layer.dataset.is_live(Primitive::Relation(relation)) {
            self.relation_editor = None;
            return;
        }
        let members = layer.dataset.relations[relation as usize].members.clone();
        // while a role is being typed the fields keep their text, unless the members changed under them
        if editor.roles.len() != members.len() || (editor.roles_version != Some(layer.dataset.version) && !ctx.egui_wants_keyboard_input()) {
            editor.roles = members.iter().map(|member| layer.dataset.strings.str(member.role).to_string()).collect();
            editor.roles_version = Some(layer.dataset.version);
        }
        editor.selected_member = editor.selected_member.filter(|&i| i < members.len());
        let title = tr!("Relation: {relation}", relation = prim_row_label(&layer.dataset, &self.presets, Primitive::Relation(relation)));
        let mut open = true;
        // new member list, and the map selection to set
        let mut new_members: Option<Vec<(Member, String)>> = None;
        let mut select: Option<Vec<Primitive>> = None;
        let mut download_members = false;
        let as_pairs = |members: &[Member], roles: &[String]| -> Vec<(Member, String)> { members.iter().cloned().zip(roles.iter().cloned()).collect() };
        dialog::window(ctx, "relation_editor", 460.0, DialogHeader::new(&title).icon(icon!("relation"), dialog::ICON_BLUE), &mut open, |ui| {
            dialog::body(ui, |ui| {
                ui.label(egui::RichText::new(tr!("Members ({count})", count = members.len())).color(dialog::LABEL));
                dialog::list_box(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(16.0 * 24.0).auto_shrink([false, true]).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if members.is_empty() {
                            message(ui, tr!("No members"));
                        }
                        for (i, member) in members.iter().enumerate() {
                            let (rect, row) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                            let selected = editor.selected_member == Some(i);
                            let background = if selected { theme::SEL_BG } else if row.hovered() { theme::HOVER } else { egui::Color32::TRANSPARENT };
                            ui.painter().rect_filled(rect, 0.0, background);
                            let prim = layer.dataset.by_id(member.kind, member.id).filter(|&prim| layer.dataset.is_live(prim));
                            let (member_icon, label) = match prim {
                                Some(prim) => (prim_icon(&layer.dataset, prim), prim_row_label(&layer.dataset, &self.presets, prim)),
                                None => (icon!("relation"), tr!("{kind} {id} (not downloaded)", kind = member.kind.name(), id = member.id)),
                            };
                            icons::paint(ui, member_icon, egui::pos2(rect.left() + 15.0, rect.center().y), 14.0, if selected { theme::SEL_ICON } else { theme::ICON });
                            let role_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + 30.0, rect.top() + 2.0), Vec2::new(110.0, 20.0));
                            let role_field = ui.put(role_rect, egui::TextEdit::singleline(&mut editor.roles[i]).hint_text(tr!("role")).font(egui::FontId::proportional(12.0)));
                            if role_field.has_focus() {
                                editor.selected_member = Some(i);
                            }
                            if role_field.lost_focus() && editor.roles[i].trim() != layer.dataset.strings.str(member.role) {
                                editor.roles[i] = editor.roles[i].trim().to_string();
                                new_members = Some(as_pairs(&members, &editor.roles));
                            }
                            crate::panels::fit_text(ui, egui::pos2(role_rect.right() + 8.0, rect.center().y), &label, if selected { theme::SEL_TEXT } else { theme::TEXT }, rect.right() - role_rect.right() - 16.0);
                            if row.clicked() {
                                editor.selected_member = Some(i);
                            }
                            if row.double_clicked() {
                                select = prim.map(|prim| vec![prim]);
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let selected = editor.selected_member;
                    let addable: Vec<Primitive> = current_selection.iter().copied().filter(|&prim| prim != Primitive::Relation(relation)).collect();
                    if dialog::button(ui, tr!("Add selection"), dialog::ButtonKind::Primary, !addable.is_empty()).on_hover_text(tr!("Append the objects selected on the map")).clicked() {
                        let mut pairs = as_pairs(&members, &editor.roles);
                        for prim in addable {
                            let (kind, id) = (prim.kind(), layer.dataset.meta(prim).id);
                            if !members.iter().any(|member| member.kind == kind && member.id == id) {
                                pairs.push((Member { kind, id, role: 0 }, String::new()));
                            }
                        }
                        new_members = Some(pairs);
                    }
                    let some_missing = members.iter().any(|member| layer.dataset.by_id(member.kind, member.id).is_none_or(|prim| !layer.dataset.is_live(prim)));
                    let on_server = layer.dataset.meta(Primitive::Relation(relation)).id > 0;
                    if icons::button(ui, 24.0, icon!("download"), tr!("Download the members that are not loaded"), some_missing && on_server, false).clicked() {
                        download_members = true;
                    }
                    if icons::button(ui, 24.0, icon!("members"), tr!("Select all members on the map"), !members.is_empty(), false).clicked() {
                        select = Some(live_members(&layer.dataset, relation));
                    }
                    if icons::button(ui, 24.0, icon!("remove"), tr!("Remove the member from the relation"), selected.is_some(), false).clicked() {
                        let mut pairs = as_pairs(&members, &editor.roles);
                        pairs.remove(selected.unwrap());
                        new_members = Some(pairs);
                    }
                    if icons::button(ui, 24.0, icon!("arrow-up"), tr!("Move up"), selected.is_some_and(|i| i > 0), false).clicked() {
                        let mut pairs = as_pairs(&members, &editor.roles);
                        pairs.swap(selected.unwrap(), selected.unwrap() - 1);
                        editor.selected_member = Some(selected.unwrap() - 1);
                        new_members = Some(pairs);
                    }
                    if icons::button(ui, 24.0, icon!("arrow-down"), tr!("Move down"), selected.is_some_and(|i| i + 1 < members.len()), false).clicked() {
                        let mut pairs = as_pairs(&members, &editor.roles);
                        pairs.swap(selected.unwrap(), selected.unwrap() + 1);
                        editor.selected_member = Some(selected.unwrap() + 1);
                        new_members = Some(pairs);
                    }
                });
                dialog::hint(ui, tr!("Double-click a member to select it on the map. Tags: select the relation, then use the Tags panel."));
            });
        });
        if let Some(pairs) = new_members {
            let mut edit = layer.dataset.edit();
            let members = pairs.into_iter().map(|(member, role)| Member { role: edit.intern(&role), ..member }).collect();
            edit.set_members(relation, members);
            edit.commit(tr!("Edit relation"));
            editor.roles_version = None;
        }
        if let Some(prims) = select {
            layer.selection = prims;
        }
        if download_members {
            let (layer_uid, relation_id) = (layer.uid.clone(), layer.dataset.meta(Primitive::Relation(relation)).id);
            if self.layer_is_of_this_server() {
                self.load_objects_into(ctx, vec![(osm::Kind::Relation, relation_id)], Some(layer_uid), true);
            }
        }
        if !open {
            self.relation_editor = None;
        }
    }
}
