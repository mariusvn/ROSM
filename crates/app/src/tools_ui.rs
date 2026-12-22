//! The JOSM tools that need more than a geometry function: dialogs (coordinates, terrace), "Follow line",
//! pasting the tags of the previous selection, the source tag, and the "Draw buildings" mode.

use crate::app::{App, Mode};
use crate::keymap::Action;
use egui::{Key, Pos2, Stroke};
use i18n::tr;
use osm::{ops, tools, Primitive};

pub enum ToolDialog {
    /// Add node, move node or lat/lon tool: coordinates typed or pasted.
    Coords { action: Action, text: String },
    Terrace { parts: String, first: String, step: String, street: String },
    /// Ctrl+F. `mode`: what becomes of the current selection (JOSM's four choices).
    Search { query: String, mode: SearchMode },
    /// Join overlapping Areas when the ways' tags differ: one choice per key, as JOSM's tag conflict dialog.
    JoinTags { decisions: Vec<osm::join_areas::TagDecision> },
}

#[derive(Clone, Copy, PartialEq)]
pub enum SearchMode {
    Replace,
    Add,
    Remove,
    Within,
}

/// "43.6119 3.8772", "43.6119, 3.8772", one pair per line or all on one: lat, lon pairs, dot decimals.
pub fn parse_coords(text: &str) -> Result<Vec<[f64; 2]>, String> {
    let numbers: Vec<f64> = text
        .split(|character: char| !(character.is_ascii_digit() || character == '.' || character == '-'))
        .filter(|token| !token.is_empty())
        .map(|token| token.parse::<f64>().map_err(|_| tr!("unreadable number: {number}", number = token)))
        .collect::<Result<_, _>>()?;
    if numbers.is_empty() || numbers.len() % 2 != 0 {
        return Err(tr!("Give latitude longitude pairs").into());
    }
    numbers
        .chunks(2)
        .map(|pair| {
            let (lat, lon) = (pair[0], pair[1]);
            if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) {
                Ok(osm::latlon_to_mercator(lat, lon))
            } else {
                Err(tr!("out of range: {lat} {lon}", lat = lat, lon = lon))
            }
        })
        .collect()
}

impl App {
    /// Runs an action from the "Tools" and "Buildings" menus. Returns false for any other action.
    pub fn run_tool(&mut self, action: Action) -> bool {
        use Action::*;
        let snap_tolerance = 8.0 * self.view.mercator_metres_per_point();
        match action {
            Distribute => self.op(tr!("Distribute Nodes"), tools::distribute),
            Mirror => self.op(tr!("Mirror"), tools::mirror),
            Symmetry => self.op(tr!("Symmetry"), tools::symmetry),
            CreateCircle => self.op_select_new(tr!("Create Circle"), tools::create_circle),
            CircleArc => self.op(tr!("Circle Arc"), tools::circle_arc),
            MoveOntoWay => self.op(tr!("Move Node onto Way"), |edit, selection| tools::move_onto_way(edit, selection, snap_tolerance)),
            Disconnect => self.op(tr!("Disconnect Node"), tools::disconnect),
            CreateMultipolygon => self.op_select_new(tr!("Create Multipolygon"), tools::create_multipolygon),
            UpdateMultipolygon => self.op(tr!("Update Multipolygon"), tools::update_multipolygon),
            AddIntersections => self.op_select_new(tr!("Add Nodes at Intersections"), tools::add_intersections),
            SplitObject => self.op(tr!("Split Object"), tools::split_object),
            SplitAdjacent => self.op(tr!("Split Adjacent Ways"), tools::split_adjacent),
            ExtractNode => self.op(tr!("Extract Node"), tools::extract_node),
            ReplaceGeometry => self.op(tr!("Replace Geometry"), tools::replace_geometry),
            ReverseTerrace => self.op(tr!("Reverse House Numbers"), tools::reverse_terrace),
            JoinAreas => self.start_join_areas(),
            AlignWayNodes => self.op(tr!("Align Way Nodes"), tools::align_way_nodes),
            ReplaceMembership => self.op(tr!("Replace Membership"), tools::replace_membership),
            UnglueRelation => self.unglue_relation(),
            PasteRelations => self.paste_relations(),
            BuildingShapeCircle | BuildingShapeRectangle => {
                self.building_circle = action == BuildingShapeCircle;
                self.map.building.clear();
            }
            FollowLine => self.follow_line(),
            PastePrevTags => self.paste_prev_tags(),
            AddSource => self.add_source(),
            DrawBuildings => self.set_mode(Mode::Building),
            DrawBuildingPart => self.set_mode(Mode::BuildingPart),
            Validate => self.validate_layer(false),
            Quick3d => {
                self.panels.show(crate::panels::PanelId::Building3d);
                self.editor3d.focus_quick = true;
            }
            AddNode | LatLonTool => self.tool_dialog = Some(ToolDialog::Coords { action, text: String::new() }),
            MoveNode => {
                let single_node_position = self.layer().and_then(|layer| match layer.selection[..] {
                    [Primitive::Node(node)] => Some(layer.dataset.nodes[node as usize].pos),
                    _ => None,
                });
                match single_node_position {
                    Some(position) => {
                        let (lat, lon) = osm::mercator_to_latlon(position);
                        self.tool_dialog = Some(ToolDialog::Coords { action, text: format!("{lat:.7} {lon:.7}") });
                    }
                    None => self.error(tr!("Move Node: select a single node")),
                }
            }
            Search => self.tool_dialog = Some(ToolDialog::Search { query: self.last_search.clone(), mode: SearchMode::Replace }),
            Terrace => self.tool_dialog = Some(ToolDialog::Terrace { parts: String::new(), first: String::new(), step: "2".into(), street: String::new() }),
            _ => return false,
        }
        true
    }

