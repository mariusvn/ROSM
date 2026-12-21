//! "3D Building" panel: the 3D tags of the selected buildings (port of the josm-3d-buildings TagEditor,
//! QuickInput, RoofPicker, Live and MapHints, kept to what is used daily).
//!
//! Every control previews before writing: hovering a roof, a pitch, a direction or a colour, or typing in a
//! field or the quick input, shows the result in the 3D view and on the map; a click or Enter writes it as
//! one undo step. Nothing is written by a preview.

use crate::app::App;
use crate::theme;
use b3d::mesher::{self, Hint};
use b3d::quick::{self, SHAPES};
use b3d::s3db::Roof;
use egui::{Color32, Key, Pos2, Rect, Sense, Stroke, TextEdit, Ui, Vec2};
use i18n::tr;
use osm::{DataSet, Primitive};

/// Tag changes: a None value removes the tag.
pub type Tags = Vec<(String, Option<String>)>;

#[derive(Default)]
pub struct Editor {
    pub quick: String,
    /// Give the quick input the keyboard on the next frame (Alt+Shift+B).
    pub focus_quick: bool,
    /// Field being typed in (its id), and its text.
    typed_field: Option<(&'static str, String)>,
    /// All 14 roof shapes shown, not only the common ones.
    show_all_shapes: bool,
    /// Height scale of the gauge (m), kept while dragging so the marks do not move under the pointer.
    gauge_scale_max: f64,
    /// Mark being dragged (0 base, 1 walls, 2 top) and its value under the pointer.
    gauge_drag: Option<(usize, f64)>,
    /// Compass and pitch dial values while the mouse button is down.
    compass_drag: Option<f64>,
    pitch_dial_drag: Option<f64>,
    /// Frame it was set in, buildings, tag changes.
    preview: Option<(u64, Vec<Primitive>, Tags)>,
    /// Number field written while typed in: its later keystrokes fold into the same undo step.
    live_field: Option<&'static str>,
    /// Tag sets written lately (quick input, appearance…), newest first, to apply again in one click.
    recent: Vec<Tags>,
    /// Inset of the setback storey, metres.
    setback_inset: f64,
}

/// Recent styles kept.
const RECENT_STYLES: usize = 6;

/// Keys "Match the neighbour" copies.
const NEIGHBOUR_KEYS: &[&str] = &["height", "building:levels", "roof:levels", "roof:shape", "roof:height"];

/// A structure tool asked for by the panel this frame.
enum StructureTool {
    ToPart,
    SplitIntoParts,
    SetbackStorey(f64),
}

/// The building sharing the most nodes with `building` (terraced houses, blocks).
fn neighbour_of(dataset: &DataSet, building: Primitive) -> Option<Primitive> {
    let Primitive::Way(way) = building else { return None };
    let mut counts: Vec<(u32, usize)> = Vec::new();
    for &node in &dataset.ways[way as usize].nodes {
        for other in dataset.parent_ways(node).into_iter().filter(|&other| other != way && mesher::is_candidate(dataset, Primitive::Way(other))) {
            match counts.iter_mut().find(|entry| entry.0 == other) {
                Some(entry) => entry.1 += 1,
                None => counts.push((other, 1)),
            }
        }
    }
    counts.into_iter().filter(|entry| entry.1 >= 2).max_by_key(|entry| entry.1).map(|entry| Primitive::Way(entry.0))
}

/// A recent style's label: its values, short.
fn style_label(tags: &Tags) -> String {
    tags.iter().filter_map(|(_, value)| value.clone()).collect::<Vec<_>>().join(" · ")
}

impl Editor {
    /// The preview, if the panel set one this frame or the previous one (a closed panel previews nothing).
    pub fn live(&self, frame: u64) -> Option<(&[Primitive], &[(String, Option<String>)])> {
        self.preview.as_ref().filter(|preview| frame <= preview.0 + 1).map(|preview| (&preview.1[..], &preview.2[..]))
    }
}

/// Buildings and parts the panel acts on: selected ones, or those that own a selected node.
pub fn targets(dataset: &DataSet, selection: &[Primitive]) -> Vec<Primitive> {
    let mut buildings: Vec<Primitive> = Vec::new();
    for &selected in selection {
        let found = match selected {
            _ if mesher::is_candidate(dataset, selected) => vec![selected],
            Primitive::Node(node) => dataset.parent_ways(node).into_iter().map(Primitive::Way).filter(|&way| mesher::is_candidate(dataset, way)).collect(),
            _ => vec![],
        };
        for building in found {
            if !buildings.contains(&building) {
                buildings.push(building);
            }
        }
        if buildings.len() >= 200 {
            break;
        }
    }
    buildings
}

/// The value all buildings share: Some(value or None when absent), None when they differ.
fn shared_tag_value<'a>(dataset: &'a DataSet, buildings: &[Primitive], key: &str) -> Option<Option<&'a str>> {
    let first = dataset.tag(buildings[0], key);
    buildings.iter().all(|&building| dataset.tag(building, key) == first).then_some(first)
}

fn single_tag(key: &str, value: Option<&str>) -> Tags {
    vec![(key.to_string(), value.map(str::to_string))]
}

