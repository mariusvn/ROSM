//! Map view: input (modes select / draw / zoom), GPU paint callback and overlays
//! (selection, hover, virtual nodes, drawing preview, scale bar).

use crate::app::{App, Mode};
use crate::navigation::Navigation;
use crate::style::{self, HOVER, SEL};
use crate::view::View;
use egui::{Color32, Modifiers, PointerButton, Pos2, Rect, Sense, Shape, Stroke, Ui};
use i18n::tr;
use osm::{DataSet, Primitive, Tags};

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
    /// Area selection; `lasso`: the region drawn so far in Lasso mode (screen points).
    RubberBand { start: Pos2, lasso: Vec<Pos2> },
    ZoomBox { start: Pos2 },
    /// Extrude mode: segment `segment` of `way`, pointer at drag start, current push.
    Extrude { way: u32, segment: usize, start: [f64; 2], offset: [f64; 2] },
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
    pub hover: Option<Primitive>,
    drag: Drag,
    last_drawn_node: Option<u32>,
    drawn_way: Option<u32>,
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
/// Shortest segment on screen with a "+" at its middle to drag a new node from (JOSM's virtual nodes).
/// Unselected ways need longer segments, so the "+" do not clutter the map.
const SELECTED_VIRTUAL_NODE_MIN_LENGTH: f32 = 4.0 * NODE_PICK_RADIUS;
const VIRTUAL_NODE_MIN_LENGTH: f32 = 70.0;
/// Virtual nodes of unselected ways show at the same zoom as the way vertices.
const VIRTUAL_NODES_MAX_METRES_PER_POINT: f64 = 4.0;
/// Distance along a selected way between two direction arrows, in points.
const DIRECTION_ARROW_SPACING: f32 = 90.0;

/// Is this node drawn at the current zoom (or part of the selection)?
fn node_visible(dataset: &DataSet, node: u32, mercator_metres_per_point: f64, selection: &[Primitive]) -> bool {
    let node_style = style::node_style(&dataset.nodes[node as usize], dataset.node_use(node));
    node_style.max_mercator_metres_per_point as f64 >= mercator_metres_per_point
        || selection.contains(&Primitive::Node(node))
        || selection.iter().any(|prim| matches!(prim, Primitive::Way(way) if dataset.ways[*way as usize].nodes.contains(&node)))
}

