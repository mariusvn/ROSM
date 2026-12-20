//! Map view: input (modes select / draw / zoom), GPU paint callback and overlays
//! (selection, hover, virtual nodes, drawing preview, scale bar).

use crate::app::{App, Mode};
use crate::style::{self, HOVER, SEL};
use crate::view::View;
use egui::{Color32, Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, Sense, Shape, Stroke, Ui};
use i18n::tr;
use osm::{DataSet, Prim, Tags};

/// Drag in progress. Positions are Mercator metres unless typed `Pos2` (screen points).
#[derive(Default)]
enum Drag {
    #[default]
    None,
    /// Nodes with their position at drag start.
    Move { nodes: Vec<(u32, [f64; 2])>, start: [f64; 2], first_frame: bool },
    /// `start_angle`: angle of the pointer around `center` at drag start, radians.
    Rotate { nodes: Vec<(u32, [f64; 2])>, center: [f64; 2], start_angle: f64, first_frame: bool },
    /// `start_distance`: distance of the pointer from `center` at drag start.
    Scale { nodes: Vec<(u32, [f64; 2])>, center: [f64; 2], start_distance: f64, first_frame: bool },
    RubberBand { start: Pos2 },
    ZoomBox { start: Pos2 },
}

#[derive(Default)]
pub struct MapState {
    /// Pointer position in Mercator metres, while over the map.
    pub mouse: Option<[f64; 2]>,
    /// Corners clicked so far in "Draw buildings".
    pub building: Vec<[f64; 2]>,
    pub hover_text: Option<String>,
    /// Measurement shown in the status bar while dragging or drawing.
    pub measure: Option<String>,
    /// Heading of the segment being drawn, degrees from north.
    pub heading: Option<f64>,
    pub hover: Option<Prim>,
    drag: Drag,
    last_drawn_node: Option<u32>,
    drawn_way: Option<u32>,
    /// Touchpad scroll not yet turned into zoom steps, in points.
    pending_wheel_points: f32,
}

impl MapState {
    pub fn reset(&mut self) {
        *self = MapState { mouse: self.mouse, ..Default::default() };
    }

    /// The way being drawn, when its last node is the one just placed (for "Follow line").
    pub fn draw_way_last(&self) -> Option<u32> {
        self.drawn_way.filter(|_| self.last_drawn_node.is_some())
    }

    pub fn set_draw_last(&mut self, node: u32) {
        self.last_drawn_node = Some(node);
    }

    pub fn finish_draw(&mut self) {
        self.building.clear();
        self.last_drawn_node = None;
        self.drawn_way = None;
        self.measure = None;
        self.heading = None;
    }

    pub fn drawing(&self) -> bool {
        self.last_drawn_node.is_some()
    }
}

/// Pick radii in points.
const NODE_PICK_RADIUS: f32 = 7.0;
const WAY_PICK_RADIUS: f32 = 5.0;

/// Is this node drawn at the current zoom (or part of the selection)?
fn node_visible(ds: &DataSet, node: u32, mercator_metres_per_point: f64, selection: &[Prim]) -> bool {
    let node_style = style::node_style(&ds.nodes[node as usize], ds.node_use(node));
    node_style.max_mpp as f64 >= mercator_metres_per_point
        || selection.contains(&Prim::Node(node))
        || selection.iter().any(|prim| matches!(prim, Prim::Way(way) if ds.ways[*way as usize].nodes.contains(&node)))
}