    /// Runs a search on the active layer and changes the selection as `mode` says.
    fn search(&mut self, query_text: &str, mode: SearchMode) {
        self.last_search = query_text.to_string();
        let Ok(query) = osm::search::Query::parse(query_text) else { return };
        let Some(layer) = self.layer_mut() else { return self.error(tr!("No active layer")) };
        let found = query.find(&layer.dataset);
        let found_count = found.len();
        let selection = &mut layer.selection;
        // sets: selections can hold a million objects
        let found_set: ahash::AHashSet<Primitive> = found.iter().copied().collect();
        match mode {
            SearchMode::Replace => *selection = found,
            SearchMode::Add => {
                let already_selected: ahash::AHashSet<Primitive> = selection.iter().copied().collect();
                selection.extend(found.into_iter().filter(|prim| !already_selected.contains(prim)));
            }
            SearchMode::Remove => selection.retain(|prim| !found_set.contains(prim)),
            SearchMode::Within => selection.retain(|prim| found_set.contains(prim)),
        }
        let selected_count = selection.len();
        self.info(tr!("Search: {found} found, {selected} selected", found = found_count, selected = selected_count));
    }

    /// Like `op`, then selects what the action created: its relation, else its ways, else its nodes.
    pub fn op_select_new(&mut self, name: &str, edit_fn: impl FnOnce(&mut osm::Edit, &[Primitive]) -> ops::EditResult) {
        let Some(layer) = self.layer() else { return self.op(name, edit_fn) };
        let (nodes_before, ways_before, relations_before) = (layer.dataset.nodes.len(), layer.dataset.ways.len(), layer.dataset.relations.len());
        self.op(name, edit_fn);
        let Some(layer) = self.layer_mut() else { return };
        // what was created, of the highest kind: the relation, the ways, else the nodes (Unglue's copies)
        let created: Vec<Primitive> = if layer.dataset.relations.len() > relations_before {
            (relations_before as u32..layer.dataset.relations.len() as u32).map(Primitive::Relation).collect()
        } else if layer.dataset.ways.len() > ways_before {
            (ways_before as u32..layer.dataset.ways.len() as u32).map(Primitive::Way).collect()
        } else {
            (nodes_before as u32..layer.dataset.nodes.len() as u32).map(Primitive::Node).collect()
        };
        let created: Vec<Primitive> = created.into_iter().filter(|&prim| layer.dataset.is_live(prim)).collect();
        if !created.is_empty() {
            layer.selection = created;
        }
    }