fn point_in_closed_way(dataset: &DataSet, way: u32, point: [f64; 2]) -> bool {
    let nodes = &dataset.ways[way as usize].nodes;
    let mut inside = false;
    for segment in nodes.windows(2) {
        let (a, b) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

/// Is `point` on the drawn part of area `way`? Same rule as the renderer: a thick area shows only its inner
/// band (so a big landuse is not picked from its middle), a thin one is filled completely.
/// `outline_distance`: distance from `point` to the outline, in points.
fn in_visible_fill(dataset: &DataSet, way: u32, point: [f64; 2], outline_distance: f64, mercator_metres_per_point: f64) -> bool {
    if !point_in_closed_way(dataset, way, point) {
        return false;
    }
    let nodes = &dataset.ways[way as usize].nodes;
    let (mut twice_area, mut perimeter) = (0.0, 0.0);
    for segment in nodes.windows(2) {
        let (p, q) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
        twice_area += p[0] * q[1] - q[0] * p[1];
        perimeter += (q[0] - p[0]).hypot(q[1] - p[1]);
    }
    let band_points = crate::render::PARTIAL_FILL_BAND_POINTS as f64;
    let thick = perimeter > 0.0 && twice_area.abs() / 2.0 / perimeter / mercator_metres_per_point >= band_points;
    !thick || outline_distance <= band_points
}

/// Objects under the pointer, best first: nodes, then ways by outline distance, then filled areas.
pub fn pick(dataset: &DataSet, view: &View, at: Pos2, selection: &[Primitive]) -> Vec<Primitive> {
    pick_with(dataset, view, at, selection, true)
}

/// `areas_too`: also the interior of filled areas. Never for starting a drag, so a rubber band drawn over
/// a park does not move the park.
pub fn pick_with(dataset: &DataSet, view: &View, at: Pos2, selection: &[Primitive], areas_too: bool) -> Vec<Primitive> {
    let mercator_metres_per_point = view.mercator_metres_per_point();
    let pointer = view.latlon_to_mercator(at);
    let tolerance = NODE_PICK_RADIUS as f64 * mercator_metres_per_point;
    // (distance in points, or bbox area for filled areas; object)
    let mut nodes: Vec<(f64, Primitive)> = Vec::new();
    let mut ways: Vec<(f64, Primitive)> = Vec::new();
    let mut areas: Vec<(f64, Primitive)> = Vec::new();
    for prim in dataset.query([pointer[0] - tolerance, pointer[1] - tolerance, pointer[0] + tolerance, pointer[1] + tolerance]).filter(|&prim| crate::filters::selectable(dataset, prim)) {
        match prim {
            Primitive::Node(node) => {
                let position = dataset.nodes[node as usize].pos;
                let distance = (position[0] - pointer[0]).hypot(position[1] - pointer[1]) / mercator_metres_per_point;
                if distance <= NODE_PICK_RADIUS as f64 && node_visible(dataset, node, mercator_metres_per_point, selection) {
                    nodes.push((distance, prim));
                }
            }
            Primitive::Way(way_index) => {
                let way = &dataset.ways[way_index as usize];
                let distance = way
                    .nodes
                    .windows(2)
                    .map(|segment| osm::distance_to_segment(pointer, dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos).0)
                    .fold(f64::MAX, f64::min)
                    / mercator_metres_per_point;
                if distance <= WAY_PICK_RADIUS as f64 {
                    ways.push((distance, prim));
                } else if areas_too && way.is_closed() && style::way_style(dataset, way).fill.is_some() && in_visible_fill(dataset, way_index, pointer, distance, mercator_metres_per_point) {
                    let bbox = dataset.way_bbox(way_index).unwrap();
                    areas.push(((bbox[2] - bbox[0]) * (bbox[3] - bbox[1]), prim));
                }
            }
            Primitive::Relation(_) => {}
        }
    }
    for candidates in [&mut nodes, &mut ways, &mut areas] {
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    nodes.into_iter().chain(ways).chain(areas).map(|(_, prim)| prim).collect()
}

/// One-line description of an object: name or preset, then kind and id.
pub fn describe(dataset: &DataSet, presets: &presets::Presets, prim: Primitive) -> String {
    let id = dataset.meta(prim).id;
    let kind = match prim {
        Primitive::Node(_) => tr!("node"),
        Primitive::Way(_) => tr!("way"),
        Primitive::Relation(_) => tr!("relation"),
    };
    let name = dataset.tag(prim, "name").or_else(|| dataset.tag(prim, "ref")).or_else(|| dataset.tag(prim, "addr:housenumber"));
    let preset_name = presets.best(crate::panels::target(dataset, prim), &|key| dataset.tag(prim, key).map(str::to_string)).map(|index| presets.items[index].name.as_str());
    match (name, preset_name) {
        (Some(name), Some(preset_name)) => format!("{name} ({preset_name}, {kind} {id})"),
        (Some(name), None) => format!("{name} ({kind} {id})"),
        (None, Some(preset_name)) => format!("{preset_name} ({kind} {id})"),
        (None, None) => format!("{kind} {id}"),
    }
}

/// Nodes moved by dragging the selection, with their current position.
fn selection_nodes(dataset: &DataSet, selection: &[Primitive]) -> Vec<(u32, [f64; 2])> {
    let mut nodes: Vec<u32> = Vec::new();
    for &prim in selection {
        match prim {
            Primitive::Node(node) => nodes.push(node),
            Primitive::Way(way) => nodes.extend(&dataset.ways[way as usize].nodes),
            Primitive::Relation(_) => {}
        }
    }
    nodes.sort_unstable();
    nodes.dedup();
    nodes.into_iter().map(|node| (node, dataset.nodes[node as usize].pos)).collect()
}

fn centroid(nodes: &[(u32, [f64; 2])]) -> [f64; 2] {
    let count = nodes.len().max(1) as f64;
    nodes.iter().fold([0.0, 0.0], |sum, (_, position)| [sum[0] + position[0] / count, sum[1] + position[1] / count])
}

/// Midpoint handle of a way segment under the pointer: (way, insert index, position). Selected ways first,
/// then the other ways near the pointer when their virtual nodes are shown.
fn virtual_node_under(dataset: &DataSet, view: &View, selection: &[Primitive], at: Pos2) -> Option<(u32, usize, [f64; 2])> {
    let selected_ways = selection.iter().filter_map(|&prim| if let Primitive::Way(way) = prim { Some((way, SELECTED_VIRTUAL_NODE_MIN_LENGTH)) } else { None });
    let metres_per_point = view.mercator_metres_per_point();
    let nearby_ways = (metres_per_point < VIRTUAL_NODES_MAX_METRES_PER_POINT)
        .then(|| {
            let pointer = view.latlon_to_mercator(at);
            let reach = NODE_PICK_RADIUS as f64 * metres_per_point;
            dataset.query([pointer[0] - reach, pointer[1] - reach, pointer[0] + reach, pointer[1] + reach])
        })
        .into_iter()
        .flatten()
        .filter_map(|prim| if let Primitive::Way(way) = prim { Some((way, VIRTUAL_NODE_MIN_LENGTH)) } else { None });
    for (way, min_length) in selected_ways.chain(nearby_ways) {
        let nodes = &dataset.ways[way as usize].nodes;
        for (i, segment) in nodes.windows(2).enumerate() {
            let (a, b) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
            let (screen_a, screen_b) = (view.to_screen(a), view.to_screen(b));
            if (screen_b - screen_a).length() < min_length {
                continue;
            }
            if (screen_a.lerp(screen_b, 0.5) - at).length() <= NODE_PICK_RADIUS - 1.0 {
                return Some((way, i + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]));
            }
        }
    }
    None
}

fn draw_plus(painter: &egui::Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(2.0_f32, color);
    painter.line_segment([at - egui::vec2(4.0, 0.0), at + egui::vec2(4.0, 0.0)], stroke);
    painter.line_segment([at - egui::vec2(0.0, 4.0), at + egui::vec2(0.0, 4.0)], stroke);
}

/// Small arrowheads along a selected way, every `DIRECTION_ARROW_SPACING` points, so its direction reads
/// without the per-segment arrows JOSM draws. Kept clear of vertices and of the "+" handles.
fn draw_direction_arrows(painter: &egui::Painter, points: &[Pos2]) {
    let mut next_arrow_at = DIRECTION_ARROW_SPACING / 2.0;
    let mut walked = 0.0;
    for segment in points.windows(2) {
        let length = (segment[1] - segment[0]).length();
        if length < f32::EPSILON {
            continue;
        }
        let direction = (segment[1] - segment[0]) / length;
        while next_arrow_at <= walked + length {
            let along = next_arrow_at - walked;
            next_arrow_at += DIRECTION_ARROW_SPACING;
            let clear_of_handles = along > 10.0 && length - along > 10.0 && (along - length / 2.0).abs() > 10.0;
            if !clear_of_handles {
                continue;
            }
            let tip = segment[0] + direction * (along + 5.0);
            let normal = egui::vec2(-direction.y, direction.x);
            let base = segment[0] + direction * (along - 5.0);
            let triangle = vec![tip, base + normal * 4.5, base - normal * 4.5];
            painter.add(Shape::convex_polygon(triangle, Color32::WHITE, Stroke::new(1.0_f32, Color32::from_black_alpha(150))));
        }
        walked += length;
    }
}

fn select_mode(app: &mut App, ui: &Ui, response: &egui::Response) {
    let Some(layer_index) = app.active else { return };
    let modifiers: Modifiers = ui.input(|input| input.modifiers);
    let view = app.view.clone();
    let layer = &mut app.layers[layer_index];

    if response.clicked_by(PointerButton::Primary) {
        let at = response.interact_pointer_pos().unwrap();
        let under = pick(&layer.dataset, &view, at, &layer.selection);
        // a plain click on the one selected way, away from any node, selects the next object stacked there
        // (an outline under its building parts, ways sharing a segment)
        let plain_click_on_selected_way = !modifiers.any() && under.len() > 1 && !matches!(under[0], Primitive::Node(_)) && layer.selection.len() == 1 && under.contains(&layer.selection[0]);
        if (modifiers.alt || plain_click_on_selected_way) && !under.is_empty() {
            // cycle through the objects stacked under the pointer
            let selected_position = under.iter().position(|prim| layer.selection.contains(prim));
            let next = under[selected_position.map_or(0, |position| (position + 1) % under.len())];
            layer.selection = vec![next];
        } else {
            match (under.first(), modifiers.command, modifiers.shift) {
                (Some(&prim), true, _) => {
                    if let Some(index) = layer.selection.iter().position(|&selected| selected == prim) {
                        layer.selection.remove(index);
                    } else {
                        layer.selection.push(prim);
                    }
                }
                (Some(&prim), false, true) => {
                    if !layer.selection.contains(&prim) {
                        layer.selection.push(prim);
                    }
                }
                (Some(&prim), false, false) => layer.selection = vec![prim],
                (None, false, false) => layer.selection.clear(),
                (None, ..) => {}
            }
        }
    }

    if response.drag_started_by(PointerButton::Primary) {
        let at = ui.input(|input| input.pointer.press_origin()).unwrap_or_default();
        let pointer = view.latlon_to_mercator(at);
        app.map.drag = if modifiers.command && modifiers.shift && !layer.selection.is_empty() {
            let nodes = selection_nodes(&layer.dataset, &layer.selection);
            let center = centroid(&nodes);
            Drag::Rotate { nodes, center, start_angle: (pointer[1] - center[1]).atan2(pointer[0] - center[0]), first_frame: true }
        } else if modifiers.command && modifiers.alt && !layer.selection.is_empty() {
            let nodes = selection_nodes(&layer.dataset, &layer.selection);
            let center = centroid(&nodes);
            Drag::Scale { nodes, center, start_distance: (pointer[0] - center[0]).hypot(pointer[1] - center[1]).max(1e-6), first_frame: true }
        } else if let Some((way, insert_index, position)) = virtual_node_under(&layer.dataset, &view, &layer.selection, at) {
            // dragging a segment midpoint inserts a node there, in every way sharing the segment
            let mut edit = layer.dataset.edit();
            let node = edit.add_node(position, Tags::default());
            let segment = &edit.dataset().ways[way as usize].nodes[insert_index - 1..=insert_index];
            let (a, b) = (segment[0], segment[1]);
            osm::ops::insert_into_segment(&mut edit, a, b, node);
            edit.commit(tr!("Add node"));
            layer.selection = vec![Primitive::Node(node)];
            Drag::Move { nodes: vec![(node, position)], start: pointer, first_frame: false }
        } else {
            let under = pick_with(&layer.dataset, &view, at, &layer.selection, false);
            match under.first() {
                Some(&prim) if !modifiers.shift && !modifiers.command => {
                    if !layer.selection.contains(&prim) {
                        layer.selection = vec![prim];
                    }
                    Drag::Move { nodes: selection_nodes(&layer.dataset, &layer.selection), start: pointer, first_frame: true }
                }
                _ => Drag::RubberBand { start: at, lasso: vec![at] },
            }
        };
    }

    drag_and_release(app, ui, response);
}

/// Drags started by the select or improve-way mode: move, rotate, scale, area selection.
fn drag_and_release(app: &mut App, ui: &Ui, response: &egui::Response) {
    let Some(layer_index) = app.active else { return };
    let modifiers: Modifiers = ui.input(|input| input.modifiers);
    let view = app.view.clone();
    let layer = &mut app.layers[layer_index];
    if response.dragged_by(PointerButton::Primary) {
        if let (Drag::RubberBand { lasso, .. }, Some(current), Mode::Lasso) = (&mut app.map.drag, response.interact_pointer_pos(), app.mode) {
            if lasso.last().is_none_or(|last| last.distance(current) >= 2.0) {
                lasso.push(current);
            }
        }
        if let Some(current) = response.interact_pointer_pos() {
            let pointer = view.latlon_to_mercator(current);
            let (command_name, moves): (&str, Vec<(u32, [f64; 2])>) = match &mut app.map.drag {
                Drag::Move { nodes, start, .. } => {
                    let (dx, dy) = (pointer[0] - start[0], pointer[1] - start[1]);
                    let metres = dx.hypot(dy) / osm::mercator_scale_factor(*start);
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
                let mut edit = layer.dataset.edit();
                for (node, position) in moves {
                    edit.move_node(node, position);
                }
                // one undo step per drag: later frames fold into the first
                edit.commit_with(command_name, !first_frame);
            }
        }
    }

    if response.drag_stopped_by(PointerButton::Primary) {
        if let Drag::RubberBand { start, lasso } = std::mem::take(&mut app.map.drag) {
            if let Some(end) = response.interact_pointer_pos() {
                let screen_region: Vec<Pos2> = if app.mode == Mode::Lasso {
                    lasso
                } else {
                    let screen_rect = Rect::from_two_pos(start, end);
                    vec![screen_rect.left_top(), screen_rect.right_top(), screen_rect.right_bottom(), screen_rect.left_bottom()]
                };
                let region: Vec<[f64; 2]> = screen_region.iter().map(|&point| view.latlon_to_mercator(point)).collect();
                let region_bbox = osm::bbox(region.iter().copied()).unwrap_or_default();
                let inside = |p: [f64; 2]| osm::point_in_ring(p, &region);
                let dataset = &layer.dataset;
                // Alt: every way with a node in the region, else only those wholly inside (JOSM)
                let any_node_is_enough = modifiers.alt;
                let mut found: Vec<Primitive> = dataset
                    .query(region_bbox)
                    .filter(|&prim| crate::filters::selectable(dataset, prim))
                    .filter(|&prim| match prim {
                        // at any zoom, as JOSM: the nodes of a way are drawn only from close up, but wanted all the same
                        Primitive::Node(node) => inside(dataset.nodes[node as usize].pos),
                        Primitive::Way(way) => {
                            let mut node_positions = dataset.ways[way as usize].nodes.iter().map(|&node| dataset.nodes[node as usize].pos);
                            if any_node_is_enough { node_positions.any(inside) } else { node_positions.all(inside) }
                        }
                        Primitive::Relation(_) => false,
                    })
                    .collect();
                found.sort();
                if !(modifiers.shift || modifiers.command) {
                    layer.selection.clear();
                }
                let already_selected: ahash::AHashSet<Primitive> = layer.selection.iter().copied().collect();
                layer.selection.extend(found.into_iter().filter(|prim| !already_selected.contains(prim)));
            }
        }
        app.map.drag = Drag::None;
        app.map.measure = None;
        app.map.heading = None;
    }
}

/// JOSM's Improve Way Accuracy mode: a click picks the way to work on; then its nodes can be dragged, a
/// segment's "+" dragged to add a node, and a node Ctrl+clicked to delete it.
fn improve_way_mode(app: &mut App, ui: &Ui, response: &egui::Response) {
    let Some(layer_index) = app.active else { return };
    let modifiers: Modifiers = ui.input(|input| input.modifiers);
    let view = app.view.clone();
    let layer = &mut app.layers[layer_index];
    let worked_way = match layer.selection[..] {
        [Primitive::Way(way)] if layer.dataset.is_live(Primitive::Way(way)) => Some(way),
        _ => None,
    };
    // the way's node under the pointer, if any
    let node_of_way_under = |dataset: &DataSet, at: Pos2| -> Option<u32> {
        let way = worked_way?;
        let pointer = view.latlon_to_mercator(at);
        let tolerance = NODE_PICK_RADIUS as f64 * view.mercator_metres_per_point();
        dataset.ways[way as usize]
            .nodes
            .iter()
            .copied()
            .map(|node| (dataset.nodes[node as usize].pos, node))
            .map(|(position, node)| ((position[0] - pointer[0]).hypot(position[1] - pointer[1]), node))
            .filter(|&(distance, _)| distance <= tolerance)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, node)| node)
    };
    if response.clicked_by(PointerButton::Primary) {
        let at = response.interact_pointer_pos().unwrap();
        match (modifiers.command, node_of_way_under(&layer.dataset, at)) {
            (true, Some(node)) => {
                let mut edit = layer.dataset.edit();
                if osm::ops::delete(&mut edit, &[Primitive::Node(node)]).is_ok() {
                    edit.commit(tr!("Delete node"));
                } else {
                    edit.rollback();
                }
            }
            (false, Some(_)) => {}
            (_, None) => {
                let way_under = pick(&layer.dataset, &view, at, &layer.selection).into_iter().find(|prim| matches!(prim, Primitive::Way(_)));
                layer.selection = way_under.into_iter().collect();
            }
        }
    }
    if response.drag_started_by(PointerButton::Primary) {
        let at = ui.input(|input| input.pointer.press_origin()).unwrap_or_default();
        let pointer = view.latlon_to_mercator(at);
        let selection = layer.selection.clone();
        if let Some((way, insert_index, position)) = virtual_node_under(&layer.dataset, &view, &selection, at).filter(|&(way, ..)| Some(way) == worked_way) {
            let mut edit = layer.dataset.edit();
            let node = edit.add_node(position, Tags::default());
            let segment = &edit.dataset().ways[way as usize].nodes[insert_index - 1..=insert_index];
            let (a, b) = (segment[0], segment[1]);
            osm::ops::insert_into_segment(&mut edit, a, b, node);
            edit.commit(tr!("Add node"));
            app.map.drag = Drag::Move { nodes: vec![(node, position)], start: pointer, first_frame: false };
        } else if let Some(node) = node_of_way_under(&layer.dataset, at) {
            app.map.drag = Drag::Move { nodes: vec![(node, layer.dataset.nodes[node as usize].pos)], start: pointer, first_frame: true };
        }
    }
    drag_and_release(app, ui, response);
}

/// The level filter, top left over the map, when the active layer has `level` tags: shows one level (objects
/// without a level stay shown).
fn level_filter(app: &mut App, ui: &Ui, rect: Rect) {
    let Some(layer) = app.layer() else { return };
    let key = (layer.uid.clone(), layer.dataset.version);
    if app.levels_cache.as_ref().is_none_or(|(uid, version, _)| (uid, *version) != (&key.0, key.1)) {
        let levels = crate::filters::levels(&layer.dataset);
        app.levels_cache = Some((key.0, key.1, levels));
    }
    let levels = app.levels_cache.as_ref().map(|cache| cache.2.clone()).unwrap_or_default();
    if levels.is_empty() && app.level_filter.is_none() {
        return;
    }
    let mut chosen = app.level_filter.clone();
    egui::Area::new(egui::Id::new("level_filter")).fixed_pos(rect.left_top() + egui::vec2(8.0, 8.0)).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                crate::icons::paint(ui, crate::icons::icon!("level"), ui.cursor().left_center() + egui::vec2(8.0, 0.0), 14.0, crate::theme::ICON);
                ui.add_space(18.0);
                let text = chosen.clone().map_or(tr!("All levels").to_string(), |level| tr!("Level {level}", level = level));
                egui::ComboBox::from_id_salt("level_filter_combo").selected_text(text).show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen, None, tr!("All levels"));
                    for level in &levels {
                        ui.selectable_value(&mut chosen, Some(level.clone()), tr!("Level {level}", level = level));
                    }
                });
            });
        });
    });
    if chosen != app.level_filter {
        app.level_filter = chosen;
        app.apply_filters();
    }
}