/// A write requested by a control this frame; the `&'static str` is the undo step's name.
enum PendingWrite {
    /// The same changes on every building; the pitch (degrees) becomes roof:height per building.
    SameForAll(Tags, Option<f64>, &'static str),
    /// Changes computed per building.
    PerBuilding(Vec<(Primitive, Tags)>, &'static str),
    /// A number field typed in: written at each keystroke, folded into the previous write when `merge`.
    Typed(Tags, bool),
}

pub fn panel(app: &mut App, ui: &mut Ui) {
    let frame = ui.ctx().cumulative_frame_nr();
    let Some(layer_index) = app.active else { return crate::panels::message(ui, tr!("No layer")) };
    let dataset = &app.layers[layer_index].dataset;
    let buildings = targets(dataset, &app.layers[layer_index].selection);
    if buildings.is_empty() {
        app.editor3d.preview = None;
        return crate::panels::message(ui, tr!("Select a building or a building part (map or 3D)"));
    }
    let presets = &app.presets;
    let render_state = app.render_state.clone();
    let view3d = &mut app.view3d;
    let editor = &mut app.editor3d;
    let mut preview_tags: Option<Tags> = None;
    let mut pending: Option<PendingWrite> = None;
    let mut select_instead: Option<Vec<Primitive>> = None;
    let mut structure_tool: Option<StructureTool> = None;
    let mut pick_colour: Option<&'static str> = None;
    let (in_edit3d, edit3d_outline) = (app.edit3d.is_some(), crate::edit3d::outline_for(dataset, &app.layers[layer_index].selection));
    let mut enter_edit3d: Option<Primitive> = None;
    if editor.setback_inset == 0.0 {
        editor.setback_inset = 2.0;
    }
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        // what is selected, as a renderer sees it
        let summary = if buildings.len() == 1 {
            let description = crate::map::describe(dataset, presets, buildings[0]);
            match mesher::hint(dataset, buildings[0], None) {
                Some(hint) => format!("{description} · {} m ({}) · {}", quick::fmt(hint.top), i18n::translate(hint.source), shape_label(hint.shape)),
                None => description,
            }
        } else {
            tr!("{count} buildings or parts", count = buildings.len())
        };
        ui.label(egui::RichText::new(summary).color(theme::TEXT));
        // the outline is often hidden under its parts on the map: reach it from a part
        let mut outlines: Vec<Primitive> = Vec::new();
        for outline in buildings.iter().filter(|&&building| mesher::is_part(dataset, building)).filter_map(|&part| mesher::outline_of(dataset, part)) {
            if !outlines.contains(&outline) {
                outlines.push(outline);
            }
        }
        if !outlines.is_empty() && ui.button(tr!("Select building outline")).on_hover_text(tr!("Select the outline these building parts belong to")).clicked() {
            select_instead = Some(outlines);
        }
        if !in_edit3d {
            if let Some(outline) = edit3d_outline {
                if ui.button(tr!("Edit in 3D")).on_hover_text(tr!("Model the parts of this building in 3D, in the main view")).clicked() {
                    enter_edit3d = Some(outline);
                }
            }
        }

        // quick input
        let quick_response = ui.add(TextEdit::singleline(&mut editor.quick).desired_width(f32::INFINITY).hint_text(tr!("12m 4l gabled NE tiles · min3 r2.5 hipped slate")));
        if std::mem::take(&mut editor.focus_quick) {
            quick_response.request_focus();
        }
        let parsed = quick::parse(&editor.quick);
        if quick_response.lost_focus() && ui.input(|input| input.key_pressed(Key::Escape)) {
            editor.quick.clear();
        } else if quick_response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) && (!parsed.tags.is_empty() || parsed.angle.is_some()) {
            let tags = parsed.tags.iter().map(|(key, value)| (key.clone(), Some(value.clone()))).collect();
            pending = Some(PendingWrite::SameForAll(tags, parsed.angle, tr!("3D quick input")));
            editor.quick.clear();
        } else if !editor.quick.trim().is_empty() {
            let mut tags: Tags = parsed.tags.iter().map(|(key, value)| (key.clone(), Some(value.clone()))).collect();
            if let Some(pitch) = parsed.angle {
                tags.extend([("roof:angle".into(), Some(quick::fmt(pitch))), ("roof:height".into(), None)]);
            }
            preview_tags = Some(tags);
            let note = if parsed.unknown.is_empty() { tr!("Enter: apply · Esc: cancel").to_string() } else { tr!("Unknown: {words}", words = parsed.unknown.join(", ")) };
            ui.label(egui::RichText::new(note).size(11.0).color(if parsed.unknown.is_empty() { theme::WEAK } else { theme::ERROR }));
        }
        if !editor.recent.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(tr!("Recent")).size(11.0).color(theme::WEAK));
                for tags in editor.recent.clone() {
                    let response = ui.small_button(style_label(&tags)).on_hover_text(tags.iter().map(|(key, value)| format!("{key}={}", value.as_deref().unwrap_or("—"))).collect::<Vec<_>>().join("\n"));
                    if response.hovered() {
                        preview_tags = Some(tags.clone());
                    }
                    if response.clicked() {
                        pending = Some(PendingWrite::SameForAll(tags, None, tr!("3D recent style")));
                    }
                }
            });
        }

        // volume: the gauge shows what the preview would give
        section_title(ui, tr!("Volume"));
        let shown = mesher::hint(dataset, buildings[0], editor.live(frame).filter(|live| live.0.contains(&buildings[0])).map(|live| live.1));
        ui.horizontal(|ui| {
            height_gauge(ui, editor, shown.as_ref(), &mut preview_tags, &mut pending);
            ui.vertical(|ui| {
                for (label, key) in [(tr!("Height"), "height"), (tr!("Levels"), "building:levels"), (tr!("Base"), "min_height")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new(label).color(theme::WEAK)));
                        tag_field(ui, editor, dataset, &buildings, key, 46.0, &mut preview_tags, &mut pending);
                        if let Some(hint) = &shown {
                            // the height renderers will use, and where it comes from when it is not tagged
                            let note = match key {
                                "height" if hint.source != "height" => Some((format!("= {} m · {}", quick::fmt(hint.top), i18n::translate(hint.source)), hint.source == "default")),
                                "height" => Some((format!("= {} m", quick::fmt(hint.top)), false)),
                                "min_height" if shared_tag_value(dataset, &buildings, "min_height").flatten().is_none() => Some((format!("= {} m · {}", quick::fmt(hint.min_height), tr!("default")), false)),
                                _ => None,
                            };
                            if let Some((text, is_warning)) = note {
                                ui.label(egui::RichText::new(text).size(11.0).color(if is_warning { theme::WARN } else { theme::WEAK }));
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_space(56.0);
                    for (label, level_delta) in [(tr!("− level"), -1.0), (tr!("+ level"), 1.0)] {
                        if ui.small_button(label).on_hover_text(tr!("One level more or less (levels, and height when it is tagged)")).clicked() {
                            pending = Some(PendingWrite::PerBuilding(buildings.iter().map(|&building| (building, level_change(dataset, building, level_delta))).collect(), tr!("3D level")));
                        }
                    }
                });
            });
        });

        // roof
        section_title(ui, tr!("Roof"));
        let current_shape = shared_tag_value(dataset, &buildings, "roof:shape").map(|value| b3d::s3db::shape(value));
        roof_tiles(ui, editor, view3d, render_state.as_ref(), dataset, buildings[0], current_shape, &mut preview_tags, &mut pending);
        let pitched = shown.as_ref().is_some_and(|hint| hint.shape != Roof::Flat);
        if pitched {
            let hint = shown.as_ref().unwrap();
            let direction = shared_tag_value(dataset, &buildings, "roof:direction").flatten();
            let orientation = shared_tag_value(dataset, &buildings, "roof:orientation").flatten();
            section_title(ui, tr!("Direction"));
            ui.horizontal(|ui| {
                direction_compass(ui, editor, hint, &mut preview_tags, &mut pending);
                ui.vertical(|ui| {
                    let skillion = hint.shape == Roof::Skillion;
                    let state = match direction {
                        Some(tagged) => {
                            let degrees = b3d::s3db::direction(Some(tagged));
                            tr!("Slopes down to {direction} ({degrees}°)", direction = compass_point_name(degrees), degrees = quick::fmt(degrees))
                        }
                        None if orientation == Some("across") => tr!("Ridge across the long side").into(),
                        None if orientation == Some("along") => tr!("Ridge along the long side").into(),
                        None if skillion => tr!("roof:direction missing: slope guessed").into(),
                        None => tr!("Auto: ridge along the long side").into(),
                    };
                    ui.label(egui::RichText::new(state).color(if skillion && direction.is_none() { theme::WARN } else { theme::TEXT }));
                    ui.horizontal(|ui| {
                        // a lean-to has no ridge to lay along or across: only its direction counts
                        let orientation_choices: [(&str, &str, Tags, bool); 3] = [
                            (
                                tr!("Along"),
                                tr!("roof:orientation=along: ridge parallel to the long side"),
                                vec![("roof:orientation".into(), Some("along".into())), ("roof:direction".into(), None)],
                                direction.is_none() && orientation == Some("along"),
                            ),
                            (
                                tr!("Across"),
                                tr!("roof:orientation=across: ridge across the long side"),
                                vec![("roof:orientation".into(), Some("across".into())), ("roof:direction".into(), None)],
                                direction.is_none() && orientation == Some("across"),
                            ),
                            (
                                tr!("Auto"),
                                tr!("No roof:direction or roof:orientation: the ridge follows the long side"),
                                vec![("roof:orientation".into(), None), ("roof:direction".into(), None)],
                                direction.is_none() && orientation.is_none(),
                            ),
                        ];
                        for (label, tooltip, tags, selected) in orientation_choices {
                            if !skillion {
                                tag_chip(ui, label, selected, tooltip, tags, tr!("Roof orientation"), &mut preview_tags, &mut pending);
                            }
                        }
                        if skillion && direction.is_none() {
                            let response = ui.small_button(tr!("Write the guessed slope")).on_hover_text(tr!("A skillion roof always needs roof:direction"));
                            if response.hovered() {
                                preview_tags = guessed_slope(dataset, buildings[0], None).map(|degrees| single_tag("roof:direction", Some(&direction_tag_value(degrees))));
                            }
                            if response.clicked() {
                                let changes = buildings.iter().filter_map(|&building| guessed_slope(dataset, building, None).map(|degrees| (building, single_tag("roof:direction", Some(&direction_tag_value(degrees)))))).collect();
                                pending = Some(PendingWrite::PerBuilding(changes, tr!("Roof direction")));
                            }
                        }
                        // turning the slope around only means something once it has a direction (or for a lean-to)
                        let can_reverse = direction.is_some() || hint.shape == Roof::Skillion;
                        if ui.add_enabled(can_reverse, egui::Button::new(tr!("Reverse")).small()).on_hover_text(tr!("Reverse the slope (roof:direction + 180°)")).clicked() {
                            let changes = buildings.iter().filter_map(|&building| reversed_direction(dataset, building).map(|value| (building, vec![("roof:direction".to_string(), Some(value))]))).collect();
                            pending = Some(PendingWrite::PerBuilding(changes, tr!("Reverse roof slope")));
                        }
                    });
                    ui.label(egui::RichText::new(tr!("Compass: where the slope goes down · Shift: no snapping")).size(11.0).color(theme::WEAK));
                });
            });
            section_title(ui, tr!("Pitch and height"));
            ui.horizontal(|ui| {
                pitch_dial(ui, editor, hint.pitch, &mut preview_tags, &mut pending);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new(tr!("Pitch")).color(theme::WEAK)));
                        match text_field(ui, editor, "pitch", &quick::fmt((hint.pitch * 2.0).round() / 2.0), "", 46.0) {
                            FieldInput::Preview(text) => preview_tags = Some(vec![("roof:angle".into(), Some(text)), ("roof:height".into(), None)]),
                            FieldInput::Commit(text) => {
                                if let Ok(pitch) = text.replace(',', ".").parse::<f64>() {
                                    pending = Some(PendingWrite::SameForAll(vec![], Some(pitch.clamp(1.0, 85.0)), tr!("Roof pitch")));
                                }
                            }
                            FieldInput::None => {}
                        }
                        ui.label(egui::RichText::new("°").color(theme::WEAK));
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new(tr!("Height")).color(theme::WEAK)));
                        tag_field(ui, editor, dataset, &buildings, "roof:height", 46.0, &mut preview_tags, &mut pending);
                        ui.label(egui::RichText::new(format!("m · = {}", quick::fmt(hint.top - hint.wall_top))).size(11.0).color(theme::WEAK));
                    });
                });
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tr!("Common")).size(11.0).color(theme::WEAK));
                for (degrees, material) in [(15.0, tr!("sheet metal")), (30.0, tr!("tiles")), (45.0, tr!("slate"))] {
                    let response = ui.small_button(format!("{degrees}° {material}")).on_hover_text(tr!("{degrees}° pitch, written as roof:height on each building", degrees = degrees));
                    if response.hovered() {
                        preview_tags = Some(vec![("roof:angle".into(), Some(quick::fmt(degrees))), ("roof:height".into(), None)]);
                    }
                    if response.clicked() {
                        pending = Some(PendingWrite::SameForAll(vec![], Some(degrees), tr!("Roof pitch")));
                    }
                }
            });
        }

        section_title(ui, tr!("Appearance"));
        appearance_row(ui, dataset, &buildings, tr!("Walls"), "building:material", "building:colour", WALL_MATERIALS, WALL_COLOURS, &mut preview_tags, &mut pending, &mut pick_colour);
        appearance_row(ui, dataset, &buildings, tr!("Roof"), "roof:material", "roof:colour", ROOF_MATERIALS, ROOF_COLOURS, &mut preview_tags, &mut pending, &mut pick_colour);

        section_title(ui, tr!("Structure"));
        ui.horizontal_wrapped(|ui| {
            let neighbours: Vec<(Primitive, Primitive)> = buildings.iter().filter_map(|&building| neighbour_of(dataset, building).map(|neighbour| (building, neighbour))).collect();
            let response = ui.add_enabled(!neighbours.is_empty(), egui::Button::new(tr!("Match the neighbour")).small()).on_hover_text(tr!("Copy height, levels and roof shape from the building sharing a wall"));
            if response.clicked() {
                let changes = neighbours.iter().map(|&(building, neighbour)| (building, NEIGHBOUR_KEYS.iter().map(|&key| (key.to_string(), dataset.tag(neighbour, key).map(str::to_string))).collect())).collect();
                pending = Some(PendingWrite::PerBuilding(changes, tr!("Match the neighbour")));
            }
            if ui.small_button(tr!("To part")).on_hover_text(tr!("Add a building:part on the outline and move the roof and appearance to it")).clicked() {
                structure_tool = Some(StructureTool::ToPart);
            }
            if ui.small_button(tr!("Split into parts")).on_hover_text(tr!("Select the building and two of its nodes: two parts are cut between them")).clicked() {
                structure_tool = Some(StructureTool::SplitIntoParts);
            }
        });
        ui.horizontal(|ui| {
            if ui.small_button(tr!("Setback storey")).on_hover_text(tr!("A one-level part on top, its walls set back by the inset")).clicked() {
                structure_tool = Some(StructureTool::SetbackStorey(editor.setback_inset));
            }
            ui.add(egui::DragValue::new(&mut editor.setback_inset).range(0.2..=20.0).speed(0.1).max_decimals(1).suffix(" m"));
        });
    });
    if let Some(key) = pick_colour {
        app.colour_pick = Some(key);
        app.info(tr!("Click the imagery to take the colour of {key}", key = key));
    }
    if let Some(tool) = structure_tool {
        let mut new_part = None;
        match tool {
            StructureTool::ToPart => app.op(tr!("To part"), |edit, selection| osm::parts::outline_to_part(edit, selection).map(|part| new_part = Some(part))),
            StructureTool::SplitIntoParts => app.op(tr!("Split into parts"), |edit, selection| osm::parts::split_into_parts(edit, selection).map(|parts| new_part = Some(parts[0]))),
            StructureTool::SetbackStorey(inset) => app.op(tr!("Setback storey"), |edit, selection| osm::parts::setback_storey(edit, selection, inset).map(|part| new_part = Some(part))),
        }
        if let (Some(part), Some(layer)) = (new_part, app.layer_mut()) {
            layer.selection = vec![Primitive::Way(part)];
        }
        return;
    }
    if let Some(outlines) = select_instead {
        app.layers[layer_index].selection = outlines;
    }
    if let Some(outline) = enter_edit3d {
        crate::edit3d::enter(app, outline);
        return;
    }

    let editor = &mut app.editor3d;
    let new_preview = preview_tags.map(|tags| (frame, buildings.clone(), tags));
    let previous_preview = editor.preview.as_ref().filter(|preview| frame <= preview.0 + 1).map(|preview| (&preview.1, &preview.2));
    if new_preview.as_ref().map(|preview| (&preview.1, &preview.2)) != previous_preview {
        ui.ctx().request_repaint();
    }
    editor.preview = new_preview;
    if let Some(PendingWrite::SameForAll(tags, None, _)) = &pending {
        if tags.iter().any(|tag| tag.1.is_some()) {
            editor.recent.retain(|recent| recent != tags);
            editor.recent.insert(0, tags.clone());
            editor.recent.truncate(RECENT_STYLES);
        }
    }
    match pending {
        Some(PendingWrite::SameForAll(tags, pitch, undo_name)) => {
            let dataset = &app.layers[layer_index].dataset;
            let changes = buildings
                .iter()
                .map(|&building| {
                    let mut building_tags = tags.clone();
                    if let Some(pitch) = pitch {
                        if let Some(roof_height) = mesher::roof_height_for(dataset, building, Some(&tags), pitch) {
                            building_tags.retain(|tag| tag.0 != "roof:height" && tag.0 != "roof:angle");
                            building_tags.push(("roof:height".into(), Some(quick::fmt(roof_height))));
                            if dataset.tag(building, "roof:angle").is_some() {
                                building_tags.push(("roof:angle".into(), None));
                            }
                        }
                    }
                    (building, building_tags)
                })
                .collect();
            write_changes(app, layer_index, changes, undo_name);
        }
        Some(PendingWrite::PerBuilding(changes, undo_name)) => write_changes(app, layer_index, changes, undo_name),
        Some(PendingWrite::Typed(tags, merge)) => {
            let changes: Vec<(Primitive, Tags)> = buildings.iter().map(|&building| (building, tags.clone())).collect();
            let dataset = &app.layers[layer_index].dataset;
            let changes: Vec<(Primitive, Tags)> = changes
                .into_iter()
                .map(|(building, tags)| (building, tags.into_iter().filter(|tag| dataset.tag(building, &tag.0) != tag.1.as_deref()).collect::<Tags>()))
                .filter(|change| !change.1.is_empty())
                .collect();
            if !changes.is_empty() {
                app.editor3d.preview = None;
                let mut edit = app.layers[layer_index].dataset.edit();
                for (building, tags) in &changes {
                    for (key, value) in tags {
                        edit.set_tag(*building, key, value.as_deref());
                    }
                }
                edit.commit_with(tr!("3D tag"), merge);
            }
        }
        None => {}
    }
}