    /// Join overlapping Areas: checks the selection, then joins, or first asks about the tags the ways disagree on.
    fn start_join_areas(&mut self) {
        let Some(layer) = self.layer() else { return self.error(tr!("No active layer")) };
        match osm::join_areas::prepare(&layer.dataset, &layer.selection) {
            Err(message) => self.error(tr!("{action}: {error}", action = tr!("Join overlapping Areas"), error = message)),
            Ok(decisions) if decisions.iter().any(|decision| decision.choice == osm::join_areas::TagChoice::Undecided) => {
                self.tool_dialog = Some(ToolDialog::JoinTags { decisions })
            }
            Ok(decisions) => self.join_areas(&decisions),
        }
    }

    /// Joins with the tags decided, then selects the outlines and inner ways, as JOSM.
    fn join_areas(&mut self, decisions: &[osm::join_areas::TagDecision]) {
        let mut joined = None;
        self.op(tr!("Join overlapping Areas"), |edit, selection| {
            joined = Some(osm::join_areas::join_areas(edit, selection, decisions)?);
            Ok(())
        });
        let (Some(joined), Some(layer)) = (joined, self.layer_mut()) else { return };
        layer.selection = joined.ways.iter().map(|&way_index| Primitive::Way(way_index)).collect();
        if joined.relations_changed {
            self.info(tr!("Some of the ways were part of relations that have been modified. Please verify no errors have been introduced."));
        }
    }

    /// Unglue Relation, then the copies are selected along with the originals, as in utilsplugin2.
    fn unglue_relation(&mut self) {
        let Some(layer) = self.layer() else { return self.op(tr!("Unglue Relation"), tools::unglue_relation) };
        let (nodes_before, ways_before, relations_before) = (layer.dataset.nodes.len(), layer.dataset.ways.len(), layer.dataset.relations.len());
        self.op(tr!("Unglue Relation"), tools::unglue_relation);
        let Some(layer) = self.layer_mut() else { return };
        let dataset = &layer.dataset;
        let copies = (nodes_before as u32..dataset.nodes.len() as u32)
            .map(Primitive::Node)
            .chain((ways_before as u32..dataset.ways.len() as u32).map(Primitive::Way))
            .chain((relations_before as u32..dataset.relations.len() as u32).map(Primitive::Relation))
            .filter(|&prim| dataset.is_live(prim));
        layer.selection.extend(copies);
    }

    /// Paste Relations: the objects of the last Copy that still exist in the active layer.
    fn paste_relations(&mut self) {
        // on another server the same numbers are other objects
        let same_server = |clip: &&crate::app::Clip| self.layer().is_some_and(|layer| layer.dataset.server == clip.server);
        let copied_ids = self.clipboard.as_ref().filter(same_server).map(|clip| clip.copied.clone()).unwrap_or_default();
        let copied: Vec<Primitive> = match self.layer() {
            Some(layer) => copied_ids.iter().filter_map(|&(kind, id)| layer.dataset.by_id(kind, id)).filter(|&prim| layer.dataset.is_live(prim)).collect(),
            None => Vec::new(),
        };
        if copied.is_empty() {
            return self.error(tr!("Paste Relations: copy objects that are members of relations first"));
        }
        self.op(tr!("Paste Relations"), |edit, selection| tools::paste_relations(edit, selection, &copied));
    }