fn point_in_closed_way(ds: &DataSet, way: u32, point: [f64; 2]) -> bool {
    let nodes = &ds.ways[way as usize].nodes;
    let mut inside = false;
    for segment in nodes.windows(2) {
        let (a, b) = (ds.nodes[segment[0] as usize].pos, ds.nodes[segment[1] as usize].pos);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

/// Is `point` on the drawn part of area `way`? Same rule as the renderer: a thick area shows only its inner
/// band (so a big landuse is not picked from its middle), a thin one is filled completely.
/// `outline_distance`: distance from `point` to the outline, in points.
fn in_visible_fill(ds: &DataSet, way: u32, point: [f64; 2], outline_distance: f64, mercator_metres_per_point: f64) -> bool {
    if !point_in_closed_way(ds, way, point) {
        return false;
    }
    let nodes = &ds.ways[way as usize].nodes;
    let (mut twice_area, mut perimeter) = (0.0, 0.0);
    for segment in nodes.windows(2) {
        let (p, q) = (ds.nodes[segment[0] as usize].pos, ds.nodes[segment[1] as usize].pos);
        twice_area += p[0] * q[1] - q[0] * p[1];
        perimeter += (q[0] - p[0]).hypot(q[1] - p[1]);
    }
    let band_points = crate::render::PARTIAL_FILL_BAND_POINTS as f64;
    let thick = perimeter > 0.0 && twice_area.abs() / 2.0 / perimeter / mercator_metres_per_point >= band_points;
    !thick || outline_distance <= band_points
}

/// Objects under the pointer, best first: nodes, then ways by outline distance, then filled areas.
pub fn pick(ds: &DataSet, view: &View, at: Pos2, selection: &[Prim]) -> Vec<Prim> {
    pick_with(ds, view, at, selection, true)
}

/// `areas_too`: also the interior of filled areas. Never for starting a drag, so a rubber band drawn over
/// a park does not move the park.
pub fn pick_with(ds: &DataSet, view: &View, at: Pos2, selection: &[Prim], areas_too: bool) -> Vec<Prim> {
    let mercator_metres_per_point = view.mpp();
    let pointer = view.to_merc(at);
    let tolerance = NODE_PICK_RADIUS as f64 * mercator_metres_per_point;
    // (distance in points, or bbox area for filled areas; object)
    let mut nodes: Vec<(f64, Prim)> = Vec::new();
    let mut ways: Vec<(f64, Prim)> = Vec::new();
    let mut areas: Vec<(f64, Prim)> = Vec::new();
    for prim in ds.query([pointer[0] - tolerance, pointer[1] - tolerance, pointer[0] + tolerance, pointer[1] + tolerance]) {
        match prim {
            Prim::Node(node) => {
                let position = ds.nodes[node as usize].pos;
                let distance = (position[0] - pointer[0]).hypot(position[1] - pointer[1]) / mercator_metres_per_point;
                if distance <= NODE_PICK_RADIUS as f64 && node_visible(ds, node, mercator_metres_per_point, selection) {
                    nodes.push((distance, prim));
                }
            }
            Prim::Way(way_index) => {
                let way = &ds.ways[way_index as usize];
                let distance = way
                    .nodes
                    .windows(2)
                    .map(|segment| osm::seg_dist(pointer, ds.nodes[segment[0] as usize].pos, ds.nodes[segment[1] as usize].pos).0)
                    .fold(f64::MAX, f64::min)
                    / mercator_metres_per_point;
                if distance <= WAY_PICK_RADIUS as f64 {
                    ways.push((distance, prim));
                } else if areas_too && way.is_closed() && style::way_style(ds, way).fill.is_some() && in_visible_fill(ds, way_index, pointer, distance, mercator_metres_per_point) {
                    let bbox = ds.way_bbox(way_index).unwrap();
                    areas.push(((bbox[2] - bbox[0]) * (bbox[3] - bbox[1]), prim));
                }
            }
            Prim::Rel(_) => {}
        }
    }
    for candidates in [&mut nodes, &mut ways, &mut areas] {
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    nodes.into_iter().chain(ways).chain(areas).map(|(_, prim)| prim).collect()
}

/// One-line description of an object: name or preset, then kind and id.
pub fn describe(ds: &DataSet, presets: &presets::Presets, prim: Prim) -> String {
    let id = ds.meta(prim).id;
    let kind = match prim {
        Prim::Node(_) => tr!("node"),
        Prim::Way(_) => tr!("way"),
        Prim::Rel(_) => tr!("relation"),
    };
    let name = ds.tag(prim, "name").or_else(|| ds.tag(prim, "ref")).or_else(|| ds.tag(prim, "addr:housenumber"));
    let preset_name = presets.best(crate::panels::target(ds, prim), &|key| ds.tag(prim, key).map(str::to_string)).map(|index| presets.items[index].name.as_str());
    match (name, preset_name) {
        (Some(name), Some(preset_name)) => format!("{name} ({preset_name}, {kind} {id})"),
        (Some(name), None) => format!("{name} ({kind} {id})"),
        (None, Some(preset_name)) => format!("{preset_name} ({kind} {id})"),
        (None, None) => format!("{kind} {id}"),
    }
}

/// Nodes moved by dragging the selection, with their current position.
fn selection_nodes(ds: &DataSet, selection: &[Prim]) -> Vec<(u32, [f64; 2])> {
    let mut nodes: Vec<u32> = Vec::new();
    for &prim in selection {
        match prim {
            Prim::Node(node) => nodes.push(node),
            Prim::Way(way) => nodes.extend(&ds.ways[way as usize].nodes),
            Prim::Rel(_) => {}
        }
    }
    nodes.sort_unstable();
    nodes.dedup();
    nodes.into_iter().map(|node| (node, ds.nodes[node as usize].pos)).collect()
}

fn centroid(nodes: &[(u32, [f64; 2])]) -> [f64; 2] {
    let count = nodes.len().max(1) as f64;
    nodes.iter().fold([0.0, 0.0], |sum, (_, position)| [sum[0] + position[0] / count, sum[1] + position[1] / count])
}

/// Midpoint handle of a selected way segment under the pointer: (way, insert index, position).
fn virtual_node_under(ds: &DataSet, view: &View, selection: &[Prim], at: Pos2) -> Option<(u32, usize, [f64; 2])> {
    for &prim in selection {
        let Prim::Way(way) = prim else { continue };
        let nodes = &ds.ways[way as usize].nodes;
        for (i, segment) in nodes.windows(2).enumerate() {
            let (a, b) = (ds.nodes[segment[0] as usize].pos, ds.nodes[segment[1] as usize].pos);
            let (screen_a, screen_b) = (view.to_screen(a), view.to_screen(b));
            if (screen_b - screen_a).length() < 4.0 * NODE_PICK_RADIUS {
                continue;
            }
            if (screen_a.lerp(screen_b, 0.5) - at).length() <= NODE_PICK_RADIUS - 1.0 {
                return Some((way, i + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]));
            }
        }
    }
    None
}

fn zoom_with_wheel(app: &mut App, ui: &Ui, at: Pos2) {
    let mut steps = 0;
    ui.input(|input| {
        for event in &input.events {
            if let Event::MouseWheel { unit, delta, .. } = event {
                match unit {
                    MouseWheelUnit::Line | MouseWheelUnit::Page => steps += delta.y.signum() as i32,
                    MouseWheelUnit::Point => {
                        // touchpads: one step per 50 points of scroll
                        app.map.pending_wheel_points += delta.y;
                        while app.map.pending_wheel_points.abs() >= 50.0 {
                            steps += app.map.pending_wheel_points.signum() as i32;
                            app.map.pending_wheel_points -= 50.0 * app.map.pending_wheel_points.signum();
                        }
                    }
                }
            }
        }
    });
    if steps != 0 {
        app.view.zoom_at(steps, at);
    }
}

fn select_mode(app: &mut App, ui: &Ui, response: &egui::Response) {
    let Some(layer_index) = app.active else { return };
    let modifiers: Modifiers = ui.input(|input| input.modifiers);
    let view = app.view.clone();
    let layer = &mut app.layers[layer_index];

    if response.clicked_by(PointerButton::Primary) {
        let at = response.interact_pointer_pos().unwrap();
        let under = pick(&layer.ds, &view, at, &layer.sel);
        if modifiers.alt && !under.is_empty() {
            // cycle through the objects stacked under the pointer
            let selected_position = under.iter().position(|prim| layer.sel.contains(prim));
            let next = under[selected_position.map_or(0, |position| (position + 1) % under.len())];
            layer.sel = vec![next];
        } else {
            match (under.first(), modifiers.command, modifiers.shift) {
                (Some(&prim), true, _) => {
                    if let Some(index) = layer.sel.iter().position(|&selected| selected == prim) {
                        layer.sel.remove(index);
                    } else {
                        layer.sel.push(prim);
                    }
                }
                (Some(&prim), false, true) => {
                    if !layer.sel.contains(&prim) {
                        layer.sel.push(prim);
                    }
                }
                (Some(&prim), false, false) => layer.sel = vec![prim],
                (None, false, false) => layer.sel.clear(),
                (None, ..) => {}
            }
        }
    }

    if response.drag_started_by(PointerButton::Primary) {
        let at = ui.input(|input| input.pointer.press_origin()).unwrap_or_default();
        let pointer = view.to_merc(at);
        app.map.drag = if modifiers.command && modifiers.shift && !layer.sel.is_empty() {
            let nodes = selection_nodes(&layer.ds, &layer.sel);
            let center = centroid(&nodes);
            Drag::Rotate { nodes, center, start_angle: (pointer[1] - center[1]).atan2(pointer[0] - center[0]), first_frame: true }
        } else if modifiers.command && modifiers.alt && !layer.sel.is_empty() {
            let nodes = selection_nodes(&layer.ds, &layer.sel);
            let center = centroid(&nodes);
            Drag::Scale { nodes, center, start_distance: (pointer[0] - center[0]).hypot(pointer[1] - center[1]).max(1e-6), first_frame: true }
        } else if let Some((way, insert_index, position)) = virtual_node_under(&layer.ds, &view, &layer.sel, at) {
            // dragging a segment midpoint inserts a node there
            let mut edit = layer.ds.edit();
            let node = edit.add_node(position, Tags::default());
            let mut way_nodes = edit.ds().ways[way as usize].nodes.clone();
            way_nodes.insert(insert_index, node);
            edit.set_way_nodes(way, way_nodes);
            edit.commit(tr!("Add node"));
            Drag::Move { nodes: vec![(node, position)], start: pointer, first_frame: false }
        } else {
            let under = pick_with(&layer.ds, &view, at, &layer.sel, false);
            match under.first() {
                Some(&prim) if !modifiers.shift && !modifiers.command => {
                    if !layer.sel.contains(&prim) {
                        layer.sel = vec![prim];
                    }
                    Drag::Move { nodes: selection_nodes(&layer.ds, &layer.sel), start: pointer, first_frame: true }
                }
                _ => Drag::RubberBand { start: at },
            }
        };
    }

    if response.dragged_by(PointerButton::Primary) {
        if let Some(current) = response.interact_pointer_pos() {
            let pointer = view.to_merc(current);
            let (command_name, moves): (&str, Vec<(u32, [f64; 2])>) = match &mut app.map.drag {
                Drag::Move { nodes, start, .. } => {
                    let (dx, dy) = (pointer[0] - start[0], pointer[1] - start[1]);
                    let metres = dx.hypot(dy) / osm::merc_scale(*start);
                    app.map.measure = Some(tr!("move {distance} m", distance = i18n::format_decimal(metres, 2)));
                    (tr!("Move"), nodes.iter().map(|&(node, position)| (node, [position[0] + dx, position[1] + dy])).collect())
                }
                Drag::Rotate { nodes, center, start_angle, .. } => {
                    let angle = (pointer[1] - center[1]).atan2(pointer[0] - center[0]) - *start_angle;
                    app.map.measure = Some(tr!("rotation {angle}°", angle = i18n::format_decimal(angle.to_degrees(), 1)));
                    let (sin, cos) = angle.sin_cos();
                    let rotated = nodes
                        .iter()
                        .map(|&(node, position)| {
                            let (x, y) = (position[0] - center[0], position[1] - center[1]);
                            (node, [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos])
                        })
                        .collect();
                    (tr!("Rotate"), rotated)
                }
                Drag::Scale { nodes, center, start_distance, .. } => {
                    let factor = (pointer[0] - center[0]).hypot(pointer[1] - center[1]) / *start_distance;
                    app.map.measure = Some(tr!("scale ×{factor}", factor = i18n::format_decimal(factor, 3)));
                    let scaled = nodes.iter().map(|&(node, position)| (node, [center[0] + (position[0] - center[0]) * factor, center[1] + (position[1] - center[1]) * factor])).collect();
                    (tr!("Scale"), scaled)
                }
                _ => ("", Vec::new()),
            };
            if !moves.is_empty() {
                let first_frame = match &mut app.map.drag {
                    Drag::Move { first_frame, .. } | Drag::Rotate { first_frame, .. } | Drag::Scale { first_frame, .. } => std::mem::replace(first_frame, false),
                    _ => false,
                };
                let mut edit = layer.ds.edit();
                for (node, position) in moves {
                    edit.move_node(node, position);
                }
                // one undo step per drag: later frames fold into the first
                edit.commit_with(command_name, !first_frame);
            }
        }
    }

    if response.drag_stopped_by(PointerButton::Primary) {
        if let Drag::RubberBand { start } = app.map.drag {
            if let Some(end) = response.interact_pointer_pos() {
                let screen_rect = Rect::from_two_pos(start, end);
                let (min, max) = (view.to_merc(screen_rect.left_bottom()), view.to_merc(screen_rect.right_top()));
                let inside = |p: [f64; 2]| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1];
                let ds = &layer.ds;
                let mercator_metres_per_point = view.mpp();
                let mut found: Vec<Prim> = ds
                    .query([min[0], min[1], max[0], max[1]])
                    .filter(|&prim| match prim {
                        Prim::Node(node) => inside(ds.nodes[node as usize].pos) && node_visible(ds, node, mercator_metres_per_point, &[]),
                        Prim::Way(way) => ds.ways[way as usize].nodes.iter().all(|&node| inside(ds.nodes[node as usize].pos)),
                        Prim::Rel(_) => false,
                    })
                    .collect();
                found.sort();
                if !(modifiers.shift || modifiers.command) {
                    layer.sel.clear();
                }
                for prim in found {
                    if !layer.sel.contains(&prim) {
                        layer.sel.push(prim);
                    }
                }
            }
        }
        app.map.drag = Drag::None;
        app.map.measure = None;
        app.map.heading = None;
    }
}

/// What a click in draw mode lands on.
enum DrawTarget {
    Node(u32),
    /// Way, index to insert the new node at, position on the segment.
    Segment(u32, usize, [f64; 2]),
    Empty([f64; 2]),
}

fn draw_target(ds: &DataSet, view: &View, at: Pos2, selection: &[Prim]) -> DrawTarget {
    let pointer = view.to_merc(at);
    let mercator_metres_per_point = view.mpp();
    let tolerance = NODE_PICK_RADIUS as f64 * mercator_metres_per_point;
    let mut best_node: Option<(f64, u32)> = None;
    let mut best_segment: Option<(f64, u32, usize, [f64; 2])> = None;
    for prim in ds.query([pointer[0] - tolerance, pointer[1] - tolerance, pointer[0] + tolerance, pointer[1] + tolerance]) {
        match prim {
            Prim::Node(node) => {
                let position = ds.nodes[node as usize].pos;
                let distance = (position[0] - pointer[0]).hypot(position[1] - pointer[1]) / mercator_metres_per_point;
                if distance <= NODE_PICK_RADIUS as f64 && best_node.is_none_or(|best| distance < best.0) && (node_visible(ds, node, mercator_metres_per_point, selection) || distance <= 4.0) {
                    best_node = Some((distance, node));
                }
            }
            Prim::Way(way) => {
                for (i, segment) in ds.ways[way as usize].nodes.windows(2).enumerate() {
                    let (a, b) = (ds.nodes[segment[0] as usize].pos, ds.nodes[segment[1] as usize].pos);
                    let (distance, along) = osm::seg_dist(pointer, a, b);
                    let distance = distance / mercator_metres_per_point;
                    if distance <= WAY_PICK_RADIUS as f64 && best_segment.is_none_or(|best| distance < best.0) {
                        best_segment = Some((distance, way, i + 1, [a[0] + along * (b[0] - a[0]), a[1] + along * (b[1] - a[1])]));
                    }
                }
            }
            Prim::Rel(_) => {}
        }
    }
    match (best_node, best_segment) {
        (Some((_, node)), _) => DrawTarget::Node(node),
        (None, Some((_, way, insert_index, position))) => DrawTarget::Segment(way, insert_index, position),
        _ => DrawTarget::Empty(pointer),
    }
}

fn draw_mode(app: &mut App, response: &egui::Response) {
    if app.active.is_none() {
        let layer_number = app.layers.len() + 1;
        app.add_layer(tr!("Layer {number}", number = layer_number), DataSet::new(), None, None);
    }
    let layer_index = app.active.unwrap();
    let view = app.view.clone();
    let layer = &mut app.layers[layer_index];
    // the way being drawn may have been undone or deleted
    if app.map.drawn_way.is_some_and(|way| !layer.ds.is_live(Prim::Way(way))) || app.map.last_drawn_node.is_some_and(|node| !layer.ds.is_live(Prim::Node(node))) {
        app.map.finish_draw();
    }
    if let (Some(last), Some(at)) = (app.map.last_drawn_node, response.hover_pos()) {
        let from = layer.ds.nodes[last as usize].pos;
        let to = view.to_merc(at);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length_metres = dx.hypot(dy) / osm::merc_scale(from);
        let heading = (90.0 - dy.atan2(dx).to_degrees()).rem_euclid(360.0);
        app.map.measure = Some(tr!("dist. {length} m", length = i18n::format_decimal(length_metres, 1)));
        app.map.heading = Some(heading);
    }
    if !response.clicked_by(PointerButton::Primary) {
        return;
    }
    let at = response.interact_pointer_pos().unwrap();
    let target = draw_target(&layer.ds, &view, at, &layer.sel);
    let mut edit = layer.ds.edit();
    let node = match target {
        DrawTarget::Node(node) => node,
        DrawTarget::Segment(way, insert_index, position) => {
            let node = edit.add_node(position, Tags::default());
            let mut way_nodes = edit.ds().ways[way as usize].nodes.clone();
            way_nodes.insert(insert_index, node);
            edit.set_way_nodes(way, way_nodes);
            node
        }
        DrawTarget::Empty(position) => edit.add_node(position, Tags::default()),
    };
    let mut finished = false;
    match (app.map.last_drawn_node, app.map.drawn_way) {
        (None, _) => {
            // continue a selected way when starting from one of its ends
            let continued_way = layer.sel.iter().find_map(|&prim| match prim {
                Prim::Way(way) => {
                    let way_nodes = &edit.ds().ways[way as usize].nodes;
                    (!edit.ds().ways[way as usize].is_closed() && (way_nodes.first() == Some(&node) || way_nodes.last() == Some(&node))).then_some(way)
                }
                _ => None,
            });
            app.map.drawn_way = continued_way;
            app.map.last_drawn_node = Some(node);
        }
        (Some(last), _) if last == node => finished = true,
        (Some(last), Some(way)) => {
            let mut way_nodes = edit.ds().ways[way as usize].nodes.clone();
            let closes = way_nodes.first() == Some(&node) || way_nodes.last() == Some(&node);
            if way_nodes.first() == Some(&last) {
                way_nodes.insert(0, node);
            } else {
                way_nodes.push(node);
            }
            edit.set_way_nodes(way, way_nodes);
            app.map.last_drawn_node = Some(node);
            finished = closes;
        }
        (Some(last), None) => {
            let way = edit.add_way(vec![last, node], Tags::default());
            app.map.drawn_way = Some(way);
            app.map.last_drawn_node = Some(node);
        }
    }
    edit.commit(tr!("Draw"));
    layer.sel = match app.map.drawn_way {
        Some(way) => vec![Prim::Way(way)],
        None => vec![Prim::Node(node)],
    };
    if finished {
        app.map.finish_draw();
    }
}

fn zoom_mode(app: &mut App, ui: &Ui, response: &egui::Response) {
    if response.clicked_by(PointerButton::Primary) {
        app.view.zoom_at(2, response.interact_pointer_pos().unwrap());
    }
    if response.clicked_by(PointerButton::Secondary) {
        app.view.zoom_at(-2, response.interact_pointer_pos().unwrap());
    }
    if response.drag_started_by(PointerButton::Primary) {
        app.map.drag = Drag::ZoomBox { start: ui.input(|input| input.pointer.press_origin()).unwrap_or_default() };
    }
    if response.drag_stopped_by(PointerButton::Primary) {
        if let (Drag::ZoomBox { start }, Some(end)) = (&app.map.drag, response.interact_pointer_pos()) {
            let screen_rect = Rect::from_two_pos(*start, end);
            if screen_rect.width() > 4.0 && screen_rect.height() > 4.0 {
                let (min, max) = (app.view.to_merc(screen_rect.left_bottom()), app.view.to_merc(screen_rect.right_top()));
                app.view.fit([min[0], min[1], max[0], max[1]]);
            }
        }
        app.map.drag = Drag::None;
    }
}

fn scale_bar(painter: &egui::Painter, view: &View) {
    // longest round length (1, 2 or 5 times a power of ten) that fits in 100 points
    let max_metres = view.metres_per_point() * 100.0;
    let power_of_ten = 10f64.powf(max_metres.log10().floor());
    let bar_metres = [1.0, 2.0, 5.0, 10.0].into_iter().map(|multiple| multiple * power_of_ten).filter(|&length| length <= max_metres).last().unwrap_or(power_of_ten);
    let bar_width = (bar_metres / view.metres_per_point()) as f32;
    let origin = view.rect.left_top() + egui::vec2(12.5, 10.0);
    let color = crate::theme::ICON;
    let stroke = Stroke::new(1.0, color);
    painter.add(Shape::line(vec![origin, origin + egui::vec2(0.0, 7.5), origin + egui::vec2(bar_width, 7.5), origin + egui::vec2(bar_width, 0.0)], stroke));
    painter.line_segment([origin + egui::vec2(bar_width / 2.0, 3.0), origin + egui::vec2(bar_width / 2.0, 7.5)], stroke);
    let mut label = if bar_metres >= 1000.0 { format!("{} km", bar_metres / 1000.0) } else { format!("{bar_metres} m") };
    if i18n::language() == i18n::Language::French {
        label = label.replace('.', ",");
    }
    painter.text(origin + egui::vec2(0.0, 10.0), egui::Align2::LEFT_TOP, label, egui::FontId::proportional(11.0), color);
}

/// Data credit, bottom right, as a small boxed label.
fn attribution(painter: &egui::Painter, rect: Rect, text: String) {
    let font = egui::FontId::proportional(11.0);
    let galley = painter.layout_no_wrap(text, font, crate::theme::WEAK);
    let padding = egui::vec2(16.0, 6.0);
    let box_rect = Rect::from_min_size(rect.right_bottom() - egui::vec2(10.0, 10.0) - galley.size() - padding, galley.size() + padding);
    painter.rect(box_rect, 3.0, crate::theme::BAR, Stroke::new(1.0, crate::theme::GROUP_SEP), egui::StrokeKind::Inside);
    painter.galley(box_rect.min + egui::vec2(8.0, 3.0), galley, crate::theme::WEAK);
}

fn way_screen_points(ds: &DataSet, view: &View, way: u32) -> Vec<Pos2> {
    ds.ways[way as usize].nodes.iter().map(|&node| view.to_screen(ds.nodes[node as usize].pos)).collect()
}

fn overlays(app: &App, painter: &egui::Painter, hover_pos: Option<Pos2>) {
    let Some(layer) = app.layer() else { return };
    let (ds, view) = (&layer.ds, &app.view);
    let visible_bbox = view.visible();
    let on_screen = |prim: Prim| ds.prim_bbox(prim).is_some_and(|b| !(b[2] < visible_bbox[0] || b[0] > visible_bbox[2] || b[3] < visible_bbox[1] || b[1] > visible_bbox[3]));
    if let Some(hovered) = app.map.hover.filter(|hovered| !layer.sel.contains(hovered)) {
        match hovered {
            Prim::Way(way) => {
                painter.add(Shape::line(way_screen_points(ds, view, way), Stroke::new(1.0, HOVER)));
            }
            Prim::Node(node) => {
                painter.rect_stroke(Rect::from_center_size(view.to_screen(ds.nodes[node as usize].pos), egui::vec2(9.0, 9.0)), 0.0, Stroke::new(1.0, HOVER), egui::StrokeKind::Middle);
            }
            Prim::Rel(_) => {}
        }
    }
    let mut selected_way_nodes: Vec<u32> = Vec::new();
    for &prim in layer.sel.iter().filter(|&&prim| on_screen(prim)) {
        match prim {
            Prim::Way(way) => {
                let points = way_screen_points(ds, view, way);
                painter.add(Shape::line(points.clone(), Stroke::new(4.5, Color32::WHITE)));
                painter.add(Shape::line(points.clone(), Stroke::new(2.5, SEL)));
                selected_way_nodes.extend(&ds.ways[way as usize].nodes);
                // "+" on each segment midpoint long enough to drag a new node from
                for segment in points.windows(2) {
                    if (segment[1] - segment[0]).length() >= 4.0 * NODE_PICK_RADIUS {
                        let midpoint = segment[0].lerp(segment[1], 0.5);
                        let stroke = Stroke::new(1.0, Color32::from_gray(230));
                        painter.line_segment([midpoint - egui::vec2(3.0, 0.0), midpoint + egui::vec2(3.0, 0.0)], stroke);
                        painter.line_segment([midpoint - egui::vec2(0.0, 3.0), midpoint + egui::vec2(0.0, 3.0)], stroke);
                    }
                }
            }
            Prim::Node(node) => {
                painter.rect_filled(Rect::from_center_size(view.to_screen(ds.nodes[node as usize].pos), egui::vec2(8.0, 8.0)), 0.0, SEL);
            }
            Prim::Rel(_) => {}
        }
    }
    if view.mpp() < 4.0 {
        for node in selected_way_nodes {
            painter.rect_filled(Rect::from_center_size(view.to_screen(ds.nodes[node as usize].pos), egui::vec2(5.0, 5.0)), 0.0, SEL);
        }
    }
    if let (Drag::RubberBand { start } | Drag::ZoomBox { start }, Some(hover)) = (&app.map.drag, hover_pos) {
        let box_rect = Rect::from_two_pos(*start, hover);
        painter.rect(box_rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18), Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Middle);
    }
    if let (Mode::Draw, Some(last), Some(hover)) = (app.mode, app.map.last_drawn_node, hover_pos) {
        let from = view.to_screen(ds.nodes[last as usize].pos);
        painter.add(Shape::dashed_line(&[from, hover], Stroke::new(1.5, Color32::from_rgb(255, 230, 120)), 6.0, 4.0));
    }
    crate::building3d::hints(app, painter);
}