/// Writes the changes that change something, as one undo step.
fn write_changes(app: &mut App, layer_index: usize, changes: Vec<(Primitive, Tags)>, undo_name: &str) {
    let dataset = &app.layers[layer_index].dataset;
    let changes: Vec<(Primitive, Tags)> = changes.into_iter().map(|(building, tags)| (building, with_skillion_direction(dataset, building, tags))).collect();
    let changes: Vec<(Primitive, Tags)> = changes
        .into_iter()
        .map(|(building, tags)| (building, tags.into_iter().filter(|tag| dataset.tag(building, &tag.0) != tag.1.as_deref()).collect::<Tags>()))
        .filter(|change| !change.1.is_empty())
        .collect();
    if changes.is_empty() {
        return;
    }
    app.editor3d.preview = None;
    app.op(undo_name, |edit, _| {
        for (building, tags) in &changes {
            for (key, value) in tags {
                edit.set_tag(*building, key, value.as_deref());
            }
        }
        Ok(())
    });
}

/// One level more or less: building:levels, and height by 3 m when it is tagged.
fn level_change(dataset: &DataSet, building: Primitive, level_delta: f64) -> Tags {
    let mut tags = Tags::new();
    let levels = b3d::s3db::number(dataset.tag(building, "building:levels"));
    let height = b3d::s3db::length(dataset.tag(building, "height"));
    if !levels.is_nan() || height.is_nan() {
        let base_levels = if levels.is_nan() { b3d::s3db::DEFAULT_WALLS / b3d::s3db::LEVEL } else { levels };
        tags.push(("building:levels".into(), Some(quick::fmt((base_levels + level_delta).max(1.0)))));
    }
    if !height.is_nan() {
        tags.push(("height".into(), Some(quick::fmt((height + level_delta * b3d::s3db::LEVEL).max(b3d::s3db::LEVEL)))));
    }
    tags
}