    /// F: while drawing along an existing way, adds its next node.
    fn follow_line(&mut self) {
        let Some(drawn_way) = self.map.draw_way_last() else { return self.error(tr!("Follow Line: first draw two nodes along a way (draw mode)")) };
        let Some(layer) = self.layer() else { return };
        let data = &layer.dataset;
        let drawn_nodes = &data.ways[drawn_way as usize].nodes;
        let (before_last, last) = (drawn_nodes[drawn_nodes.len() - 2], drawn_nodes[drawn_nodes.len() - 1]);
        let next = data.parent_ways(last).into_iter().filter(|&other_way| other_way != drawn_way).find_map(|other_way| {
            let other_nodes = &data.ways[other_way as usize].nodes;
            let node_count = other_nodes.len();
            let closed = data.ways[other_way as usize].is_closed();
            (0..node_count).find_map(|i| {
                if other_nodes[i] != last {
                    return None;
                }
                let previous = if i > 0 { Some(other_nodes[i - 1]) } else if closed { Some(other_nodes[node_count - 2]) } else { None };
                let following = if i + 1 < node_count { Some(other_nodes[i + 1]) } else if closed { Some(other_nodes[1]) } else { None };
                if previous == Some(before_last) {
                    following
                } else if following == Some(before_last) {
                    previous
                } else {
                    None
                }
            })
        });
        let Some(next) = next.filter(|node| !drawn_nodes.contains(node) || Some(*node) == drawn_nodes.first().copied()) else {
            return self.error(tr!("Follow Line: the last two nodes follow no way"));
        };
        self.op(tr!("Follow Line"), |edit, _| {
            let mut way_nodes = edit.dataset().ways[drawn_way as usize].nodes.clone();
            way_nodes.push(next);
            edit.set_way_nodes(drawn_way, way_nodes);
            Ok(())
        });
        self.map.set_draw_last(next);
    }

    /// Remembers the last non-empty selection, for Shift+R.
    /// Notes the imagery shown when the active layer is edited, for the upload's automatic source.
    pub fn track_imagery_used(&mut self) {
        let shown_imagery = self.imagery.active_source().map(|source| source.name.clone());
        let Some(layer) = self.layer_mut() else { return };
        if layer.imagery_checked_version != layer.dataset.version {
            layer.imagery_checked_version = layer.dataset.version;
            if let Some(name) = shown_imagery.filter(|name| !layer.imagery_used.contains(name)) {
                layer.imagery_used.push(name);
            }
        }
    }

    pub fn track_selection(&mut self) {
        let current = self.layer().map(|layer| (layer.uid.clone(), layer.selection.clone()));
        if let Some(current) = current.filter(|(_, selection)| !selection.is_empty()) {
            if self.sel_now.as_ref() != Some(&current) {
                self.sel_prev = self.sel_now.replace(current);
            }
        }
    }

    fn paste_prev_tags(&mut self) {
        let Some((layer_uid, previous_selection)) = self.sel_prev.clone() else { return self.error(tr!("No previous selection")) };
        let Some(layer) = self.layer().filter(|layer| layer.uid == layer_uid) else { return self.error(tr!("The previous selection is in another layer")) };
        let mut tags: Vec<(String, String)> = Vec::new();
        for prim in previous_selection.into_iter().filter(|&prim| layer.dataset.is_live(prim)) {
            for (key, value) in layer.dataset.tag_pairs(prim) {
                if !tags.iter().any(|tag| tag.0 == key) {
                    tags.push((key, value));
                }
            }
        }
        if tags.is_empty() {
            return self.error(tr!("The previous selection has no tags"));
        }
        self.op(tr!("Paste Previous Tags"), |edit, selection| {
            for &prim in selection {
                for (key, value) in &tags {
                    edit.set_tag(prim, key, Some(value));
                }
            }
            Ok(())
        });
    }

    fn add_source(&mut self) {
        let Some(imagery_name) = self.imagery.active_source().map(|source| source.name.clone()) else { return self.error(tr!("Add Source Tag: no imagery shown")) };
        self.op(tr!("Add Source Tag"), |edit, selection| {
            if selection.is_empty() {
                return Err(tr!("nothing selected").into());
            }
            for &prim in selection {
                let source_value = match edit.dataset().tag(prim, "source") {
                    Some(old) if old.split(';').any(|part| part.trim() == imagery_name) => continue,
                    Some(old) => format!("{old};{imagery_name}"),
                    None => imagery_name.clone(),
                };
                edit.set_tag(prim, "source", Some(&source_value));
            }
            Ok(())
        });
    }