pub fn map_ui(app: &mut App, ui: &mut Ui, frame: &mut eframe::Frame) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    app.view.rect = rect;
    app.view.ppp = ui.ctx().pixels_per_point();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, style::background());
    if let (Some(source_index), true) = (app.imagery.active, app.imagery.visible) {
        let opacity = app.imagery.opacity;
        app.imagery.draw(ui.ctx(), &painter, &app.view, source_index, opacity);
    }

    let hover_pos = response.hover_pos();
    app.map.mouse = hover_pos.map(|pos| app.view.to_merc(pos));
    if let Some(at) = hover_pos {
        zoom_with_wheel(app, ui, at);
    }
    if response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle) {
        app.view.pan_points(response.drag_delta());
    }
    match app.mode {
        Mode::Select => select_mode(app, ui, &response),
        Mode::Draw => draw_mode(app, &response),
        Mode::Zoom => zoom_mode(app, ui, &response),
        Mode::Building => app.building_mode(&response),
    }
    app.map.hover = None;
    app.map.hover_text = None;
    if let (Some(at), Some(layer_index), Drag::None) = (hover_pos, app.active, &app.map.drag) {
        let layer = &app.layers[layer_index];
        if let Some(&prim) = pick(&layer.ds, &app.view, at, &layer.sel).first() {
            app.map.hover_text = Some(describe(&layer.ds, &app.presets, prim));
            app.map.hover = Some(prim);
        }
    }

    if let (Some(map2d), Some(render_state)) = (app.map2d.as_mut(), frame.wgpu_render_state()) {
        // inactive layers dimmed, the active one drawn last on top
        let mut layers: Vec<(&crate::render::LayerGpu, f32)> = Vec::new();
        for (index, layer) in app.layers.iter().enumerate() {
            if layer.visible && Some(index) != app.active {
                layers.push((&layer.gpu, 0.45));
            }
        }
        if let Some(layer) = app.active.map(|index| &app.layers[index]).filter(|layer| layer.visible) {
            layers.push((&layer.gpu, 1.0));
        }
        painter.add(map2d.frame(render_state, &app.view, &layers));
    }
    if let Some(layer) = app.layer().filter(|layer| layer.visible) {
        crate::labels::draw(&painter, &app.view, &layer.ds);
    }
    overlays(app, &painter, hover_pos);
    if app.mode == Mode::Building {
        app.building_preview(&painter, hover_pos);
    }
    scale_bar(&painter, &app.view);
    let credits: Vec<String> = [
        (!app.layers.is_empty()).then(|| tr!("Data © OpenStreetMap contributors").to_string()),
        app.imagery.active_source().map(|source| tr!("Imagery: {attribution}", attribution = source.attribution)),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !credits.is_empty() {
        attribution(&painter, rect, credits.join("   "));
    }
    if app.show_perf {
        let (node_count, way_count): (usize, usize) = app.layers.iter().map(|layer| (layer.ds.nodes.len(), layer.ds.ways.len())).fold((0, 0), |sum, counts| (sum.0 + counts.0, sum.1 + counts.1));
        let (frame_cpu_milliseconds, tiles_rebuilt) = app.perf;
        let lines = [
            tr!("previous frame: {milliseconds} ms CPU", milliseconds = i18n::format_decimal(frame_cpu_milliseconds as f64, 1)),
            tr!("tiles rebuilt: {count}", count = tiles_rebuilt),
            tr!("{nodes} nodes, {ways} ways", nodes = node_count, ways = way_count),
        ];
        for (i, line) in lines.iter().enumerate() {
            painter.text(rect.right_top() + egui::vec2(-10.0, 12.0 + 16.0 * i as f32), egui::Align2::RIGHT_TOP, line, egui::FontId::monospace(12.0), crate::theme::TEXT);
        }
    }
    if app.layers.is_empty() {
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, tr!("Open an .osm file (Ctrl+O) or create a new layer (Ctrl+N)"), egui::FontId::proportional(15.0), crate::theme::WEAK);
    }
    let cursor = match (app.mode, &app.map.drag) {
        (_, Drag::Move { .. }) => egui::CursorIcon::Grabbing,
        (Mode::Draw | Mode::Building, _) => egui::CursorIcon::Crosshair,
        (Mode::Zoom, _) => egui::CursorIcon::ZoomIn,
        _ if app.map.hover.is_some() => egui::CursorIcon::PointingHand,
        _ => egui::CursorIcon::Default,
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(cursor);
    }
}