fn section_title(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(title).font(theme::semibold(12.0)).color(theme::WEAK));
}

/// The roof shape's display name, translated.
pub fn shape_label(shape: Roof) -> &'static str {
    SHAPES.iter().find(|entry| entry.1 == shape).map_or("?", |entry| i18n::translate(entry.2))
}

enum FieldInput {
    None,
    Preview(String),
    Commit(String),
}

/// A text field remembered while typed in: previews while typing, commits on Enter or when left, Escape cancels.
fn text_field(ui: &mut Ui, editor: &mut Editor, id: &'static str, shown: &str, hint: &str, width: f32) -> FieldInput {
    let editing = editor.typed_field.as_ref().is_some_and(|field| field.0 == id);
    let mut text = if editing { editor.typed_field.take().unwrap().1 } else { shown.to_string() };
    let response = ui.add(TextEdit::singleline(&mut text).desired_width(width).hint_text(hint));
    let trimmed = text.trim().to_string();
    if !response.has_focus() && editor.live_field == Some(id) {
        editor.live_field = None;
    }
    if response.lost_focus() {
        if !ui.input(|input| input.key_pressed(Key::Escape)) && trimmed != shown {
            return FieldInput::Commit(trimmed);
        }
    } else if response.has_focus() {
        editor.typed_field = Some((id, text));
        if trimmed != shown {
            return FieldInput::Preview(trimmed);
        }
    }
    FieldInput::None
}

/// A text field for one tag; empty removes the tag.
#[allow(clippy::too_many_arguments)]
fn tag_field(ui: &mut Ui, editor: &mut Editor, dataset: &DataSet, buildings: &[Primitive], key: &'static str, width: f32, preview_tags: &mut Option<Tags>, pending: &mut Option<PendingWrite>) {
    let shared_value = shared_tag_value(dataset, buildings, key);
    let shown = shared_value.flatten().unwrap_or("").to_string();
    // "≠": the buildings have different values
    let input = text_field(ui, editor, key, &shown, if shared_value.is_none() { "≠" } else { "" }, width);
    let tag_value = |text: String| (!text.is_empty()).then_some(text);
    match input {
        // a number (or nothing, which removes the tag) is written as it is typed; "12." waits for the next digit
        FieldInput::Preview(text) if text.is_empty() || text.parse::<f64>().is_ok_and(f64::is_finite) => {
            let merge = editor.live_field == Some(key);
            editor.live_field = Some(key);
            *pending = Some(PendingWrite::Typed(vec![(key.to_string(), tag_value(text))], merge));
        }
        FieldInput::Preview(text) => *preview_tags = Some(vec![(key.to_string(), tag_value(text))]),
        FieldInput::Commit(text) => *pending = Some(PendingWrite::SameForAll(vec![(key.to_string(), tag_value(text))], None, tr!("3D tag"))),
        FieldInput::None => {}
    }
}

/// A lean-to always needs roof:direction (renderers only guess it): when the change leaves one without, the
/// slope renderers would guess is written with it.
fn with_skillion_direction(dataset: &DataSet, building: Primitive, mut tags: Tags) -> Tags {
    let value_after_change = |key: &str| match tags.iter().find(|tag| tag.0 == key) {
        Some(tag) => tag.1.clone(),
        None => dataset.tag(building, key).map(str::to_string),
    };
    let becomes_skillion = value_after_change("roof:shape").as_deref().is_some_and(|shape| b3d::s3db::shape(Some(shape)) == Roof::Skillion);
    if becomes_skillion && value_after_change("roof:direction").is_none() {
        if let Some(degrees) = guessed_slope(dataset, building, Some(&tags)) {
            tags.retain(|tag| tag.0 != "roof:orientation");
            tags.push(("roof:direction".into(), Some(direction_tag_value(degrees))));
        }
    }
    tags
}

/// Where a lean-to without roof:direction slopes down, in degrees: across the long side (renderers' default).
fn guessed_slope(dataset: &DataSet, building: Primitive, overrides: mesher::Over) -> Option<f64> {
    let hint = mesher::hint(dataset, building, overrides)?;
    Some((-hint.frame[3]).atan2(hint.frame[2]).to_degrees().rem_euclid(360.0))
}

/// roof:direction turned around: the tagged one, or for a lean-to without one, the slope it has.
fn reversed_direction(dataset: &DataSet, building: Primitive) -> Option<String> {
    let tagged = b3d::s3db::direction(dataset.tag(building, "roof:direction"));
    let degrees = if tagged.is_nan() { guessed_slope(dataset, building, None)? } else { tagged };
    Some(direction_tag_value(degrees + 180.0))
}