    pub fn tool_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader, ButtonKind};
        let Some(dialog_state) = &mut self.tool_dialog else { return };
        let (mut apply, mut close) = (false, false);
        let title = match dialog_state {
            ToolDialog::Coords { action, .. } => action.label().trim_end_matches('…').to_string(),
            ToolDialog::Terrace { .. } => tr!("Terrace a Building").to_string(),
            ToolDialog::Search { .. } => tr!("Search").to_string(),
            ToolDialog::JoinTags { .. } => tr!("Conflicts when combining primitives").to_string(),
        };
        let (_, close_clicked) = dialog::modal(ctx, "tool_dialog", 400.0, DialogHeader::new(&title), |ui| {
            let error = dialog::body(ui, |ui| {
                let mut error = None;
                match dialog_state {
                    ToolDialog::Coords { action, text } => {
                        dialog::hint(
                            ui,
                            match action {
                                Action::LatLonTool => tr!("One latitude longitude pair per point (one point: a node, several: a way; closed if the last point repeats the first)"),
                                _ => tr!("Latitude longitude, in decimal degrees"),
                            },
                        );
                        let multiline = *action == Action::LatLonTool;
                        let text_edit = if multiline { egui::TextEdit::multiline(text).desired_rows(5) } else { egui::TextEdit::singleline(text) };
                        let field = ui.add(text_edit.font(egui::TextStyle::Monospace).hint_text("43.61190 3.87720").desired_width(f32::INFINITY));
                        field.request_focus();
                        if let (Err(parse_error), false) = (parse_coords(text), text.trim().is_empty()) {
                            dialog::mark_invalid(ui, &field);
                            error = Some(parse_error);
                        }
                    }
                    ToolDialog::Terrace { parts, first, step, street } => {
                        let invalid_count = !parts.trim().is_empty() && !parts.trim().parse::<usize>().is_ok_and(|count| (2..=100).contains(&count));
                        egui::Grid::new("terrace").num_columns(2).min_col_width(130.0).spacing([10.0, 8.0]).show(ui, |ui| {
                            dialog::label(ui, tr!("Number of houses"));
                            let count_field = ui.add(egui::TextEdit::singleline(parts).hint_text("2").desired_width(64.0));
                            // first field only while nothing has the keyboard: the others must stay reachable
                            if ui.memory(|memory| memory.focused().is_none()) {
                                count_field.request_focus();
                            }
                            if invalid_count {
                                dialog::mark_invalid(ui, &count_field);
                            }
                            ui.end_row();
                            dialog::label(ui, tr!("First number"));
                            ui.add(egui::TextEdit::singleline(first).hint_text(tr!("none")).desired_width(64.0));
                            ui.end_row();
                            dialog::label(ui, tr!("Step"));
                            ui.add(egui::TextEdit::singleline(step).desired_width(64.0));
                            ui.end_row();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                dialog::label(ui, tr!("Street"));
                                ui.label(egui::RichText::new("addr:street").monospace().color(dialog::HINT));
                            });
                            ui.add(egui::TextEdit::singleline(street).desired_width(f32::INFINITY));
                            ui.end_row();
                        });
                        if invalid_count {
                            error = Some(tr!("Between 2 and 100 houses").to_string());
                        }
                    }
                    ToolDialog::JoinTags { decisions } => {
                        use osm::join_areas::TagChoice;
                        dialog::hint(ui, tr!("The joined areas have different values for these keys."));
                        egui::Grid::new("join_tags").num_columns(2).min_col_width(130.0).spacing([10.0, 6.0]).show(ui, |ui| {
                            for (i, decision) in decisions.iter_mut().enumerate() {
                                ui.label(egui::RichText::new(&decision.key).monospace().color(dialog::LABEL));
                                let joined_values = decision.values.join(";");
                                let shown = match &decision.choice {
                                    TagChoice::Undecided => egui::RichText::new(tr!("Choose a value")).italics(),
                                    TagChoice::Keep(value) => egui::RichText::new(value.as_str()),
                                    TagChoice::KeepAll => egui::RichText::new(joined_values.as_str()),
                                    TagChoice::Delete => egui::RichText::new(tr!("deleted")).italics(),
                                };
                                egui::ComboBox::from_id_salt(("join_tag", i)).selected_text(shown).width(220.0).show_ui(ui, |ui| {
                                    for value in decision.values.clone() {
                                        ui.selectable_value(&mut decision.choice, TagChoice::Keep(value.clone()), value);
                                    }
                                    if decision.values.len() > 1 {
                                        ui.selectable_value(&mut decision.choice, TagChoice::KeepAll, joined_values.as_str());
                                    }
                                    ui.selectable_value(&mut decision.choice, TagChoice::Delete, egui::RichText::new(tr!("deleted")).italics());
                                });
                                ui.end_row();
                            }
                        });
                        if decisions.iter().any(|decision| decision.choice == TagChoice::Undecided) {
                            error = Some(tr!("Please decide which values to keep").to_string());
                        }
                    }
                    ToolDialog::Search { query, mode } => {
                        let field = ui.add(egui::TextEdit::singleline(query).font(egui::TextStyle::Monospace).hint_text("highway=residential name:\"rue\"").desired_width(f32::INFINITY));
                        field.request_focus();
                        match osm::search::Query::parse(query) {
                            Err(parse_error) if !query.trim().is_empty() => {
                                dialog::mark_invalid(ui, &field);
                                error = Some(parse_error);
                            }
                            Err(_) => error = Some(String::new()),
                            Ok(_) => {}
                        }
                        dialog::hint(ui, tr!("key=value, key=*, key:text, type:way, id:123, new, modified, untagged, closed, words; -term (not), OR"));
                        egui::Grid::new("search_mode").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
                            for (i, (choice, label)) in [(SearchMode::Replace, tr!("replace selection")), (SearchMode::Add, tr!("add to selection")), (SearchMode::Remove, tr!("remove from selection")), (SearchMode::Within, tr!("find in selection"))].into_iter().enumerate() {
                                ui.radio_value(mode, choice, label);
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                    }
                }
                if let Some(error) = error.as_ref().filter(|error| !error.is_empty()) {
                    ui.add_space(4.0);
                    dialog::error_line(ui, error);
                }
                error
            });
            dialog::footer(ui, |ui| {
                close = dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape));
                apply = dialog::button(ui, tr!("Apply"), ButtonKind::Primary, error.is_none()).clicked() || (error.is_none() && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift));
            });
        });
        if close || close_clicked {
            self.tool_dialog = None;
            return;
        }
        if !apply {
            return;
        }
        match self.tool_dialog.take().unwrap() {
            ToolDialog::Coords { action, text } => {
                let Ok(points) = parse_coords(&text) else { return };
                match action {
                    Action::MoveNode => self.op(tr!("Move Node"), |edit, selection| match selection {
                        [Primitive::Node(node)] => {
                            edit.move_node(*node, points[0]);
                            Ok(())
                        }
                        _ => Err(tr!("select a single node").into()),
                    }),
                    _ => {
                        self.ensure_layer();
                        let name = if points.len() == 1 { tr!("Add Node") } else { tr!("Lat/Lon Tool") };
                        self.op_select_new(name, |edit, _| {
                            let mut node_ids: Vec<u32> = Vec::new();
                            let closed = points.len() > 3 && points.first() == points.last();
                            for point in &points[..points.len() - usize::from(closed)] {
                                node_ids.push(edit.add_node(*point, osm::Tags::default()));
                            }
                            if node_ids.len() > 1 {
                                if closed {
                                    node_ids.push(node_ids[0]);
                                }
                                edit.add_way(node_ids, osm::Tags::default());
                            }
                            Ok(())
                        });
                        if let Some(bbox) = osm::bbox(points.iter().copied()) {
                            self.view.center = [(bbox[0] + bbox[2]) / 2.0, (bbox[1] + bbox[3]) / 2.0];
                        }
                    }
                }
            }
            ToolDialog::Search { query, mode } => self.search(&query, mode),
            ToolDialog::JoinTags { decisions } => self.join_areas(&decisions),
            ToolDialog::Terrace { parts, first, step, street } => {
                let house_count = parts.trim().parse().unwrap_or(2);
                let numbering = first.trim().parse::<i64>().ok().map(|first_number| (first_number, step.trim().parse::<i64>().unwrap_or(1)));
                self.op(tr!("Split into Houses"), |edit, selection| tools::terrace(edit, selection, house_count, numbering, Some(street.as_str())));
            }
        }
    }

    /// Draw buildings: first click a corner, second the other end of the front, third sets the depth.
    pub fn building_mode(&mut self, response: &egui::Response) {
        if !response.clicked_by(egui::PointerButton::Primary) {
            return;
        }
        let Some(pointer) = response.interact_pointer_pos() else { return };
        let clicked_point = self.view.latlon_to_mercator(pointer);
        self.map.building.push(clicked_point);
        if self.building_circle {
            if let [first_side, opposite_side] = self.map.building[..] {
                self.map.building.clear();
                self.ensure_layer();
                self.op_select_new(tr!("Draw Building"), |edit, _| {
                    let diameter = [Primitive::Node(edit.add_node(first_side, osm::Tags::default())), Primitive::Node(edit.add_node(opposite_side, osm::Tags::default()))];
                    tools::create_circle(edit, &diameter)?;
                    let circle = edit.dataset().ways.len() as u32 - 1;
                    edit.set_tag(Primitive::Way(circle), "building", Some("yes"));
                    Ok(())
                });
            }
            return;
        }
        if self.map.building.len() < 3 {
            return;
        }
        let corners = tools::building_corners(self.map.building[0], self.map.building[1], self.map.building[2]);
        self.map.building.clear();
        self.ensure_layer();
        self.op_select_new(tr!("Draw Building"), |edit, _| {
            let node_ids: Vec<u32> = corners.iter().map(|&corner| edit.add_node(corner, osm::Tags::default())).collect();
            let tags = edit.intern_tags(&[("building".to_string(), "yes".to_string())]);
            edit.add_way(vec![node_ids[0], node_ids[1], node_ids[2], node_ids[3], node_ids[0]], tags);
            Ok(())
        });
    }

    /// Outline of the building being drawn, following the pointer.
    pub fn building_preview(&self, painter: &egui::Painter, hover: Option<Pos2>) {
        let (Some(hover_pos), false) = (hover, self.map.building.is_empty()) else { return };
        let stroke = Stroke::new(1.5_f32, crate::style::SEL);
        let pointer_mercator = self.view.latlon_to_mercator(hover_pos);
        let outline: Vec<Pos2> = match self.map.building[..] {
            [first_side] if self.building_circle => {
                let center = [(first_side[0] + pointer_mercator[0]) / 2.0, (first_side[1] + pointer_mercator[1]) / 2.0];
                let radius = (pointer_mercator[0] - center[0]).hypot(pointer_mercator[1] - center[1]);
                (0..=16)
                    .map(|k| {
                        let angle = k as f64 * std::f64::consts::TAU / 16.0;
                        self.view.to_screen([center[0] + radius * angle.cos(), center[1] + radius * angle.sin()])
                    })
                    .collect()
            }
            [first_corner] => vec![self.view.to_screen(first_corner), hover_pos],
            [first_corner, second_corner] => {
                let corners = tools::building_corners(first_corner, second_corner, pointer_mercator);
                let mut points: Vec<Pos2> = corners.iter().map(|&corner| self.view.to_screen(corner)).collect();
                points.push(points[0]);
                points
            }
            _ => return,
        };
        painter.add(egui::Shape::line(outline, stroke));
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