/// What a click in draw mode lands on.
enum DrawTarget {
    Node(u32),
    /// Way, index to insert the new node at, position on the segment.
    Segment(u32, usize, [f64; 2]),
    Empty([f64; 2]),
}

fn draw_target(dataset: &DataSet, view: &View, at: Pos2, selection: &[Primitive]) -> DrawTarget {
    let pointer = view.latlon_to_mercator(at);
    let mercator_metres_per_point = view.mercator_metres_per_point();
    let tolerance = NODE_PICK_RADIUS as f64 * mercator_metres_per_point;
    let mut best_node: Option<(f64, u32)> = None;
    let mut best_segment: Option<(f64, u32, usize, [f64; 2])> = None;
    for prim in dataset.query([pointer[0] - tolerance, pointer[1] - tolerance, pointer[0] + tolerance, pointer[1] + tolerance]).filter(|&prim| crate::filters::selectable(dataset, prim)) {
        match prim {
            Primitive::Node(node) => {
                let position = dataset.nodes[node as usize].pos;
                let distance = (position[0] - pointer[0]).hypot(position[1] - pointer[1]) / mercator_metres_per_point;
                if distance <= NODE_PICK_RADIUS as f64 && best_node.is_none_or(|best| distance < best.0) && (node_visible(dataset, node, mercator_metres_per_point, selection) || distance <= 4.0) {
                    best_node = Some((distance, node));
                }
            }
            Primitive::Way(way) => {
                for (i, segment) in dataset.ways[way as usize].nodes.windows(2).enumerate() {
                    let (a, b) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
                    let (distance, along) = osm::distance_to_segment(pointer, a, b);
                    let distance = distance / mercator_metres_per_point;
                    if distance <= WAY_PICK_RADIUS as f64 && best_segment.is_none_or(|best| distance < best.0) {
                        best_segment = Some((distance, way, i + 1, [a[0] + along * (b[0] - a[0]), a[1] + along * (b[1] - a[1])]));
                    }
                }
            }
            Primitive::Relation(_) => {}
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
    if app.map.drawn_way.is_some_and(|way| !layer.dataset.is_live(Primitive::Way(way))) || app.map.last_drawn_node.is_some_and(|node| !layer.dataset.is_live(Primitive::Node(node))) {
        app.map.finish_draw();
    }
    if let (Some(last), Some(at)) = (app.map.last_drawn_node, response.hover_pos()) {
        let from = layer.dataset.nodes[last as usize].pos;
        let to = view.latlon_to_mercator(at);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length_metres = dx.hypot(dy) / osm::mercator_scale_factor(from);
        let heading = (90.0 - dy.atan2(dx).to_degrees()).rem_euclid(360.0);
        app.map.measure = Some(tr!("dist. {length} m", length = i18n::format_decimal(length_metres, 1)));
        app.map.heading = Some(heading);
    }
    if !response.clicked_by(PointerButton::Primary) {
        return;
    }
    let at = response.interact_pointer_pos().unwrap();
    let target = draw_target(&layer.dataset, &view, at, &layer.selection);
    let mut edit = layer.dataset.edit();
    let node = match target {
        DrawTarget::Node(node) => node,
        DrawTarget::Segment(way, insert_index, position) => {
            let node = edit.add_node(position, Tags::default());
            let segment = &edit.dataset().ways[way as usize].nodes[insert_index - 1..=insert_index];
            let (a, b) = (segment[0], segment[1]);
            osm::ops::insert_into_segment(&mut edit, a, b, node);
            node
        }
        DrawTarget::Empty(position) => edit.add_node(position, Tags::default()),
    };
    let mut finished = false;
    match (app.map.last_drawn_node, app.map.drawn_way) {
        (None, _) => {
            // continue a selected way when starting from one of its ends
            let continued_way = layer.selection.iter().find_map(|&prim| match prim {
                Primitive::Way(way) => {
                    let way_nodes = &edit.dataset().ways[way as usize].nodes;
                    (!edit.dataset().ways[way as usize].is_closed() && (way_nodes.first() == Some(&node) || way_nodes.last() == Some(&node))).then_some(way)
                }
                _ => None,
            });
            app.map.drawn_way = continued_way;
            app.map.last_drawn_node = Some(node);
        }
        (Some(last), _) if last == node => finished = true,
        (Some(last), Some(way)) => {
            let mut way_nodes = edit.dataset().ways[way as usize].nodes.clone();
            let closes = way_nodes.first() == Some(&node) || way_nodes.last() == Some(&node);
            if way_nodes.first() == Some(&last) {
                way_nodes.insert(0, node);
            } else {
                way_nodes.push(node);
            }
            edit.set_way_nodes(way, way_nodes);
            app.map.last_drawn_node = Some(node);
            finished = closes;
            let edited_building = app.edit3d.as_ref().map(|session| session.outline);
            if closes && (app.mode == Mode::BuildingPart || edited_building.is_some()) && edit.dataset().tag(Primitive::Way(way), "building:part").is_none() {
                edit.set_tag(Primitive::Way(way), "building:part", Some("yes"));
                // in 3D building editing, a part drawn on the map stands from the ground to the building's height
                if let Some(outline) = edited_building {
                    let ceiling = crate::edit3d::ceiling_of(edit.dataset(), outline).0;
                    edit.set_tag(Primitive::Way(way), "height", Some(&crate::edit3d::metres_value(ceiling)));
                }
            }
        }
        (Some(last), None) => {
            let way = edit.add_way(vec![last, node], Tags::default());
            app.map.drawn_way = Some(way);
            app.map.last_drawn_node = Some(node);
        }
    }
    edit.commit(tr!("Draw"));
    layer.selection = match app.map.drawn_way {
        Some(way) => vec![Primitive::Way(way)],
        None => vec![Primitive::Node(node)],
    };
    if finished {
        app.map.finish_draw();
    }
}

/// Way segment nearest to `at` within the pick radius: (way, index of its first node).
fn segment_under(dataset: &DataSet, view: &View, at: Pos2) -> Option<(u32, usize)> {
    let pointer = view.latlon_to_mercator(at);
    let mercator_metres_per_point = view.mercator_metres_per_point();
    let tolerance = WAY_PICK_RADIUS as f64 * mercator_metres_per_point;
    let mut best: Option<(f64, u32, usize)> = None;
    for prim in dataset.query([pointer[0] - tolerance, pointer[1] - tolerance, pointer[0] + tolerance, pointer[1] + tolerance]) {
        let Primitive::Way(way) = prim else { continue };
        for (i, segment) in dataset.ways[way as usize].nodes.windows(2).enumerate() {
            let (distance, _) = osm::distance_to_segment(pointer, dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
            if distance <= tolerance && best.is_none_or(|best| distance < best.0) {
                best = Some((distance, way, i));
            }
        }
    }
    best.map(|(_, way, segment)| (way, segment))
}

/// End points of segment `segment` of `way`.
fn segment_ends(dataset: &DataSet, way: u32, segment: usize) -> ([f64; 2], [f64; 2]) {
    let nodes = &dataset.ways[way as usize].nodes;
    (dataset.nodes[nodes[segment] as usize].pos, dataset.nodes[nodes[segment + 1] as usize].pos)
}

/// JOSM's extrude mode: drag a segment perpendicular to itself; on release it is extruded into a rectangle
/// (Ctrl: the segment is moved instead).
fn extrude_mode(app: &mut App, ui: &Ui, response: &egui::Response) {
    let Some(layer_index) = app.active else { return };
    if response.drag_started_by(PointerButton::Primary) {
        let press = ui.input(|input| input.pointer.press_origin()).unwrap_or_default();
        if let Some((way, segment)) = segment_under(&app.layers[layer_index].dataset, &app.view, press) {
            app.map.drag = Drag::Extrude { way, segment, start: app.view.latlon_to_mercator(press), offset: [0.0, 0.0] };
        }
    }
    let pointer = response.interact_pointer_pos().map(|at| app.view.latlon_to_mercator(at));
    if let (Drag::Extrude { way, segment, start, offset }, Some(pointer)) = (&mut app.map.drag, pointer) {
        let dataset = &app.layers[layer_index].dataset;
        let (a, b) = segment_ends(dataset, *way, *segment);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if length > 0.0 {
            // the pointer's move, kept along the segment's normal
            let normal = [-(b[1] - a[1]) / length, (b[0] - a[0]) / length];
            let push = (pointer[0] - start[0]) * normal[0] + (pointer[1] - start[1]) * normal[1];
            *offset = [normal[0] * push, normal[1] * push];
            app.map.measure = Some(tr!("dist. {length} m", length = i18n::format_decimal(push.abs() / osm::mercator_scale_factor(a), 1)));
        }
    }
    if response.drag_stopped_by(PointerButton::Primary) {
        if let Drag::Extrude { way, segment, offset, .. } = std::mem::take(&mut app.map.drag) {
            app.map.measure = None;
            // under a pixel: a click, not an extrusion
            if offset[0].hypot(offset[1]) >= app.view.mercator_metres_per_point() {
                let translate = ui.input(|input| input.modifiers.command);
                let name = if translate { tr!("Move segment") } else { tr!("Extrude") };
                app.layers[layer_index].selection = vec![Primitive::Way(way)];
                app.op(name, |edit, _| osm::tools::extrude(edit, way, segment, offset, translate));
            }
        }
    }
}

/// The segment under the pointer, or the extrusion being dragged.
fn extrude_preview(app: &App, painter: &egui::Painter, hover_pos: Option<Pos2>) {
    let Some(layer) = app.layer() else { return };
    let stroke = Stroke::new(2.0_f32, SEL);
    match app.map.drag {
        Drag::Extrude { way, segment, offset, .. } => {
            let (a, b) = segment_ends(&layer.dataset, way, segment);
            let pushed = |p: [f64; 2]| app.view.to_screen([p[0] + offset[0], p[1] + offset[1]]);
            painter.add(Shape::line(vec![app.view.to_screen(a), pushed(a), pushed(b), app.view.to_screen(b)], stroke));
        }
        Drag::None => {
            if let Some((way, segment)) = hover_pos.and_then(|at| segment_under(&layer.dataset, &app.view, at)) {
                let (a, b) = segment_ends(&layer.dataset, way, segment);
                painter.line_segment([app.view.to_screen(a), app.view.to_screen(b)], stroke);
            }
        }
        _ => {}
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
                let (min, max) = (app.view.latlon_to_mercator(screen_rect.left_bottom()), app.view.latlon_to_mercator(screen_rect.right_top()));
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
    let stroke = Stroke::new(1.0_f32, color);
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
    painter.rect(box_rect, 3.0, crate::theme::BAR, Stroke::new(1.0_f32, crate::theme::GROUP_SEP), egui::StrokeKind::Inside);
    painter.galley(box_rect.min + egui::vec2(8.0, 3.0), galley, crate::theme::WEAK);
}

fn way_screen_points(dataset: &DataSet, view: &View, way: u32) -> Vec<Pos2> {
    dataset.ways[way as usize].nodes.iter().map(|&node| view.to_screen(dataset.nodes[node as usize].pos)).collect()
}

/// Like JOSM: diagonal hatching over what lies outside the downloaded areas, where the data may be missing.
/// Nothing for data without downloaded areas (a file saved without bounds).
fn hatch_outside_downloaded(painter: &egui::Painter, view: &View, downloaded: &[[f64; 4]]) {
    const SPACING: f32 = 18.0;
    if downloaded.is_empty() {
        return;
    }
    let clip = painter.clip_rect();
    let areas: Vec<Rect> = downloaded.iter().map(|area| Rect::from_two_pos(view.to_screen([area[0], area[1]]), view.to_screen([area[2], area[3]]))).collect();
    let stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(190, 190, 40, 110));
    // lines x + y = c going up to the right; along each, the x ranges inside a downloaded area are left bare
    let mut line_sum = ((clip.min.x + clip.min.y) / SPACING).floor() * SPACING;
    while line_sum <= clip.max.x + clip.max.y {
        let on_screen = ((clip.min.x).max(line_sum - clip.max.y), clip.max.x.min(line_sum - clip.min.y));
        if on_screen.0 < on_screen.1 {
            let inside: Vec<(f32, f32)> = areas.iter().map(|area| (area.min.x.max(line_sum - area.max.y), area.max.x.min(line_sum - area.min.y))).collect();
            for (from_x, to_x) in uncovered_spans(on_screen, inside) {
                painter.line_segment([Pos2::new(from_x, line_sum - from_x), Pos2::new(to_x, line_sum - to_x)], stroke);
            }
        }
        line_sum += SPACING;
    }
}

/// The parts of `range` that none of `covered` overlaps (empty or reversed spans are ignored).
fn uncovered_spans(range: (f32, f32), mut covered: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    covered.retain(|span| span.0 < span.1);
    covered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut spans = Vec::new();
    let mut start = range.0;
    for (from, to) in covered {
        if from > start {
            spans.push((start, from.min(range.1)));
        }
        start = start.max(to);
        if start >= range.1 {
            return spans;
        }
    }
    spans.push((start, range.1));
    spans
}

/// 3D building editing: buildings outside the edited one that move with the nodes being dragged (party walls).
fn party_walls(app: &App, painter: &egui::Painter) {
    let (Some(_), Drag::Move { nodes, .. }, Some(layer)) = (&app.edit3d, &app.map.drag, app.layer()) else { return };
    let dragged: Vec<u32> = nodes.iter().map(|(node, _)| *node).collect();
    for way in crate::edit3d::map_neighbours(&layer.dataset, &dragged) {
        let points: Vec<Pos2> = layer.dataset.ways[way as usize].nodes.iter().map(|&node| app.view.to_screen(layer.dataset.nodes[node as usize].pos)).collect();
        painter.add(egui::Shape::line(points, egui::Stroke::new(3.0, egui::Color32::from_rgb(0xFF, 0x8C, 0x00))));
    }
}

fn overlays(app: &App, painter: &egui::Painter, hover_pos: Option<Pos2>) {
    let Some(layer) = app.layer().filter(|layer| layer.visible) else { return };
    let (dataset, view) = (&layer.dataset, &app.view);
    hatch_outside_downloaded(painter, view, &dataset.bounds);
    let visible_bbox = view.visible();
    let on_screen = |prim: Primitive| dataset.prim_bbox(prim).is_some_and(|b| !(b[2] < visible_bbox[0] || b[0] > visible_bbox[2] || b[3] < visible_bbox[1] || b[1] > visible_bbox[3]));
    if let Some(hovered) = app.map.hover.filter(|hovered| !layer.selection.contains(hovered)) {
        match hovered {
            Primitive::Way(way) => {
                painter.add(Shape::line(way_screen_points(dataset, view, way), Stroke::new(1.0_f32, HOVER)));
            }
            Primitive::Node(node) => {
                painter.rect_stroke(Rect::from_center_size(view.to_screen(dataset.nodes[node as usize].pos), egui::vec2(9.0, 9.0)), 0.0, Stroke::new(1.0_f32, HOVER), egui::StrokeKind::Middle);
            }
            Primitive::Relation(_) => {}
        }
    }
    if view.mercator_metres_per_point() < VIRTUAL_NODES_MAX_METRES_PER_POINT {
        let selected: ahash::AHashSet<Primitive> = layer.selection.iter().copied().collect();
        for prim in dataset.query(visible_bbox).filter(|prim| !selected.contains(prim)) {
            let Primitive::Way(way) = prim else { continue };
            for segment in way_screen_points(dataset, view, way).windows(2) {
                if (segment[1] - segment[0]).length() >= VIRTUAL_NODE_MIN_LENGTH {
                    draw_plus(painter, segment[0].lerp(segment[1], 0.5), Color32::from_rgba_unmultiplied(235, 235, 200, 190));
                }
            }
        }
    }
    let mut selected_way_nodes: Vec<u32> = Vec::new();
    for &prim in layer.selection.iter().filter(|&&prim| on_screen(prim)) {
        match prim {
            Primitive::Way(way) => {
                let points = way_screen_points(dataset, view, way);
                painter.add(Shape::line(points.clone(), Stroke::new(4.5_f32, Color32::WHITE)));
                painter.add(Shape::line(points.clone(), Stroke::new(2.5_f32, SEL)));
                selected_way_nodes.extend(&dataset.ways[way as usize].nodes);
                draw_direction_arrows(painter, &points);
                for segment in points.windows(2) {
                    if (segment[1] - segment[0]).length() >= SELECTED_VIRTUAL_NODE_MIN_LENGTH {
                        draw_plus(painter, segment[0].lerp(segment[1], 0.5), Color32::from_gray(230));
                    }
                }
            }
            Primitive::Node(node) => {
                painter.rect_filled(Rect::from_center_size(view.to_screen(dataset.nodes[node as usize].pos), egui::vec2(8.0, 8.0)), 0.0, SEL);
            }
            Primitive::Relation(_) => {}
        }
    }
    if view.mercator_metres_per_point() < 4.0 {
        for node in selected_way_nodes {
            painter.rect_filled(Rect::from_center_size(view.to_screen(dataset.nodes[node as usize].pos), egui::vec2(5.0, 5.0)), 0.0, SEL);
        }
    }
    if let (Drag::RubberBand { lasso, .. }, Mode::Lasso) = (&app.map.drag, app.mode) {
        let outline = lasso.iter().copied().chain(hover_pos).collect::<Vec<Pos2>>();
        // segment by segment: a joined closed line draws long spikes where it turns back on itself, as it
        // does while the region is still a thin sliver
        for (i, &from) in outline.iter().enumerate() {
            painter.line_segment([from, outline[(i + 1) % outline.len()]], Stroke::new(1.0_f32, Color32::WHITE));
        }
    } else if let (Drag::RubberBand { start, .. } | Drag::ZoomBox { start }, Some(hover)) = (&app.map.drag, hover_pos) {
        let box_rect = Rect::from_two_pos(*start, hover);
        painter.rect(box_rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18), Stroke::new(1.0_f32, Color32::WHITE), egui::StrokeKind::Middle);
    }
    if let (Mode::Draw | Mode::BuildingPart, Some(last), Some(hover)) = (app.mode, app.map.last_drawn_node, hover_pos) {
        let from = view.to_screen(dataset.nodes[last as usize].pos);
        painter.add(Shape::dashed_line(&[from, hover], Stroke::new(1.5_f32, Color32::from_rgb(255, 230, 120)), 6.0, 4.0));
    }
    crate::building3d::hints(app, painter);
}

pub fn map_ui(app: &mut App, ui: &mut Ui) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    app.view.rect = rect;
    app.view.pixels_per_point = ui.ctx().pixels_per_point();
    if response.clicked() || response.drag_started_by(PointerButton::Primary) {
        app.tags.unselect_rows();
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, style::background());
    if let (Some(source_index), true) = (app.imagery.active, app.imagery.visible) {
        let opacity = app.imagery.opacity;
        app.imagery.draw(ui.ctx(), &painter, &app.view, source_index, opacity);
    }

    let hover_pos = response.hover_pos();
    app.map.mouse = hover_pos.map(|pos| app.view.latlon_to_mercator(pos));
    if let Some(at) = hover_pos {
        let dragging = !matches!(app.map.drag, Drag::None);
        Navigation::read(ui).apply_to(&mut app.view, at, dragging);
    }
    if response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle) {
        app.view.pan_points(response.drag_delta());
    }
    if let Some(key) = app.colour_pick {
        if response.clicked_by(PointerButton::Primary) {
            app.colour_pick = None;
            let at = app.view.latlon_to_mercator(response.interact_pointer_pos().unwrap());
            match app.imagery.colour_at(&app.view, at) {
                Some([red, green, blue]) => {
                    let value = format!("#{red:02x}{green:02x}{blue:02x}");
                    app.op(tr!("Colour from imagery"), |edit, selection| {
                        let buildings = crate::building3d::targets(edit.dataset(), selection);
                        if buildings.is_empty() {
                            return Err(tr!("Select a building or a building part (map or 3D)").into());
                        }
                        for building in buildings {
                            edit.set_tag(building, key, Some(&value));
                        }
                        Ok(())
                    });
                }
                None => app.error(tr!("No imagery tile under the pointer: show imagery and let it load")),
            }
        } else if response.clicked_by(PointerButton::Secondary) || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            app.colour_pick = None;
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
    }
    let measuring_lean = app.colour_pick.is_none() && crate::lean::map_input(app, ui, &response);
    let pointer_on_notes = app.colour_pick.is_none() && !measuring_lean && crate::notes::map_input(app, ui, &response);
    // a hidden layer is not edited blind: only the modes that leave the data alone still work
    let editing_hidden_layer = app.layer().is_some_and(|layer| !layer.visible) && !matches!(app.mode, Mode::Zoom | Mode::Measure);
    if editing_hidden_layer && response.clicked_by(PointerButton::Primary) && !pointer_on_notes && !measuring_lean {
        app.info(tr!("The active layer is hidden: show it in the Layers panel to edit it"));
    }
    match app.mode {
        _ if app.colour_pick.is_some() || measuring_lean || pointer_on_notes || editing_hidden_layer => {}
        Mode::Select | Mode::Lasso => select_mode(app, ui, &response),
        Mode::Measure => app.measurement_mode(&response),
        Mode::Draw | Mode::BuildingPart => draw_mode(app, &response),
        Mode::Zoom => zoom_mode(app, ui, &response),
        Mode::Building => app.building_mode(&response),
        Mode::Extrude => extrude_mode(app, ui, &response),
        Mode::ImproveWay => improve_way_mode(app, ui, &response),
    }
    app.map.hover = None;
    app.map.hover_text = None;
    if pointer_on_notes {
        app.map.hover_text = hover_pos.and_then(|at| crate::notes::hover_text(app, at));
    } else if let (Some(at), Some(layer_index), Drag::None) = (hover_pos, app.active.filter(|&layer_index| app.layers[layer_index].visible), &app.map.drag) {
        let layer = &app.layers[layer_index];
        if let Some(&prim) = pick(&layer.dataset, &app.view, at, &layer.selection).first() {
            app.map.hover_text = Some(describe(&layer.dataset, &app.presets, prim));
            app.map.hover = Some(prim);
        }
    }

    crate::gpx::draw(&painter, &app.view, &app.gpx_layers);
    if let (Some(map2d), Some(render_state)) = (app.map2d.as_mut(), app.render_state.as_ref()) {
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
    if let Some(layer) = app.active.map(|index| &app.layers[index]).filter(|layer| layer.visible) {
        crate::labels::draw(&painter, &app.view, layer, &mut app.symbol_cache);
    }
    overlays(app, &painter, hover_pos);
    crate::lean::draw(app, &painter, hover_pos);
    crate::notes::draw(app, &painter);
    party_walls(app, &painter);
    level_filter(app, ui, rect);
    crate::measurement::draw_path(app, &painter);
    if app.mode == Mode::Building {
        app.building_preview(&painter, hover_pos);
    }
    if app.mode == Mode::Extrude {
        extrude_preview(app, &painter, hover_pos);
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
        let (node_count, way_count): (usize, usize) = app.layers.iter().map(|layer| (layer.dataset.nodes.len(), layer.dataset.ways.len())).fold((0, 0), |sum, counts| (sum.0 + counts.0, sum.1 + counts.1));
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
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, crate::keymap::with_local_key_names(tr!("Open an .osm file (Ctrl+O) or create a new layer (Ctrl+N)")), egui::FontId::proportional(15.0), crate::theme::WEAK);
    }
    let cursor = match (app.mode, &app.map.drag) {
        _ if app.colour_pick.is_some() || app.lean_pick.is_some() || matches!(app.notes.new_note, Some(crate::notes::NewNote::Placing)) => egui::CursorIcon::Crosshair,
        _ if pointer_on_notes => egui::CursorIcon::PointingHand,
        (_, Drag::Move { .. }) => egui::CursorIcon::Grabbing,
        (Mode::Draw | Mode::Building | Mode::BuildingPart | Mode::Measure, _) => egui::CursorIcon::Crosshair,
        (Mode::Extrude, Drag::Extrude { .. }) => egui::CursorIcon::Grabbing,
        (Mode::Zoom, _) => egui::CursorIcon::ZoomIn,
        _ if app.map.hover.is_some() => egui::CursorIcon::PointingHand,
        _ => egui::CursorIcon::Default,
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(cursor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Event;

    #[test]
    fn hatching_skips_downloaded_spans() {
        assert_eq!(uncovered_spans((0.0, 100.0), vec![]), [(0.0, 100.0)]);
        assert_eq!(uncovered_spans((0.0, 100.0), vec![(60.0, 80.0), (10.0, 30.0), (20.0, 40.0)]), [(0.0, 10.0), (40.0, 60.0), (80.0, 100.0)]);
        assert_eq!(uncovered_spans((0.0, 100.0), vec![(-5.0, 120.0)]), []);
        // a line that misses an area gives a reversed span: no gap
        assert_eq!(uncovered_spans((0.0, 100.0), vec![(70.0, 50.0)]), [(0.0, 100.0)]);
    }

    #[test]
    fn unselected_way_midpoint_is_a_virtual_node() {
        let mut dataset = DataSet::new();
        let mut edit = dataset.edit();
        let (a, b) = (edit.add_node([0.0, 0.0], Tags::default()), edit.add_node([100.0, 0.0], Tags::default()));
        let way = edit.add_way(vec![a, b], Tags::default());
        edit.commit("way");
        // 100 m at ~0.6 m per point: a ~170-point segment, long enough for its "+"
        let view = View { center: [50.0, 0.0], zoom_step: 36.0, ..View::default() };
        let midpoint = view.to_screen([50.0, 0.0]);
        assert_eq!(virtual_node_under(&dataset, &view, &[], midpoint), Some((way, 1, [50.0, 0.0])));
        assert_eq!(virtual_node_under(&dataset, &view, &[], midpoint + egui::vec2(0.0, 20.0)), None);
        // zoomed out, unselected ways have no virtual nodes
        let far = View { zoom_step: 20.0, ..view.clone() };
        assert_eq!(virtual_node_under(&dataset, &far, &[], far.to_screen([50.0, 0.0])), None);
    }

    /// A 100 m way of three nodes and a lone node, in the select mode.
    fn app_with_a_way(zoom_step: f64) -> crate::app::test_app::TestApp {
        let mut rosm = crate::app::test_app::TestApp::start(&crate::app::test_app::Settings::default());
        rosm.app.splash = None;
        rosm.app.ensure_layer();
        let mut edit = rosm.app.layer_mut().unwrap().dataset.edit();
        let nodes = [[0.0, 0.0], [50.0, 20.0], [100.0, 0.0]].map(|position| edit.add_node(position, Tags::default()));
        edit.add_way(nodes.to_vec(), Tags::default());
        edit.add_node([50.0, -20.0], Tags::default());
        edit.commit("test");
        rosm.frame(Vec::new());
        rosm.app.view.center = [50.0, 0.0];
        rosm.app.view.zoom_step = zoom_step;
        rosm
    }

    fn drag(rosm: &mut crate::app::test_app::TestApp, from: Pos2, to: Pos2) {
        let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        rosm.frame(vec![Event::PointerMoved(from)]);
        rosm.frame(vec![button(from, true)]);
        for step in 1..=8 {
            rosm.frame(vec![Event::PointerMoved(from.lerp(to, step as f32 / 8.0))]);
        }
        rosm.frame(vec![button(to, false)]);
        rosm.frame(Vec::new());
    }

    #[test]
    fn area_selection_takes_nodes_at_any_zoom() {
        // 30: 4.8 m per point, nothing but the ways is drawn; 35: no way nodes yet; 39: everything is drawn
        for zoom_step in [30.0, 35.0, 39.0] {
            let mut rosm = app_with_a_way(zoom_step);
            let view = rosm.app.view.clone();
            drag(&mut rosm, view.to_screen([-15.0, 45.0]), view.to_screen([115.0, -45.0]));
            let everything = [Primitive::Node(0), Primitive::Node(1), Primitive::Node(2), Primitive::Node(3), Primitive::Way(0)];
            assert_eq!(rosm.app.layer().unwrap().selection, everything, "zoom step {zoom_step}");
        }
    }

    #[test]
    fn area_selection_ends_over_a_note() {
        let mut rosm = app_with_a_way(39.0);
        let view = rosm.app.view.clone();
        let end = [115.0, -45.0];
        rosm.app.notes.visible = true;
        let (lat, lon) = osm::mercator_to_latlon(end);
        rosm.app.notes.notes.push(api::Note { id: 1, lat, lon, open: true, comments: Vec::new() });
        drag(&mut rosm, view.to_screen([-15.0, 45.0]), view.to_screen(end));
        assert_eq!(rosm.app.layer().unwrap().selection.len(), 5);
    }

    #[test]
    fn two_fingers_move_the_map_and_a_pinch_zooms_under_the_pointer() {
        let mut rosm = app_with_a_way(36.0);
        let node_on_screen = |rosm: &crate::app::test_app::TestApp| rosm.app.view.to_screen([0.0, 0.0]);
        let before = node_on_screen(&rosm);
        rosm.frame(vec![Event::PointerMoved(before)]);
        let scroll = |x, y| Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(x, y), modifiers: Modifiers::NONE, phase: egui::TouchPhase::Move };
        rosm.frame(vec![scroll(30.0, -12.0)]);
        rosm.frame(vec![scroll(-30.0, 12.0), scroll(5.0, 7.0)]);
        assert!((node_on_screen(&rosm) - before - egui::vec2(5.0, 7.0)).length() < 0.01);
        assert_eq!(rosm.app.view.zoom_step, 36.0);
        rosm.frame(vec![scroll(-5.0, -7.0)]);
        rosm.frame(vec![Event::Zoom(1.1)]);
        assert!((rosm.app.view.zoom_step - 36.0 - 2.0 * 1.1f64.log2()).abs() < 1e-4);
        assert!((node_on_screen(&rosm) - before).length() < 0.01);
    }
}