/// A bearing as OSM likes it: a compass point when it is one, else degrees.
fn direction_tag_value(degrees: f64) -> String {
    let degrees = degrees.rem_euclid(360.0);
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let octant = (degrees / 45.0).round();
    if (degrees - octant * 45.0).abs() < 0.05 { POINTS[octant as usize % 8].to_string() } else { quick::fmt((degrees * 10.0).round() / 10.0) }
}

/// The nearest of the 16 compass points, translated (French writes O for west).
fn compass_point_name(degrees: f64) -> &'static str {
    const POINTS: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
    i18n::translate(POINTS[((degrees.rem_euclid(360.0) / 22.5).round() as usize) % 16])
}

/// A small toggle: hover previews its tags, click writes them.
#[allow(clippy::too_many_arguments)]
fn tag_chip(ui: &mut Ui, label: &str, selected: bool, tooltip: &str, tags: Tags, undo_name: &'static str, preview_tags: &mut Option<Tags>, pending: &mut Option<PendingWrite>) {
    let response = ui.selectable_label(selected, label).on_hover_text(tooltip);
    if response.hovered() {
        *preview_tags = Some(tags.clone());
    }
    if response.clicked() {
        *pending = Some(PendingWrite::SameForAll(tags, None, undo_name));
    }
}

/// (English label, shown with `i18n::translate`; tag value).
const WALL_MATERIALS: &[(&str, &str)] = &[("brick", "brick"), ("stone", "stone"), ("concrete", "concrete"), ("plaster", "plaster"), ("glass", "glass"), ("wood", "wood"), ("metal", "metal")];
const ROOF_MATERIALS: &[(&str, &str)] = &[
    ("tiles", "roof_tiles"),
    ("slate", "slate"),
    ("sheet metal", "metal"),
    ("copper", "copper"),
    ("concrete", "concrete"),
    ("tar paper", "tar_paper"),
    ("grass", "grass"),
    ("thatch", "thatch"),
];
const WALL_COLOURS: &[u32] = &[0xF2EFE6, 0xE6DFD2, 0xF1E3C6, 0xD9C7A7, 0xC9A27E, 0xB9654A, 0x9E9E9E, 0x6B6B6B];
const ROOF_COLOURS: &[u32] = &[0xC8643B, 0xA0522D, 0x5E6570, 0x808080, 0x3A3A3A, 0x9AA2AA, 0x6EBE9F, 0x469536];

/// Material chips and colour swatches of the walls or the roof.
#[allow(clippy::too_many_arguments)]
fn appearance_row(
    ui: &mut Ui,
    dataset: &DataSet,
    buildings: &[Primitive],
    title: &str,
    material_key: &str,
    colour_key: &'static str,
    materials: &[(&'static str, &str)],
    colours: &[u32],
    preview_tags: &mut Option<Tags>,
    pending: &mut Option<PendingWrite>,
    pick_colour: &mut Option<&'static str>,
) {
    let undo_name = if material_key == "building:material" { tr!("Wall appearance") } else { tr!("Roof appearance") };
    let shared_material = shared_tag_value(dataset, buildings, material_key).flatten();
    let shared_colour = shared_tag_value(dataset, buildings, colour_key).flatten();
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(title).color(theme::WEAK));
        for &(label, value) in materials {
            // a material replaces the colour, which would hide it
            let tags = vec![(material_key.into(), Some(value.into())), (colour_key.into(), None)];
            tag_chip(ui, i18n::translate(label), shared_material == Some(value), &format!("{material_key}={value}"), tags, undo_name, preview_tags, pending);
        }
    });
    ui.horizontal(|ui| {
        for &colour in colours {
            let hex = format!("#{colour:06x}");
            let selected = shared_colour.is_some_and(|tagged| tagged.eq_ignore_ascii_case(&hex));
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
            ui.painter().rect_filled(rect.shrink(1.0), 3.0, Color32::from_rgb((colour >> 16) as u8, (colour >> 8) as u8, colour as u8));
            if selected || response.hovered() {
                ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.5_f32, if selected { theme::ACCENT } else { theme::TEXT }), egui::StrokeKind::Inside);
            }
            let response = response.on_hover_text(format!("{colour_key}={hex}"));
            if response.hovered() {
                *preview_tags = Some(single_tag(colour_key, Some(&hex)));
            }
            if response.clicked() {
                *pending = Some(PendingWrite::SameForAll(single_tag(colour_key, Some(&hex)), None, undo_name));
            }
        }
        if crate::icons::button(ui, 18.0, crate::icons::icon!("paint-style"), &tr!("Take {key} from the imagery: click a point of the map", key = colour_key), true, false).clicked() {
            *pick_colour = Some(colour_key);
        }
        let has_look = shared_material.is_some() || shared_colour.is_some();
        if has_look && ui.small_button("×").on_hover_text(tr!("Remove {material_key} and {colour_key}", material_key = material_key, colour_key = colour_key)).clicked() {
            *pending = Some(PendingWrite::SameForAll(vec![(material_key.into(), None), (colour_key.into(), None)], None, undo_name));
        }
    });
}

/// Indices into SHAPES in display order: the common shapes first, the others behind "+ N shapes".
const SHAPE_DISPLAY_ORDER: [usize; 14] = [0, 2, 3, 4, 1, 8, 9, 7, 11, 6, 5, 10, 12, 13];
const COMMON_SHAPE_COUNT: usize = 9;

/// Every roof shape rendered on the first selected building; hover previews it in 3D, click writes it.
#[allow(clippy::too_many_arguments)]
fn roof_tiles(
    ui: &mut Ui,
    editor: &mut Editor,
    view3d: &mut crate::view3d::View3d,
    render_state: Option<&egui_wgpu::RenderState>,
    dataset: &DataSet,
    building: Primitive,
    current_shape: Option<Roof>,
    preview_tags: &mut Option<Tags>,
    pending: &mut Option<PendingWrite>,
) {
    let columns = 3usize;
    let tile_width = ((ui.available_width() - 4.0 * (columns as f32 - 1.0)) / columns as f32).floor();
    let tile_height = (tile_width * 0.62).round() + 16.0;
    let pixels_per_point = ui.ctx().pixels_per_point();
    let picture_size = Vec2::new(tile_width - 6.0, tile_height - 20.0);
    let picture_pixels = [(picture_size.x * pixels_per_point).round().max(1.0) as u32, (picture_size.y * pixels_per_point).round().max(1.0) as u32];
    let thumbnail_key = {
        use std::hash::{Hash, Hasher};
        let mut hasher = ahash::AHasher::default();
        (building, dataset.generation).hash(&mut hasher);
        hasher.finish()
    };
    let texture_ids = render_state
        .map(|render_state| view3d.thumbnails(render_state, thumbnail_key, picture_pixels, || SHAPE_DISPLAY_ORDER.iter().map(|&i| roof_thumbnail_mesh(dataset, building, SHAPES[i].0)).collect()))
        .unwrap_or_default();
    let current_is_uncommon = current_shape.is_some_and(|current| SHAPE_DISPLAY_ORDER[COMMON_SHAPE_COUNT..].iter().any(|&i| SHAPES[i].1 == current));
    let tile_count = if editor.show_all_shapes || current_is_uncommon { SHAPE_DISPLAY_ORDER.len() } else { COMMON_SHAPE_COUNT };
    for row in 0..tile_count.div_ceil(columns) {
        ui.horizontal(|ui| {
            for k in row * columns..((row + 1) * columns).min(tile_count) {
                let (shape_value, shape, label) = SHAPES[SHAPE_DISPLAY_ORDER[k]];
                let (rect, response) = ui.allocate_exact_size(Vec2::new(tile_width, tile_height), Sense::click());
                let selected = current_shape == Some(shape);
                let background = if response.hovered() { theme::HOVER } else { theme::FIELD };
                ui.painter().rect(rect, 3.0, background, Stroke::new(if selected { 1.5 } else { 1.0_f32 }, if selected { theme::ACCENT } else { theme::BORDER }), egui::StrokeKind::Inside);
                if let Some(&texture_id) = texture_ids.get(k) {
                    let picture_rect = Rect::from_min_size(rect.min + Vec2::new(3.0, 3.0), picture_size);
                    ui.painter().image(texture_id, picture_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                let label_color = if selected { theme::SEL_TEXT } else { theme::TEXT };
                ui.painter().text(Pos2::new(rect.center().x, rect.max.y - 9.0), egui::Align2::CENTER_CENTER, i18n::translate(label), egui::FontId::proportional(11.0), label_color);
                let response = response.on_hover_text(format!("roof:shape={shape_value}"));
                if response.hovered() {
                    *preview_tags = Some(single_tag("roof:shape", Some(shape_value)));
                }
                if response.clicked() {
                    *pending = Some(PendingWrite::SameForAll(single_tag("roof:shape", Some(shape_value)), None, tr!("Roof shape")));
                }
            }
        });
    }
    if tile_count == COMMON_SHAPE_COUNT || editor.show_all_shapes {
        let label = if editor.show_all_shapes { tr!("Fewer shapes").to_string() } else { tr!("+ {count} shapes", count = SHAPE_DISPLAY_ORDER.len() - COMMON_SHAPE_COUNT) };
        if ui.small_button(label).clicked() {
            editor.show_all_shapes = !editor.show_all_shapes;
        }
    }
}

/// The building with this roof shape at the shape's own default height (with the building's roof:height they
/// would all look alike).
fn roof_thumbnail_mesh(dataset: &DataSet, building: Primitive, shape: &str) -> b3d::Mesh {
    let mut mesh = b3d::Mesh::default();
    let overrides: Tags = vec![("roof:shape".into(), Some(shape.into())), ("roof:height".into(), None), ("roof:angle".into(), None), ("roof:levels".into(), None)];
    if let Some(local) = mesher::local_for(dataset, building) {
        mesher::build(dataset, building, false, Some(&overrides), &local, &mut mesh);
    }
    mesh
}

// ---------- interactive widgets (from the josm-3d-buildings Widgets) ----------

const WALL_FILL: Color32 = Color32::from_rgb(0xE6, 0xDF, 0xD2);

/// Pointer position while the widget is pressed or just released.
fn pressed_position(response: &egui::Response) -> Option<Pos2> {
    if response.is_pointer_button_down_on() || response.drag_stopped() || response.clicked() { response.interact_pointer_pos() } else { None }
}

/// Vertical scale of the building: ground, base, top of the walls, top of the roof. The three marks can be
/// dragged (snap 0.5 m, Shift 0.1 m): base → min_height, walls → roof:height under the same top, top → height.
fn height_gauge(ui: &mut Ui, editor: &mut Editor, hint: Option<&Hint>, preview_tags: &mut Option<Tags>, pending: &mut Option<PendingWrite>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(70.0, 124.0), Sense::click_and_drag());
    let Some(hint) = hint else { return };
    let painter = ui.painter_at(rect);
    let (min_height, wall_top, top) = (hint.min_height, hint.wall_top, hint.top);
    if editor.gauge_drag.is_none() {
        editor.gauge_scale_max = ((top * 1.25 / 5.0).ceil() * 5.0).max(6.0);
    }
    let points_per_metre = (rect.height() - 22.0) as f64 / editor.gauge_scale_max;
    let ground_y = rect.bottom() - 10.0;
    let screen_y = |metres: f64| ground_y - (metres * points_per_metre) as f32;
    let mut marks = [min_height, wall_top, top];
    let shift = ui.input(|input| input.modifiers.shift);
    if response.drag_started() {
        // where the button went down: by now the pointer may be far from the mark
        if let Some(press_origin) = ui.input(|input| input.pointer.press_origin()) {
            let distance_to_mark = |i: usize| (screen_y(marks[i]) - press_origin.y).abs();
            editor.gauge_drag = [2usize, 1, 0].into_iter().filter(|&i| distance_to_mark(i) < 8.0).min_by(|&a, &b| distance_to_mark(a).total_cmp(&distance_to_mark(b))).map(|i| (i, marks[i]));
        }
    }
    if let (Some((mark, _)), Some(pointer)) = (editor.gauge_drag, pressed_position(&response)) {
        let step = if shift { 0.1 } else { 0.5 };
        let metres = (((ground_y - pointer.y) as f64 / points_per_metre).max(0.0) / step).round() * step;
        let metres = match mark {
            0 => metres.min(wall_top - 0.5).max(0.0),
            1 => metres.clamp(min_height + 0.5, top),
            _ => metres.max(min_height + 0.5),
        };
        marks[mark] = metres;
        let tags: Tags = match mark {
            0 => single_tag("min_height", Some(&quick::fmt(metres))),
            // the walls move, the top stays: the roof takes the difference
            1 => vec![("roof:height".into(), Some(quick::fmt(top - metres))), ("height".into(), Some(quick::fmt(top))), ("roof:angle".into(), None), ("roof:levels".into(), None)],
            _ => single_tag("height", Some(&quick::fmt(metres))),
        };
        if response.drag_stopped() {
            *pending = Some(PendingWrite::SameForAll(tags, None, tr!("3D heights")));
            editor.gauge_drag = None;
        } else {
            *preview_tags = Some(tags);
            editor.gauge_drag = Some((mark, metres));
        }
    } else if !response.is_pointer_button_down_on() {
        editor.gauge_drag = None;
    }
    let [min_height, wall_top, top] = marks;
    painter.line_segment([Pos2::new(rect.left() + 2.0, screen_y(0.0)), Pos2::new(rect.right() - 2.0, screen_y(0.0))], Stroke::new(1.0_f32, theme::WEAK));
    let (building_left, building_right) = (rect.left() + 6.0, rect.left() + 32.0);
    painter.rect(Rect::from_min_max(Pos2::new(building_left, screen_y(wall_top)), Pos2::new(building_right, screen_y(min_height))), 0.0, WALL_FILL, Stroke::new(1.0_f32, Color32::from_gray(60)), egui::StrokeKind::Inside);
    if top > wall_top + 0.05 {
        let roof = vec![Pos2::new(building_left, screen_y(wall_top)), Pos2::new(building_right, screen_y(wall_top)), Pos2::new((building_left + building_right) / 2.0, screen_y(top))];
        painter.add(egui::Shape::convex_polygon(roof, RIDGE, Stroke::NONE));
    }
    let mut previous_label_y = f32::MAX;
    let hover = response.hover_pos();
    for (mark, metres) in [min_height, wall_top, top].into_iter().enumerate() {
        if mark == 1 && (wall_top - top).abs() < 0.05 {
            continue;
        }
        let mark_y = screen_y(metres);
        let highlighted = editor.gauge_drag.is_some_and(|drag| drag.0 == mark) || hover.is_some_and(|pointer| (pointer.y - mark_y).abs() < 8.0);
        let color = if highlighted { theme::ACCENT } else { theme::TEXT };
        let handle = vec![Pos2::new(building_right + 2.0, mark_y), Pos2::new(building_right + 8.0, mark_y - 4.0), Pos2::new(building_right + 8.0, mark_y + 4.0)];
        painter.add(egui::Shape::convex_polygon(handle, color, Stroke::NONE));
        // labels never overlap
        let label_y = mark_y.min(previous_label_y - 11.0);
        previous_label_y = label_y;
        painter.text(Pos2::new(building_right + 10.0, label_y), egui::Align2::LEFT_CENTER, quick::fmt(metres), egui::FontId::proportional(11.0), color);
    }
    if hover.is_some_and(|pointer| [min_height, wall_top, top].iter().any(|&metres| (pointer.y - screen_y(metres)).abs() < 8.0)) || editor.gauge_drag.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    response.on_hover_text(tr!("Drag the marks: base (min_height), top of the walls, top of the roof · Shift: by the decimetre"));
}

/// roof:direction picker: click or drag; snaps square to the walls (else to 22.5°), Shift is free. Without a
/// direction it shows what renderers will do: the ridge line and the two slopes.
fn direction_compass(ui: &mut Ui, editor: &mut Editor, hint: &Hint, preview_tags: &mut Option<Tags>, pending: &mut Option<PendingWrite>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = rect.width() / 2.0 - 3.0;
    painter.circle(center, radius, theme::FIELD, Stroke::new(1.0_f32, if response.hovered() { theme::HOVER_BORDER } else { theme::BORDER }));
    painter.text(center - Vec2::new(0.0, radius - 7.0), egui::Align2::CENTER_CENTER, "N", egui::FontId::proportional(10.0), theme::WEAK);
    // point at a bearing (degrees clockwise from north) and a fraction of the radius
    let point_at = |bearing: f64, fraction: f32| {
        let radians = bearing.to_radians();
        center + Vec2::new(radians.sin() as f32, -(radians.cos() as f32)) * radius * fraction
    };
    let mut snap_bearings: Vec<f64> = Vec::new();
    for &wall_bearing in &hint.walls {
        for perpendicular in [wall_bearing + 90.0, wall_bearing - 90.0] {
            let perpendicular = perpendicular.rem_euclid(360.0);
            if !snap_bearings.iter().any(|&existing| angle_difference(existing, perpendicular).abs() < 3.0) {
                snap_bearings.push(perpendicular);
            }
        }
    }
    for &bearing in &snap_bearings {
        painter.line_segment([point_at(bearing, 0.78), point_at(bearing, 1.0)], Stroke::new(1.5_f32, theme::ACCENT));
    }
    if let Some(pointer) = pressed_position(&response) {
        let mut bearing = ((pointer.x - center.x) as f64).atan2((center.y - pointer.y) as f64).to_degrees().rem_euclid(360.0);
        if !ui.input(|input| input.modifiers.shift) {
            let nearest_snap = snap_bearings.iter().copied().min_by(|a, b| angle_difference(*a, bearing).abs().total_cmp(&angle_difference(*b, bearing).abs()));
            match nearest_snap.filter(|snap| angle_difference(*snap, bearing).abs() < 10.0) {
                Some(snap) => bearing = snap,
                None => bearing = ((bearing / 22.5).round() * 22.5).rem_euclid(360.0),
            }
        }
        let tags = vec![("roof:direction".into(), Some(direction_tag_value(bearing))), ("roof:orientation".into(), None)];
        if response.clicked() || response.drag_stopped() {
            *pending = Some(PendingWrite::SameForAll(tags, None, tr!("Roof direction")));
            editor.compass_drag = None;
        } else {
            *preview_tags = Some(tags);
            editor.compass_drag = Some(bearing);
        }
    } else {
        editor.compass_drag = None;
    }
    let shown_bearing = editor.compass_drag.unwrap_or(hint.direction);
    if !shown_bearing.is_nan() {
        let tip = point_at(shown_bearing, 0.8);
        painter.line_segment([center, tip], Stroke::new(2.2_f32, RIDGE));
        let angle = (tip - center).angle();
        painter.add(egui::Shape::convex_polygon(vec![tip + Vec2::angled(angle) * 3.0, tip - Vec2::angled(angle - 0.5) * 7.0, tip - Vec2::angled(angle + 0.5) * 7.0], RIDGE, Stroke::NONE));
    } else {
        // auto: the ridge along u, the slopes falling away on both sides (one side for a lean-to)
        let ridge_bearing = hint.frame[2].atan2(hint.frame[3]).to_degrees();
        let faint = Color32::from_rgba_unmultiplied(0xC8, 0x64, 0x3B, 150);
        if hint.shape != Roof::Skillion {
            painter.line_segment([point_at(ridge_bearing, 0.55), point_at(ridge_bearing + 180.0, 0.55)], Stroke::new(2.0_f32, faint));
        }
        let slope_sides: &[f64] = if hint.shape == Roof::Skillion { &[-90.0] } else { &[90.0, -90.0] };
        for &side in slope_sides {
            let (from, to) = (point_at(ridge_bearing + side, 0.15), point_at(ridge_bearing + side, 0.62));
            painter.line_segment([from, to], Stroke::new(1.5_f32, faint));
            let angle = (to - from).angle();
            painter.add(egui::Shape::convex_polygon(vec![to, to - Vec2::angled(angle - 0.5) * 5.0, to - Vec2::angled(angle + 0.5) * 5.0], faint, Stroke::NONE));
        }
    }
    response.on_hover_text(tr!("roof:direction: where the slope goes down. Click or drag; snaps square to the walls (Shift: free)"));
}

/// Signed difference a − b in degrees, in -180..180.
fn angle_difference(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}

/// Quarter protractor: the roof profile over the arc; drag the slope (snap 5°, Shift free).
fn pitch_dial(ui: &mut Ui, editor: &mut Editor, pitch: f64, preview_tags: &mut Option<Tags>, pending: &mut Option<PendingWrite>) {
    const MAX_PITCH: f64 = 75.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(104.0, 74.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let origin = Pos2::new(rect.left() + 8.0, rect.bottom() - 8.0);
    let radius = (rect.width() - 22.0).min(rect.height() - 14.0);
    let point_at = |degrees: f64, fraction: f32| {
        let radians = degrees.to_radians();
        origin + Vec2::new(radians.cos() as f32, -(radians.sin() as f32)) * radius * fraction
    };
    let mut fan = vec![origin];
    fan.extend((0..=15).map(|i| point_at(MAX_PITCH * i as f64 / 15.0, 1.0)));
    painter.add(egui::Shape::convex_polygon(fan, theme::FIELD, Stroke::new(1.0_f32, if response.hovered() { theme::HOVER_BORDER } else { theme::BORDER })));
    for tick in (0..=75).step_by(15) {
        painter.line_segment([point_at(tick as f64, 0.88), point_at(tick as f64, 1.0)], Stroke::new(1.0_f32, theme::WEAK));
        if tick % 30 == 0 {
            painter.text(point_at(tick as f64, 1.12), egui::Align2::CENTER_CENTER, format!("{tick}°"), egui::FontId::proportional(9.5), theme::WEAK);
        }
    }
    if let Some(pointer) = pressed_position(&response) {
        let mut degrees = ((origin.y - pointer.y) as f64).atan2((pointer.x - origin.x) as f64).to_degrees().clamp(1.0, MAX_PITCH);
        degrees = if ui.input(|input| input.modifiers.shift) { (degrees * 10.0).round() / 10.0 } else { ((degrees / 5.0).round() * 5.0).max(5.0) };
        if response.clicked() || response.drag_stopped() {
            *pending = Some(PendingWrite::SameForAll(vec![], Some(degrees), tr!("Roof pitch")));
            editor.pitch_dial_drag = None;
        } else {
            *preview_tags = Some(vec![("roof:angle".into(), Some(quick::fmt(degrees))), ("roof:height".into(), None)]);
            editor.pitch_dial_drag = Some(degrees);
        }
    } else {
        editor.pitch_dial_drag = None;
    }
    let shown_pitch = editor.pitch_dial_drag.unwrap_or(pitch);
    let tip = point_at(shown_pitch, 0.8);
    painter.add(egui::Shape::convex_polygon(vec![origin, tip, Pos2::new(tip.x, origin.y)], WALL_FILL, Stroke::NONE));
    painter.line_segment([origin, tip], Stroke::new(if editor.pitch_dial_drag.is_some() { 3.5 } else { 3.0_f32 }, RIDGE));
    painter.line_segment([origin, Pos2::new(origin.x + radius, origin.y)], Stroke::new(1.0_f32, theme::TEXT));
    let value_color = if editor.pitch_dial_drag.is_some() { theme::ACCENT } else { theme::TEXT };
    painter.text(rect.right_top() + Vec2::new(-2.0, 2.0), egui::Align2::RIGHT_TOP, format!("{}°", quick::fmt(shown_pitch.round())), theme::semibold(12.0), value_color);
    response.on_hover_text(tr!("Roof pitch: drag (5° steps, Shift: free), written as roof:height on each building"));
}

// ---------- 2D hints ----------

const RIDGE: Color32 = Color32::from_rgb(0xC8, 0x64, 0x3B);

/// On the map, for the selected buildings: ridge line, hips, slope arrow and "15 m · Gabled", so the roof
/// can be checked while drawing in 2D.
pub fn hints(app: &App, painter: &egui::Painter) {
    let Some(layer) = app.layer() else { return };
    let dataset = &layer.dataset;
    let live = app.editor3d.live(painter.ctx().cumulative_frame_nr());
    let view = &app.view;
    for building in targets(dataset, &layer.selection).into_iter().take(12) {
        if mesher::hidden(dataset, building, app.view3d.any_part_hides_outline()) {
            continue;
        }
        let overrides = live.filter(|live| live.0.contains(&building)).map(|live| live.1);
        let Some(hint) = mesher::hint(dataset, building, overrides) else { continue };
        let to_screen = |x: f64, y: f64| view.to_screen(hint.local.merc([x, y]));
        // roof frame in local metres: centre, ridge unit vector u, half length along u and half width across
        let [center_x, center_y, ridge_x, ridge_y, half_length, half_width] = hint.frame;
        let shape = hint.shape;
        if shape == Roof::Skillion || (!hint.direction.is_nan() && shape != Roof::Flat) {
            // slope arrow, pointing downhill
            let bearing = if hint.direction.is_nan() { (-ridge_y).atan2(ridge_x).to_degrees() } else { hint.direction };
            let (east, north, arrow_half_length) = (bearing.to_radians().sin(), bearing.to_radians().cos(), half_length.min(half_width) * 0.8);
            slope_arrow(painter, to_screen(center_x - east * arrow_half_length, center_y - north * arrow_half_length), to_screen(center_x + east * arrow_half_length, center_y + north * arrow_half_length));
        }
        let has_apex = matches!(shape, Roof::Pyramidal | Roof::Dome | Roof::Onion | Roof::Cone);
        let centroid = b3d::roofs::centroid(&hint.outer);
        if !matches!(shape, Roof::Flat | Roof::Skillion) && !has_apex {
            let ridge_half_length = if matches!(shape, Roof::Hipped | Roof::Mansard) { (half_length - half_width).max(0.0) } else { half_length };
            let ridge_start = [center_x - ridge_x * ridge_half_length, center_y - ridge_y * ridge_half_length];
            let ridge_end = [center_x + ridge_x * ridge_half_length, center_y + ridge_y * ridge_half_length];
            let (ridge_start_screen, ridge_end_screen) = (to_screen(ridge_start[0], ridge_start[1]), to_screen(ridge_end[0], ridge_end[1]));
            // a roof turned by roof:direction has its frame askew to the walls: keep the ridge inside
            for (from, to) in segment_parts_inside(&hint.outer, ridge_start, ridge_end) {
                painter.line_segment([to_screen(from[0], from[1]), to_screen(to[0], to[1])], Stroke::new(2.2_f32, RIDGE));
            }
            if matches!(shape, Roof::Hipped | Roof::Mansard) {
                for corner in &hint.outer {
                    let along_ridge = (corner[0] - center_x) * ridge_x + (corner[1] - center_y) * ridge_y;
                    let corner_screen = to_screen(corner[0], corner[1]);
                    let ridge_end_nearby = if along_ridge < 0.0 { ridge_start_screen } else { ridge_end_screen };
                    if corner_screen.distance(ridge_end_nearby) < 400.0 {
                        painter.add(egui::Shape::dashed_line(&[corner_screen, ridge_end_nearby], Stroke::new(1.2_f32, RIDGE), 4.0, 3.0));
                    }
                }
            }
        } else if has_apex {
            painter.circle_filled(to_screen(centroid[0], centroid[1]), 4.0, RIDGE);
        }
        let mut text = format!("{} m · {}", quick::fmt(hint.top), shape_label(shape));
        if hint.min_height > 0.0 {
            text.push_str(&format!(" · ≥ {}", quick::fmt(hint.min_height)));
        }
        let galley = painter.layout_no_wrap(text, egui::FontId::proportional(11.0), Color32::from_rgb(0x1F, 0x29, 0x37));
        let label_position = to_screen(centroid[0], centroid[1]) + Vec2::new(-galley.size().x / 2.0, 8.0);
        painter.rect_filled(Rect::from_min_size(label_position - Vec2::new(3.0, 1.0), galley.size() + Vec2::new(6.0, 2.0)), 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 215));
        painter.galley(label_position, galley, Color32::BLACK);
    }
}

/// The parts of segment a→b inside the ring.
fn segment_parts_inside(ring: &[[f64; 2]], a: [f64; 2], b: [f64; 2]) -> Vec<([f64; 2], [f64; 2])> {
    let point_at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let mut crossings = vec![0.0, 1.0];
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    for i in 0..ring.len() {
        let (edge_start, edge_end) = (ring[i], ring[(i + 1) % ring.len()]);
        let (edge_dx, edge_dy) = (edge_end[0] - edge_start[0], edge_end[1] - edge_start[1]);
        let denominator = dx * edge_dy - dy * edge_dx;
        if denominator.abs() < 1e-12 {
            continue;
        }
        let along_segment = ((edge_start[0] - a[0]) * edge_dy - (edge_start[1] - a[1]) * edge_dx) / denominator;
        let along_edge = ((edge_start[0] - a[0]) * dy - (edge_start[1] - a[1]) * dx) / denominator;
        if (0.0..=1.0).contains(&along_segment) && (0.0..=1.0).contains(&along_edge) {
            crossings.push(along_segment);
        }
    }
    crossings.sort_by(f64::total_cmp);
    crossings
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > 1e-6 && b3d::roofs::contains(&[ring.to_vec()], point_at((pair[0] + pair[1]) / 2.0)))
        .map(|pair| (point_at(pair[0]), point_at(pair[1])))
        .collect()
}

fn slope_arrow(painter: &egui::Painter, from: Pos2, to: Pos2) {
    painter.line_segment([from, to], Stroke::new(2.0_f32, RIDGE));
    let angle = (to - from).angle();
    let wing = |angle_offset: f32| to - Vec2::angled(angle + angle_offset) * 10.0;
    painter.add(egui::Shape::convex_polygon(vec![to, wing(-0.45), wing(0.45)], RIDGE, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ridge_clipped_to_outline() {
        let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let parts = segment_parts_inside(&square, [-5.0, 5.0], [15.0, 5.0]);
        assert_eq!(parts.len(), 1);
        assert!((parts[0].0[0] - 0.0).abs() < 1e-9 && (parts[0].1[0] - 10.0).abs() < 1e-9);
        // a U shape cuts a crossing line in two
        let u_shape = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [6.0, 9.0], [6.0, 3.0], [3.0, 3.0], [3.0, 9.0], [0.0, 9.0]];
        assert_eq!(segment_parts_inside(&u_shape, [-1.0, 6.0], [10.0, 6.0]).len(), 2);
    }
}
