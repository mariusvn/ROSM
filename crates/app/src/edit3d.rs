//! 3D building edit mode (PLAN.md, stage 18): the building parts of one building modelled in 3D, SketchUp-like.
//! The main viewport shows this mode's own 3D view (its camera, scene and render target, on the shared renderer);
//! the 2D map takes the place of the 3D View panel. Only the edited building can change (`osm::EditScope`): the
//! filters grey everything else out in 2D and a commit that reaches outside is rolled back.
//!
//! The building's outline is never written by the mode: it is drawn as its envelope (footprint × height, flat top,
//! edges only), the space parts are built in. Tool 1 drags the top or the bottom of a part; tool 2 draws a
//! rectangle on the floor or on a flat top, then its height.

use crate::app::App;
use crate::render3d::{self as r3, GpuMesh, RenderOptions, RenderTarget, Renderer3d, Viewpoint, look_at, normalize, perspective};
use crate::view3d::{Camera, FIELD_OF_VIEW, ray_hit};
use ahash::AHashSet;
use b3d::mesher::{self, Local};
use b3d::roofs::{self, Point2};
use b3d::{Scene, SceneBuilder};
use egui::{Color32, Key, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use i18n::tr;
use osm::{DataSet, EditScope, Kind, Member, Primitive, Tags};

const ENVELOPE: u32 = 0x22C3E6;
const ENVELOPE_COLOUR: Color32 = Color32::from_rgb(0x22, 0xC3, 0xE6);
const UNCOVERED: u32 = 0xE0703A;
const REFUSED_COLOUR: Color32 = Color32::from_rgb(0xF0, 0x5A, 0x4F);
const HOVER_COLOUR: Color32 = Color32::from_rgb(0xFF, 0xD2, 0x4A);
/// Buildings this far around the edited one are shown (and snapped to).
const CONTEXT_MARGIN_METRES: f64 = 150.0;
/// Ceiling of a building tagged with neither height nor levels.
const DEFAULT_CEILING: f64 = 10.0;
const HEIGHT_STEP: f64 = 0.5;
/// Thinnest part a gesture can make.
const MIN_THICKNESS: f64 = 0.1;
const SNAP_PIXELS: f32 = 10.0;
/// How close to the foot (or the flat top) of a wall the pointer grabs that edge.
const EDGE_GRAB_PIXELS: f32 = 8.0;
/// Hatch spacing of the uncovered floor, metres.
const HATCH_SPACING: f64 = 1.5;

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Push,
    Rectangle,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Handle {
    Top,
    Bottom,
}

/// A corner placed with the rectangle tool: local metres, and the node it was snapped onto.
#[derive(Clone, Copy)]
struct Corner {
    at: Point2,
    node: Option<u32>,
}

enum Gesture {
    /// Dragging the top or the bottom of a part; `value` is the height under the pointer.
    Height { part: Primitive, handle: Handle, anchor: [f64; 3], value: f64, limits: (f64, f64) },
    /// Rectangle tool: corners placed so far on the plane at `base` (the floor, or the flat top of `on_part`).
    Rectangle { corners: Vec<Corner>, base: f64, on_part: Option<Primitive> },
    /// The rectangle's footprint is closed: its top follows the pointer.
    RectangleTop { corners: [Corner; 4], base: f64, on_part: Option<Primitive>, top: f64 },
}

/// A part of the edited building, resolved in the scene's local frame.
struct PartShape {
    prim: Primitive,
    /// Footprints: outer ring (counter-clockwise) then holes.
    footprints: Vec<Vec<Vec<Point2>>>,
    min: f64,
    wall_top: f64,
    top: f64,
    flat: bool,
}

/// What the mode computes from the data once per edit: envelope, parts, coverage, snapping heights.
struct Model {
    data_version: u64,
    footprints: Vec<Vec<Vec<Point2>>>,
    ceiling: f64,
    ceiling_tagged: bool,
    parts: Vec<PartShape>,
    /// Share of the footprint under some part, 0..1.
    coverage: f64,
    /// Nodes of the outline and the parts, local metres: what rectangle corners snap to and reuse.
    nodes: Vec<(u32, Point2)>,
    /// Footprint edges of the outline and the parts, local metres.
    edges: Vec<(Point2, Point2)>,
}

pub struct Session {
    layer_uid: String,
    pub outline: Primitive,
    /// 2D view and 3D View panel state (open, collapsed) before the mode, put back at exit.
    previous_view: crate::view::View,
    previous_panel: (bool, bool),
    /// The 2D map is framed on the building the first time it is drawn in its new place.
    frame_map_pending: bool,
    pub tool: Tool,
    /// Heights move in 0.5 m steps when nothing closer snaps.
    pub height_steps: bool,
    gesture: Option<Gesture>,
    camera: Camera,
    camera_framed: bool,
    builder: SceneBuilder,
    scene: Option<Scene>,
    scene_key: Option<(u64, Vec<Primitive>, Option<(Vec<Primitive>, crate::building3d::Tags)>)>,
    model: Option<Model>,
    /// Bottom and top of every building of the scene, for snapping.
    scene_heights: Vec<f64>,
    renderer: Option<Renderer3d>,
    gpu_mesh: GpuMesh,
    render_target: Option<RenderTarget>,
    last_render: Option<(Camera, [u32; 2])>,
    mesh_uploaded: bool,
    ground_imagery: bool,
    ground_key: Option<(String, [i64; 4], [i64; 2])>,
    ground_pending: Option<(std::sync::mpsc::Receiver<Option<(Vec<u8>, [u32; 2], [f64; 4])>>, Local)>,
    /// Viewport of the last frame: keys are taken while the pointer is over it.
    viewport_rect: Rect,
    /// Mode keys pressed this frame (taken before the global shortcuts see them).
    keys: Vec<Key>,
    /// Problems found when leaving, shown until the user goes back or leaves anyway.
    exit_issues: Option<Vec<String>>,
    refused_edits_seen: u64,
}

// ---------- entering and leaving ----------

/// The building outline the mode would edit for this selection: one outline, or the outline of the selected parts.
pub fn outline_for(dataset: &DataSet, selection: &[Primitive]) -> Option<Primitive> {
    let mut outlines: Vec<Primitive> = Vec::new();
    for building in crate::building3d::targets(dataset, selection) {
        let outline = if mesher::is_part(dataset, building) { mesher::outline_of(dataset, building) } else { Some(building) };
        if let Some(outline) = outline.filter(|outline| !outlines.contains(outline)) {
            outlines.push(outline);
        }
    }
    match outlines[..] {
        [outline] if mesher::is_building(dataset, outline) && !mesher::is_part(dataset, outline) => Some(outline),
        _ => None,
    }
}

/// The outline, its parts, their ways and nodes, and the building relations: what the mode may change.
fn editable_set(dataset: &DataSet, outline: Primitive) -> AHashSet<Primitive> {
    let mut allowed: AHashSet<Primitive> = AHashSet::new();
    let add_area = |allowed: &mut AHashSet<Primitive>, area: Primitive| {
        allowed.insert(area);
        let ways: Vec<u32> = match area {
            Primitive::Way(way) => vec![way],
            Primitive::Relation(relation) => mesher::is_way_member(dataset, relation).collect(),
            Primitive::Node(_) => Vec::new(),
        };
        for way in ways {
            allowed.insert(Primitive::Way(way));
            allowed.extend(dataset.ways[way as usize].nodes.iter().map(|&node| Primitive::Node(node)));
        }
    };
    add_area(&mut allowed, outline);
    for part in mesher::parts_of(dataset, outline) {
        add_area(&mut allowed, part);
    }
    allowed.extend(building_relations(dataset, outline).into_iter().map(Primitive::Relation));
    allowed
}

fn building_relations(dataset: &DataSet, prim: Primitive) -> Vec<u32> {
    dataset.parent_relations(prim).into_iter().filter(|&relation| dataset.tag(Primitive::Relation(relation), "type") == Some("building")).collect()
}

pub fn enter(app: &mut App, outline: Primitive) {
    let Some(layer_index) = app.active else { return };
    let previous_panel = app.panels.open_state(crate::panels::PanelId::View3d);
    app.panels.show(crate::panels::PanelId::View3d);
    let layer = &mut app.layers[layer_index];
    let allowed = editable_set(&layer.dataset, outline);
    layer.dataset.edit_scope = Some(EditScope::new(&layer.dataset, allowed));
    layer.selection.retain(|&prim| prim == outline || mesher::is_part(&layer.dataset, prim));
    crate::filters::refresh();
    crate::panels::MAP_IN_VIEW3D_PLACE.store(true, std::sync::atomic::Ordering::Relaxed);
    app.mode = crate::app::Mode::Select;
    let mut builder = SceneBuilder::default();
    builder.hidden_outline = Some(outline);
    app.edit3d = Some(Session {
        layer_uid: layer.uid.clone(),
        outline,
        previous_view: app.view.clone(),
        previous_panel,
        frame_map_pending: true,
        tool: Tool::Push,
        height_steps: true,
        gesture: None,
        camera: Camera::default(),
        camera_framed: false,
        builder,
        scene: None,
        scene_key: None,
        model: None,
        scene_heights: Vec::new(),
        renderer: None,
        gpu_mesh: GpuMesh::default(),
        render_target: None,
        last_render: None,
        mesh_uploaded: false,
        ground_imagery: true,
        ground_key: None,
        ground_pending: None,
        viewport_rect: Rect::NOTHING,
        keys: Vec::new(),
        exit_issues: None,
        refused_edits_seen: layer.dataset.refused_edits,
    });
}

/// Leaves at once, without the exit check (the building is gone, or the user chose to leave).
fn leave(app: &mut App) {
    let Some(session) = app.edit3d.take() else { return };
    if let Some(layer) = app.layers.iter_mut().find(|layer| layer.uid == session.layer_uid) {
        layer.dataset.edit_scope = None;
    }
    crate::filters::refresh();
    crate::panels::MAP_IN_VIEW3D_PLACE.store(false, std::sync::atomic::Ordering::Relaxed);
    let rect = app.view.rect;
    app.view = session.previous_view;
    app.view.rect = rect;
    app.panels.set_open_state(crate::panels::PanelId::View3d, session.previous_panel);
    if let Some(render_state) = &app.render_state {
        if let Some(target) = &session.render_target {
            render_state.renderer.write().free_texture(&target.texture_id);
        }
    }
}

/// Leaves after the exit check: problems open a dialog instead.
fn request_exit(app: &mut App) {
    let issues = match (app.edit3d.as_ref(), app.layer()) {
        (Some(session), Some(layer)) => exit_issues(&layer.dataset, session),
        _ => Vec::new(),
    };
    match app.edit3d.as_mut() {
        Some(session) if !issues.is_empty() => session.exit_issues = Some(issues),
        _ => leave(app),
    }
}

/// Takes the mode's keys before the global shortcuts, while the pointer is over its viewport.
pub fn take_keys(app: &mut App, ctx: &egui::Context) {
    let Some(session) = app.edit3d.as_mut() else { return };
    session.keys.clear();
    let over_viewport = ctx.input(|input| input.pointer.hover_pos()).is_some_and(|pointer| session.viewport_rect.contains(pointer));
    if !over_viewport || session.exit_issues.is_some() {
        return;
    }
    ctx.input_mut(|input| {
        for key in [Key::Num1, Key::Num2, Key::F, Key::Escape] {
            if input.consume_key(egui::Modifiers::NONE, key) {
                session.keys.push(key);
            }
        }
    });
}

// ---------- the 2D map in the 3D View panel's place ----------

pub fn map_slot(app: &mut App, ui: &mut Ui, height: f32) {
    let size = Vec2::new(ui.available_width(), height.max(120.0));
    ui.allocate_ui(size, |ui| {
        ui.set_min_size(size);
        if app.edit3d.as_ref().is_some_and(|session| session.frame_map_pending) {
            let outline = app.edit3d.as_ref().unwrap().outline;
            let bbox = app.layer().and_then(|layer| layer.dataset.prim_bbox(outline));
            if let Some(bbox) = bbox {
                app.view.rect = Rect::from_min_size(ui.max_rect().min, size);
                let margin = ((bbox[2] - bbox[0]).max(bbox[3] - bbox[1]) * 0.3).max(5.0);
                app.view.fit([bbox[0] - margin, bbox[1] - margin, bbox[2] + margin, bbox[3] + margin]);
            }
            app.edit3d.as_mut().unwrap().frame_map_pending = false;
        }
        crate::map::map_ui(app, ui);
    });
}

// ---------- model ----------

fn number_tag(dataset: &DataSet, prim: Primitive, key: &str) -> Option<f64> {
    let value = b3d::s3db::length(dataset.tag(prim, key));
    (!value.is_nan()).then_some(value)
}

/// The envelope's height: the outline's height, else its levels × 3 m, else 10 m. Second: whether it is tagged.
pub fn ceiling_of(dataset: &DataSet, outline: Primitive) -> (f64, bool) {
    if let Some(height) = number_tag(dataset, outline, "height") {
        return (height, true);
    }
    let levels = b3d::s3db::number(dataset.tag(outline, "building:levels"));
    if !levels.is_nan() {
        return (levels * b3d::s3db::LEVEL, true);
    }
    (DEFAULT_CEILING, false)
}

/// Parts of the edited building: building:part areas the scope allows, near the outline.
fn editable_parts(dataset: &DataSet, outline: Primitive) -> Vec<Primitive> {
    let Some(scope) = &dataset.edit_scope else { return Vec::new() };
    let Some(bbox) = dataset.prim_bbox(outline) else { return Vec::new() };
    let margin = 50.0 * osm::mercator_scale_factor([bbox[0], bbox[1]]);
    mesher::areas_in(dataset, [bbox[0] - margin, bbox[1] - margin, bbox[2] + margin, bbox[3] + margin], |prim| {
        prim != outline && mesher::is_part(dataset, prim) && mesher::is_area(dataset, prim) && scope.allows(prim)
    })
}

fn local_footprints(dataset: &DataSet, prim: Primitive, local: &Local) -> Vec<Vec<Vec<Point2>>> {
    mesher::footprints(dataset, prim)
        .iter()
        .filter_map(|footprint| {
            let rings: Vec<Vec<Point2>> = footprint.iter().map(|ring| ring.iter().map(|&merc| local.of(merc)).collect::<Vec<Point2>>()).filter(|ring| ring.len() >= 3).collect();
            (!rings.is_empty()).then(|| {
                let mut rings = rings;
                rings[0] = roofs::ccw(std::mem::take(&mut rings[0]));
                rings
            })
        })
        .collect()
}

fn in_footprints(footprints: &[Vec<Vec<Point2>>], point: Point2) -> bool {
    footprints.iter().any(|rings| roofs::contains(rings, point))
}

fn build_model(dataset: &DataSet, outline: Primitive, local: &Local) -> Model {
    let footprints = local_footprints(dataset, outline, local);
    let (ceiling, ceiling_tagged) = ceiling_of(dataset, outline);
    let mut nodes: Vec<(u32, Point2)> = Vec::new();
    let mut edges: Vec<(Point2, Point2)> = Vec::new();
    let add_ways = |prim: Primitive, nodes: &mut Vec<(u32, Point2)>, edges: &mut Vec<(Point2, Point2)>| {
        let ways: Vec<u32> = match prim {
            Primitive::Way(way) => vec![way],
            Primitive::Relation(relation) => mesher::is_way_member(dataset, relation).collect(),
            Primitive::Node(_) => Vec::new(),
        };
        for way in ways {
            let way_nodes = &dataset.ways[way as usize].nodes;
            for pair in way_nodes.windows(2) {
                edges.push((local.of(dataset.nodes[pair[0] as usize].pos), local.of(dataset.nodes[pair[1] as usize].pos)));
            }
            for &node in way_nodes {
                if !nodes.iter().any(|(known, _)| *known == node) {
                    nodes.push((node, local.of(dataset.nodes[node as usize].pos)));
                }
            }
        }
    };
    add_ways(outline, &mut nodes, &mut edges);
    let mut parts = Vec::new();
    for prim in editable_parts(dataset, outline) {
        add_ways(prim, &mut nodes, &mut edges);
        let spec = mesher::spec(dataset, prim, None);
        let solids = mesher::solids(dataset, prim, &spec, local);
        let Some(first) = solids.first() else { continue };
        let (wall_top, top, flat) = (first.wall_top, solids.iter().map(|solid| solid.top()).fold(f64::MIN, f64::max), first.plan.height < 0.01);
        parts.push(PartShape { prim, footprints: solids.into_iter().map(|solid| solid.rings).collect(), min: spec.min_height, wall_top, top, flat });
    }
    let coverage = coverage(&footprints, &parts);
    Model { data_version: dataset.version, footprints, ceiling, ceiling_tagged, parts, coverage, nodes, edges }
}

fn bounds_2d(footprints: &[Vec<Vec<Point2>>]) -> [f64; 4] {
    let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for point in footprints.iter().flat_map(|rings| rings.iter().flatten()) {
        bounds = [bounds[0].min(point[0]), bounds[1].min(point[1]), bounds[2].max(point[0]), bounds[3].max(point[1])];
    }
    bounds
}

/// Share of the footprint covered by parts, sampled on a 64 × 64 grid.
fn coverage(footprints: &[Vec<Vec<Point2>>], parts: &[PartShape]) -> f64 {
    let bounds = bounds_2d(footprints);
    let (mut inside, mut covered) = (0u32, 0u32);
    for i in 0..64 {
        for j in 0..64 {
            let sample = [bounds[0] + (bounds[2] - bounds[0]) * (i as f64 + 0.5) / 64.0, bounds[1] + (bounds[3] - bounds[1]) * (j as f64 + 0.5) / 64.0];
            if in_footprints(footprints, sample) {
                inside += 1;
                if parts.iter().any(|part| in_footprints(&part.footprints, sample)) {
                    covered += 1;
                }
            }
        }
    }
    if inside == 0 { 1.0 } else { covered as f64 / inside as f64 }
}

/// Inside-intervals of a horizontal line y through the rings (even-odd), sorted.
fn crossings(rings: &[Vec<Point2>], y: f64) -> Vec<(f64, f64)> {
    let mut xs: Vec<f64> = Vec::new();
    for ring in rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if (a[1] > y) != (b[1] > y) {
                xs.push(a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect()
}

/// Intervals of `intervals` not covered by `holes`.
fn subtract_intervals(intervals: Vec<(f64, f64)>, holes: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut result = intervals;
    for &(hole_start, hole_end) in holes {
        result = result
            .into_iter()
            .flat_map(|(start, end)| {
                let mut pieces = Vec::new();
                if hole_start > start {
                    pieces.push((start, end.min(hole_start)));
                }
                if hole_end < end {
                    pieces.push((start.max(hole_end), end));
                }
                pieces.into_iter().filter(|(a, b)| b - a > 1e-6)
            })
            .collect();
    }
    result
}

/// Envelope edges and the hatch of the uncovered floor, as scene lines (hidden behind what is in front).
fn envelope_lines(model: &Model, mesh: &mut b3d::Mesh) {
    for rings in &model.footprints {
        for ring in rings {
            for i in 0..ring.len() {
                let (previous, a, b) = (ring[(i + ring.len() - 1) % ring.len()], ring[i], ring[(i + 1) % ring.len()]);
                mesh.line([a[0], a[1], 0.02], [b[0], b[1], 0.02], ENVELOPE);
                mesh.line([a[0], a[1], model.ceiling], [b[0], b[1], model.ceiling], ENVELOPE);
                if is_corner(previous, a, b) {
                    mesh.line([a[0], a[1], 0.02], [a[0], a[1], model.ceiling], ENVELOPE);
                }
            }
        }
    }
    // hatch lines at 45°: rotate the plan, scan horizontally, rotate back
    let rotate = |point: Point2, sign: f64| [(point[0] + sign * point[1]) * std::f64::consts::FRAC_1_SQRT_2, (point[1] - sign * point[0]) * std::f64::consts::FRAC_1_SQRT_2];
    let rotated = |footprints: &[Vec<Vec<Point2>>]| -> Vec<Vec<Vec<Point2>>> { footprints.iter().map(|rings| rings.iter().map(|ring| ring.iter().map(|&p| rotate(p, 1.0)).collect()).collect()).collect() };
    let outline = rotated(&model.footprints);
    let parts: Vec<Vec<Vec<Vec<Point2>>>> = model.parts.iter().map(|part| rotated(&part.footprints)).collect();
    let bounds = bounds_2d(&outline);
    let mut y = (bounds[1] / HATCH_SPACING).ceil() * HATCH_SPACING;
    while y < bounds[3] {
        let inside: Vec<(f64, f64)> = outline.iter().flat_map(|rings| crossings(rings, y)).collect();
        let covered: Vec<(f64, f64)> = parts.iter().flatten().flat_map(|rings| crossings(rings, y)).collect();
        for (start, end) in subtract_intervals(inside, &covered) {
            let (a, b) = (rotate([start, y], -1.0), rotate([end, y], -1.0));
            mesh.line([a[0], a[1], 0.03], [b[0], b[1], 0.03], UNCOVERED);
        }
        y += HATCH_SPACING;
    }
}

/// A visible corner between two footprint sides (round towers get no vertical line at each node).
fn is_corner(previous: Point2, a: Point2, b: Point2) -> bool {
    let (x1, y1, x2, y2) = (a[0] - previous[0], a[1] - previous[1], b[0] - a[0], b[1] - a[1]);
    let length_product = x1.hypot(y1) * x2.hypot(y2);
    length_product > 1e-9 && (x1 * x2 + y1 * y2) / length_product < 20f64.to_radians().cos()
}

// ---------- exit check ----------

fn ring_area(ring: &[Point2]) -> f64 {
    roofs::area(ring).abs()
}

fn exit_issues(dataset: &DataSet, session: &Session) -> Vec<String> {
    let Some(local) = session.builder.local else { return Vec::new() };
    let model = build_model(dataset, session.outline, &local);
    let fmt = |metres: f64| b3d::quick::fmt(metres);
    let name = |prim: Primitive| format!("{} {}", prim.kind().name(), dataset.meta(prim).id);
    let mut issues: Vec<String> = Vec::new();
    if model.coverage < 0.995 {
        issues.push(tr!("The parts cover {percent} % of the footprint: renderers that follow Simple 3D Buildings leave the rest empty", percent = format!("{:.0}", model.coverage * 100.0)).to_string());
    }
    if !model.ceiling_tagged {
        issues.push(tr!("The building has neither height nor building:levels").to_string());
    }
    let highest = model.parts.iter().map(|part| part.top).fold(0.0, f64::max);
    if model.ceiling_tagged && highest < model.ceiling - 0.25 {
        issues.push(tr!("No part reaches the building's height ({height} m)", height = fmt(model.ceiling)).to_string());
    }
    for part in &model.parts {
        if part.top > model.ceiling + 0.05 {
            issues.push(tr!("{part} is above the building's height", part = name(part.prim)).to_string());
        }
        let area: f64 = part.footprints.iter().map(|rings| ring_area(&rings[0])).sum();
        if part.top - part.min < MIN_THICKNESS || area < 0.1 {
            issues.push(tr!("{part} has no volume", part = name(part.prim)).to_string());
        }
        let outside = part.footprints.iter().flat_map(|rings| rings[0].iter()).any(|&point| !in_or_on_footprints(&model.footprints, point));
        if outside {
            issues.push(tr!("{part} is outside the footprint", part = name(part.prim)).to_string());
        }
        let levels = b3d::s3db::number(dataset.tag(part.prim, "building:levels"));
        if levels >= 1.0 {
            let per_level = (part.wall_top - part.min) / levels;
            if !(1.5..=10.0).contains(&per_level) {
                issues.push(tr!("{part}: {levels} levels for {height} m of walls", part = name(part.prim), levels = levels, height = fmt(part.wall_top - part.min)).to_string());
            }
        }
    }
    for (i, a) in model.parts.iter().enumerate() {
        for b in &model.parts[i + 1..] {
            if a.min.max(b.min) + 0.05 < a.top.min(b.top) && plans_overlap(&a.footprints, &b.footprints) {
                issues.push(tr!("{first} and {second} overlap", first = name(a.prim), second = name(b.prim)).to_string());
            }
        }
    }
    issues
}

/// Inside the footprint or within 2 cm of its edge (corners snapped onto it).
fn in_or_on_footprints(footprints: &[Vec<Vec<Point2>>], point: Point2) -> bool {
    in_footprints(footprints, point)
        || footprints.iter().flatten().any(|ring| (0..ring.len()).any(|i| distance_to_segment(point, ring[i], ring[(i + 1) % ring.len()]) < 0.02))
}

fn distance_to_segment(point: Point2, a: Point2, b: Point2) -> f64 {
    osm::distance_to_segment(point, a, b).0
}

/// Two plans share some area: sampled inside each (points 5 cm in from the edges count).
fn plans_overlap(a: &[Vec<Vec<Point2>>], b: &[Vec<Vec<Point2>>]) -> bool {
    let strictly_inside = |footprints: &[Vec<Vec<Point2>>], point: Point2| {
        in_footprints(footprints, point) && footprints.iter().flatten().all(|ring| (0..ring.len()).all(|i| distance_to_segment(point, ring[i], ring[(i + 1) % ring.len()]) > 0.05))
    };
    let samples = |footprints: &[Vec<Vec<Point2>>]| -> Vec<Point2> {
        let bounds = bounds_2d(footprints);
        (0..16).flat_map(|i| (0..16).map(move |j| [bounds[0] + (bounds[2] - bounds[0]) * (i as f64 + 0.5) / 16.0, bounds[1] + (bounds[3] - bounds[1]) * (j as f64 + 0.5) / 16.0])).collect()
    };
    samples(a).into_iter().any(|point| strictly_inside(a, point) && strictly_inside(b, point)) || samples(b).into_iter().any(|point| strictly_inside(b, point) && strictly_inside(a, point))
}

// ---------- camera, rays and projection ----------

struct Projection {
    view_projection: r3::Mat4,
    rect: Rect,
    eye: [f32; 3],
    basis: [[f32; 3]; 3],
}

impl Projection {
    fn new(camera: &Camera, rect: Rect) -> Self {
        let aspect = rect.width() / rect.height().max(1.0);
        let eye = camera.eye();
        let view_projection = r3::mat_mul(&perspective(FIELD_OF_VIEW, aspect, 0.3, 1e6), &look_at(eye, camera.target, [0.0, 0.0, 1.0]));
        Projection { view_projection, rect, eye, basis: camera.basis() }
    }

    fn project(&self, point: [f64; 3]) -> Option<Pos2> {
        let p = [point[0] as f32, point[1] as f32, point[2] as f32, 1.0];
        let clip: Vec<f32> = (0..4).map(|row| (0..4).map(|k| self.view_projection[k][row] * p[k]).sum()).collect();
        (clip[3] > 1e-4).then(|| egui::pos2(self.rect.center().x + clip[0] / clip[3] * self.rect.width() / 2.0, self.rect.center().y - clip[1] / clip[3] * self.rect.height() / 2.0))
    }

    /// Ray from the eye through a screen point (unit direction).
    fn ray(&self, pointer: Pos2) -> ([f32; 3], [f32; 3]) {
        let (ndc_x, ndc_y) = ((pointer.x - self.rect.center().x) / (self.rect.width() / 2.0), (self.rect.center().y - pointer.y) / (self.rect.height() / 2.0));
        let [right, up, forward] = self.basis;
        let (half_fov_tan, aspect) = ((FIELD_OF_VIEW / 2.0).tan(), self.rect.width() / self.rect.height().max(1.0));
        (self.eye, normalize([0, 1, 2].map(|i| forward[i] + right[i] * ndc_x * half_fov_tan * aspect + up[i] * ndc_y * half_fov_tan)))
    }

    /// Screen points per metre along the vertical at `point` (0 when looking straight down at it).
    fn vertical_scale(&self, point: [f64; 3]) -> f32 {
        match (self.project(point), self.project([point[0], point[1], point[2] + 1.0])) {
            (Some(a), Some(b)) => (b - a).length(),
            _ => 0.0,
        }
    }

    /// Height on the vertical line through `anchor` closest to the pointer's ray; None when the ray runs along it.
    fn height_on_vertical(&self, anchor: [f64; 3], pointer: Pos2) -> Option<f64> {
        let (origin, direction) = self.ray(pointer);
        let (origin, direction) = (origin.map(|v| v as f64), direction.map(|v| v as f64));
        let w0 = [anchor[0] - origin[0], anchor[1] - origin[1], anchor[2] - origin[2]];
        // closest points between the line anchor + t·z and the ray origin + s·direction
        let b = direction[2];
        let denominator = 1.0 - b * b;
        if denominator < 1e-3 {
            return None;
        }
        let (d, e) = (w0[2], direction[0] * w0[0] + direction[1] * w0[1] + direction[2] * w0[2]);
        let t = (b * e - d) / denominator;
        Some(anchor[2] + t)
    }

    /// Where the pointer's ray meets the horizontal plane at height `z`.
    fn on_plane(&self, pointer: Pos2, z: f64) -> Option<Point2> {
        let (origin, direction) = self.ray(pointer);
        if direction[2].abs() < 1e-5 {
            return None;
        }
        let s = (z - origin[2] as f64) / direction[2] as f64;
        (s > 0.0).then(|| [origin[0] as f64 + direction[0] as f64 * s, origin[1] as f64 + direction[1] as f64 * s])
    }
}

/// The building's bounds in the scene, as a box for framing.
fn frame_box(model: &Model) -> [f32; 6] {
    let bounds = bounds_2d(&model.footprints);
    let top = model.parts.iter().map(|part| part.top).fold(model.ceiling, f64::max);
    [bounds[0] as f32, bounds[1] as f32, 0.0, bounds[2] as f32, bounds[3] as f32, top as f32]
}

fn fit(camera: &mut Camera, bounds: [f32; 6]) {
    camera.target = [(bounds[0] + bounds[3]) / 2.0, (bounds[1] + bounds[4]) / 2.0, (bounds[2] + bounds[5]) / 3.0];
    let radius = ((bounds[3] - bounds[0]).powi(2) + (bounds[4] - bounds[1]).powi(2) + (bounds[5] - bounds[2]).powi(2)).sqrt() / 2.0;
    camera.distance = (radius / (FIELD_OF_VIEW / 2.0).sin() * 1.1).max(8.0);
}

// ---------- hover ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Face {
    Top,
    Bottom,
    Wall,
}

#[derive(Clone, Copy)]
struct Hover {
    part: Primitive,
    face: Face,
    point: [f64; 3],
    /// The face is a flat top (rectangles can be drawn on it).
    flat_top: bool,
}

/// What the pointer is over: an editable part's face (None for the floor, the sky or another building).
fn hover_at(scene: &Scene, model: &Model, projection: &Projection, pointer: Pos2) -> Option<Hover> {
    let (origin, direction) = projection.ray(pointer);
    let building_triangles = scene.start.last().copied().unwrap_or(0) as usize;
    let (distance, triangle) = ray_hit(&scene.mesh.tri, origin, direction, building_triangles)?;
    let part = scene.owner_of(triangle as u32)?;
    let shape = model.parts.iter().find(|shape| shape.prim == part)?;
    let normal_z = scene.mesh.tri[triangle * 3 * b3d::TRI_STRIDE + 5];
    let point = [0, 1, 2].map(|i| (origin[i] + direction[i] * distance) as f64);
    let face = if normal_z > 0.5 {
        Face::Top
    } else if normal_z < -0.5 {
        Face::Bottom
    } else {
        // the foot of a wall grabs the bottom, the edge of a flat top grabs the top
        let pixels_to = |z: f64| match (projection.project(point), projection.project([point[0], point[1], z])) {
            (Some(a), Some(b)) => (a - b).length(),
            _ => f32::MAX,
        };
        if pixels_to(shape.min) < EDGE_GRAB_PIXELS {
            Face::Bottom
        } else if shape.flat && pixels_to(shape.top) < EDGE_GRAB_PIXELS {
            Face::Top
        } else {
            Face::Wall
        }
    };
    Some(Hover { part, face, point, flat_top: face == Face::Top && shape.flat && normal_z > 0.99 })
}

/// Whether the pointer's ray reaches the floor before any building.
fn floor_at(scene: &Scene, model: &Model, projection: &Projection, pointer: Pos2) -> Option<Point2> {
    let point = projection.on_plane(pointer, 0.0)?;
    let (origin, direction) = projection.ray(pointer);
    let floor_distance = ((point[0] - origin[0] as f64).powi(2) + (point[1] - origin[1] as f64).powi(2) + (origin[2] as f64).powi(2)).sqrt();
    let building_triangles = scene.start.last().copied().unwrap_or(0) as usize;
    let blocked = ray_hit(&scene.mesh.tri, origin, direction, building_triangles).is_some_and(|(distance, _)| (distance as f64) < floor_distance - 0.01);
    (!blocked && in_or_on_footprints(&model.footprints, point)).then_some(point)
}

// ---------- snapping ----------

/// The height under the pointer for a vertical gesture through `anchor`, snapped and limited.
fn snapped_height(projection: &Projection, anchor: [f64; 3], pointer: Pos2, candidates: &[f64], ceiling: f64, steps: bool, snapping: bool, limits: (f64, f64)) -> Option<f64> {
    let raw = projection.height_on_vertical(anchor, pointer)?;
    let scale = projection.vertical_scale(anchor) as f64;
    let mut value = raw;
    if snapping && scale > 1e-3 {
        let tolerance = SNAP_PIXELS as f64 / scale;
        // the ceiling pulls harder than the other heights
        let nearest = candidates.iter().map(|&z| (z, if (z - ceiling).abs() < 1e-6 { tolerance * 2.0 } else { tolerance })).filter(|&(z, reach)| (z - raw).abs() < reach).min_by(|a, b| (a.0 - raw).abs().total_cmp(&(b.0 - raw).abs()));
        value = match nearest {
            Some((z, _)) => z,
            None if steps => (raw / HEIGHT_STEP).round() * HEIGHT_STEP,
            None => raw,
        };
    }
    Some(((value * 100.0).round() / 100.0).clamp(limits.0, limits.1.max(limits.0)))
}

/// A point on the plane at height `z` under the pointer, snapped to the nodes, midpoints and edges of the
/// building, else to the directions of its walls from `from`. Second: the node it landed on.
fn snapped_point(projection: &Projection, model: &Model, pointer: Pos2, z: f64, from: Option<Point2>, snapping: bool) -> Option<(Point2, Option<u32>)> {
    let raw = projection.on_plane(pointer, z)?;
    if !snapping {
        return Some((raw, None));
    }
    let screen = |point: Point2| projection.project([point[0], point[1], z]);
    let pixels = |point: Point2| screen(point).map_or(f32::MAX, |at| (at - pointer).length());
    if let Some(&(node, at)) = model.nodes.iter().filter(|(_, at)| pixels(*at) < SNAP_PIXELS).min_by(|a, b| pixels(a.1).total_cmp(&pixels(b.1))) {
        return Some((at, Some(node)));
    }
    let midpoints = model.edges.iter().map(|&(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    if let Some(midpoint) = midpoints.filter(|&point| pixels(point) < SNAP_PIXELS).min_by(|&a, &b| pixels(a).total_cmp(&pixels(b))) {
        return Some((midpoint, None));
    }
    // along a wall from the previous corner, or square to it
    if let Some(from) = from {
        let (dx, dy) = (raw[0] - from[0], raw[1] - from[1]);
        let length = dx.hypot(dy);
        if length > 0.1 {
            let angle = dy.atan2(dx);
            let best = model
                .edges
                .iter()
                .flat_map(|&(a, b)| {
                    let wall = (b[1] - a[1]).atan2(b[0] - a[0]);
                    [wall, wall + std::f64::consts::FRAC_PI_2]
                })
                .map(|direction| {
                    let difference = (angle - direction).rem_euclid(std::f64::consts::PI);
                    (direction, difference.min(std::f64::consts::PI - difference))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((direction, _)) = best.filter(|&(_, difference)| difference < 3f64.to_radians()) {
                let along = dx * direction.cos() + dy * direction.sin();
                let snapped = [from[0] + along * direction.cos(), from[1] + along * direction.sin()];
                if pixels(snapped) < SNAP_PIXELS * 2.0 {
                    return Some((snapped, None));
                }
            }
        }
    }
    let on_edge = model.edges.iter().map(|&(a, b)| {
        let t = osm::distance_to_segment(raw, a, b).1;
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    });
    if let Some(point) = on_edge.filter(|&point| pixels(point) < SNAP_PIXELS).min_by(|&a, &b| pixels(a).total_cmp(&pixels(b))) {
        return Some((point, None));
    }
    Some((raw, None))
}

/// The four corners of the rectangle on side a→b reaching to the side through `c`.
fn rectangle_from(a: Point2, b: Point2, c: Point2) -> [Point2; 4] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dy).max(1e-9);
    let normal = [-dy / length, dx / length];
    let width = (c[0] - b[0]) * normal[0] + (c[1] - b[1]) * normal[1];
    [a, b, [b[0] + normal[0] * width, b[1] + normal[1] * width], [a[0] + normal[0] * width, a[1] + normal[1] * width]]
}

/// Why a box on `ring` from `base` to `top` cannot be a part, if it cannot.
fn refusal(model: &Model, ring: &[Point2], base: f64, top: f64) -> Option<String> {
    if ring_area(ring) < 0.1 {
        return Some(tr!("Too small").to_string());
    }
    // the sides, sampled: inside the footprint or on its edge
    let outside = (0..ring.len()).any(|i| (0..=8).any(|k| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let t = k as f64 / 8.0;
        !in_or_on_footprints(&model.footprints, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
    }));
    if outside {
        return Some(tr!("Outside the building's footprint").to_string());
    }
    if top > model.ceiling + 0.005 {
        return Some(tr!("Above the building's height").to_string());
    }
    let footprint = vec![vec![ring.to_vec()]];
    if let Some(part) = model.parts.iter().find(|part| part.min.max(base) + 0.05 < part.top.min(top) && plans_overlap(&part.footprints, &footprint)) {
        return Some(tr!("Overlaps another part ({height} m high)", height = b3d::quick::fmt(part.top)).to_string());
    }
    None
}

// ---------- writing ----------

pub fn metres_value(metres: f64) -> String {
    format!("{}", (metres * 100.0).round() / 100.0)
}

fn write_height(app: &mut App, part: Primitive, handle: Handle, value: f64) {
    let (key, name) = match handle {
        Handle::Top => ("height", tr!("Part height")),
        Handle::Bottom => ("min_height", tr!("Part base")),
    };
    let tag_value = (handle == Handle::Top || value > 0.005).then(|| metres_value(value));
    let Some(layer) = app.layer_mut() else { return };
    let mut edit = layer.dataset.edit();
    edit.set_tag(part, key, tag_value.as_deref());
    edit.commit(name);
}

/// Adds the part drawn with the rectangle tool; returns it.
fn add_part(app: &mut App, model: &Model, local: &Local, outline: Primitive, corners: &[Corner; 4], base: f64, top: f64, on_part: Option<Primitive>) -> Option<Primitive> {
    let layer = app.layer_mut()?;
    let mut edit = layer.dataset.edit();
    let mut nodes: Vec<u32> = corners
        .iter()
        .map(|corner| {
            // a corner that falls on a node of the building (1 cm) takes it
            let existing = corner.node.or_else(|| model.nodes.iter().find(|(_, at)| roofs::dist2(*at, corner.at) < 1e-4).map(|(node, _)| *node));
            existing.unwrap_or_else(|| edit.add_node(local.merc(corner.at), Tags::default()))
        })
        .collect();
    nodes.push(nodes[0]);
    let mut tags: Vec<(String, String)> = vec![("building:part".into(), "yes".into()), ("height".into(), metres_value(top))];
    if base > 0.005 {
        tags.push(("min_height".into(), metres_value(base)));
    }
    if let Some(on_part) = on_part {
        for key in ["building:colour", "building:material"] {
            if let Some(value) = edit.dataset().tag(on_part, key) {
                tags.push((key.to_string(), value.to_string()));
            }
        }
    }
    let tags = edit.intern_tags(&tags);
    let way = edit.add_way(nodes, tags);
    let way_id = edit.dataset().meta(Primitive::Way(way)).id;
    for relation in building_relations(edit.dataset(), outline) {
        let mut members = edit.dataset().relations[relation as usize].members.clone();
        members.push(Member { kind: Kind::Way, id: way_id, role: edit.intern("part") });
        edit.set_members(relation, members);
    }
    edit.commit(tr!("Add building part")).then_some(Primitive::Way(way))
}

// ---------- the viewport ----------

pub fn viewport(app: &mut App, ui: &mut Ui) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    // the building or its layer went away (undo, deletion, another layer): leave without asking
    let still_there = match (app.edit3d.as_ref(), app.layer()) {
        (Some(session), Some(layer)) => layer.uid == session.layer_uid && layer.dataset.is_live(session.outline) && mesher::is_building(&layer.dataset, session.outline),
        _ => false,
    };
    if !still_there {
        leave(app);
        app.info(tr!("3D editing ended: the building is no longer there"));
        return;
    }
    let Some(render_state) = app.render_state.clone() else {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, tr!("3D view unavailable (no wgpu renderer)"), egui::FontId::proportional(12.0), crate::theme::WEAK);
        return;
    };
    let layer_index = app.active.unwrap();
    let frame_number = ui.ctx().cumulative_frame_nr();
    let live_preview = app.editor3d.live(frame_number).map(|(prims, tags)| (prims.to_vec(), tags.to_vec()));
    // selection: only the building's objects
    {
        let layer = &mut app.layers[layer_index];
        if let Some(scope) = &layer.dataset.edit_scope {
            layer.selection.retain(|&prim| scope.allows(prim));
        }
    }
    let refused = app.layers[layer_index].dataset.refused_edits;
    if app.edit3d.as_ref().is_some_and(|session| session.refused_edits_seen != refused) {
        app.edit3d.as_mut().unwrap().refused_edits_seen = refused;
        app.error(tr!("Only the building being edited can be changed in 3D editing"));
    }
    let session = app.edit3d.as_mut().unwrap();
    session.viewport_rect = rect;
    let layer = &app.layers[layer_index];
    let dataset = &layer.dataset;
    let snapping = !ui.input(|input| input.modifiers.ctrl || input.modifiers.command);

    // ----- scene -----
    let gesture_preview: Option<(Vec<Primitive>, crate::building3d::Tags)> = match &session.gesture {
        Some(Gesture::Height { part, handle, value, .. }) => {
            let key = if *handle == Handle::Top { "height" } else { "min_height" };
            Some((vec![*part], vec![(key.to_string(), Some(metres_value(*value)))]))
        }
        _ => live_preview,
    };
    let key = (dataset.version, layer.selection.clone(), gesture_preview.clone());
    if session.scene_key.as_ref() != Some(&key) {
        let bbox = dataset.prim_bbox(session.outline).unwrap_or([0.0; 4]);
        let margin = CONTEXT_MARGIN_METRES * osm::mercator_scale_factor([bbox[0], bbox[1]]);
        let area = [bbox[0] - margin, bbox[1] - margin, bbox[2] + margin, bbox[3] + margin];
        let preview = gesture_preview.as_ref().map(|(prims, tags)| (prims.as_slice(), tags.as_slice()));
        let mut scene = session.builder.build(&layer.uid, dataset, area, &layer.selection, preview);
        let local = session.builder.local.unwrap();
        if session.model.as_ref().is_none_or(|model| model.data_version != dataset.version) {
            session.model = Some(build_model(dataset, session.outline, &local));
        }
        let model = session.model.as_ref().unwrap();
        envelope_lines(model, &mut scene.mesh);
        session.scene_heights = scene_heights(&scene, model);
        if !session.camera_framed {
            fit(&mut session.camera, frame_box(model));
            session.camera_framed = true;
        }
        session.scene = Some(scene);
        session.scene_key = Some(key);
        session.mesh_uploaded = false;
    }
    let (Some(scene), Some(model), Some(local)) = (session.scene.as_ref(), session.model.as_ref(), session.builder.local) else { return };

    // ----- keys -----
    let mut exit_requested = false;
    for key in std::mem::take(&mut session.keys) {
        match key {
            Key::Num1 => {
                session.tool = Tool::Push;
                session.gesture = None;
            }
            Key::Num2 => {
                session.tool = Tool::Rectangle;
                session.gesture = None;
            }
            Key::F => fit(&mut session.camera, frame_box(model)),
            Key::Escape if session.gesture.is_some() => session.gesture = None,
            Key::Escape => exit_requested = true,
            _ => {}
        }
    }

    // ----- camera: middle drag or Alt + left drag orbits, with Shift pans; the wheel zooms -----
    let (alt, shift) = ui.input(|input| (input.modifiers.alt, input.modifiers.shift));
    let camera_drag = response.dragged_by(egui::PointerButton::Middle) || (response.dragged_by(egui::PointerButton::Primary) && alt);
    if camera_drag {
        let drag = response.drag_delta();
        if shift {
            let metres_per_point = 2.0 * session.camera.distance * (FIELD_OF_VIEW / 2.0).tan() / rect.height().max(1.0);
            let [right, up, _] = session.camera.basis();
            for i in 0..3 {
                session.camera.target[i] += (-drag.x * right[i] + drag.y * up[i]) * metres_per_point;
            }
            session.camera.target[2] = session.camera.target[2].max(0.0);
        } else {
            session.camera.yaw -= drag.x * 0.008;
            session.camera.pitch = (session.camera.pitch + drag.y * 0.008).clamp(2f32.to_radians(), 89f32.to_radians());
        }
    }
    if response.hovered() {
        let wheel_steps: f32 = ui.input(|input| {
            let scrolled: f32 = input
                .events
                .iter()
                .map(|event| match event {
                    egui::Event::MouseWheel { delta, unit, .. } if *unit == egui::MouseWheelUnit::Point => delta.y / 50.0,
                    egui::Event::MouseWheel { delta, .. } => delta.y,
                    _ => 0.0,
                })
                .sum();
            // a trackpad pinch
            scrolled + (input.zoom_delta() - 1.0) * 10.0
        });
        if wheel_steps != 0.0 {
            session.camera.distance = (session.camera.distance * 1.15f32.powf(-wheel_steps)).clamp(2.0, 20_000.0);
        }
    }

    // ----- hover and tools -----
    let projection = Projection::new(&session.camera, rect);
    let pointer = response.hover_pos().filter(|_| !camera_drag);
    let hover = pointer.and_then(|at| hover_at(scene, model, &projection, at));
    let mut hint: Option<String> = None;
    let mut refused_now: Option<String> = None;
    let primary_drag_start = response.drag_started_by(egui::PointerButton::Primary) && !alt;
    let primary_click = response.clicked_by(egui::PointerButton::Primary) && !alt;
    let mut write: Option<(Primitive, Handle, f64)> = None;
    let mut create: Option<([Corner; 4], f64, Option<Primitive>, f64)> = None;
    let mut select: Option<Option<Primitive>> = None;
    match session.tool {
        Tool::Push => {
            if primary_drag_start && session.gesture.is_none() {
                if let Some(hover) = hover.filter(|hover| hover.face != Face::Wall) {
                    let shape = model.parts.iter().find(|shape| shape.prim == hover.part).unwrap();
                    let handle = if hover.face == Face::Top { Handle::Top } else { Handle::Bottom };
                    let limits = match handle {
                        // a part already above the ceiling may only come down
                        Handle::Top => (shape.min + MIN_THICKNESS, if shape.top > model.ceiling + 0.01 { shape.top } else { model.ceiling }),
                        Handle::Bottom => (0.0, (shape.wall_top - MIN_THICKNESS).max(0.0)),
                    };
                    let value = if handle == Handle::Top { shape.top } else { shape.min };
                    let anchor = [hover.point[0], hover.point[1], value];
                    session.gesture = Some(Gesture::Height { part: hover.part, handle, anchor, value, limits });
                    select = Some(Some(hover.part));
                }
            }
            if let Some(Gesture::Height { part, handle, anchor, value, limits }) = &mut session.gesture {
                if let Some(at) = response.interact_pointer_pos().or(pointer) {
                    if let Some(height) = snapped_height(&projection, *anchor, at, &session.scene_heights, model.ceiling, session.height_steps, snapping, *limits) {
                        *value = height;
                    }
                }
                let shape = model.parts.iter().find(|shape| shape.prim == *part);
                let levels = shape.map(|shape| if *handle == Handle::Top { (*value - shape.min) / b3d::s3db::LEVEL } else { (shape.top - *value) / b3d::s3db::LEVEL }).unwrap_or(0.0);
                hint = Some(tr!("{height} m · ≈ {levels} levels", height = b3d::quick::fmt(*value), levels = format!("{:.0}", levels.round().max(0.0))).to_string());
                if response.drag_stopped() {
                    write = Some((*part, *handle, *value));
                }
            } else if primary_click {
                select = Some(hover.map(|hover| hover.part));
            } else if let Some(hover) = hover {
                hint = Some(match hover.face {
                    Face::Top => tr!("Drag: height"),
                    Face::Bottom => tr!("Drag: base (min_height)"),
                    Face::Wall => tr!("Walls are moved in a later version: drag the top or the foot of the wall"),
                }
                .to_string());
            }
        }
        Tool::Rectangle => {
            // where a new corner goes: on the plane being drawn on, or on the floor or a flat top under the pointer
            let plane = match &session.gesture {
                Some(Gesture::Rectangle { base, on_part, .. }) => Some((*base, *on_part)),
                _ => pointer.and_then(|at| match hover {
                    Some(hover) if hover.flat_top => Some((hover.point[2], Some(hover.part))),
                    Some(_) => None,
                    None => floor_at(scene, model, &projection, at).map(|_| (0.0, None)),
                }),
            };
            let mut next_gesture: Option<Gesture> = None;
            match &mut session.gesture {
                Some(Gesture::RectangleTop { corners, base, on_part, top }) => {
                    let ring: Vec<Point2> = corners.iter().map(|corner| corner.at).collect();
                    let centre = roofs::centroid(&ring);
                    if let Some(at) = pointer {
                        if let Some(height) = snapped_height(&projection, [centre[0], centre[1], *base], at, &session.scene_heights, model.ceiling, session.height_steps, snapping, (*base + MIN_THICKNESS, model.ceiling)) {
                            *top = height;
                        }
                    }
                    refused_now = refusal(model, &ring, *base, *top);
                    hint = Some(tr!("Click: height {height} m", height = b3d::quick::fmt(*top)).to_string());
                    // a refused click does nothing: the reason is already next to the pointer
                    if primary_click && refused_now.is_none() {
                        create = Some((*corners, *base, *on_part, *top));
                    }
                }
                Some(Gesture::Rectangle { corners, base, on_part }) => {
                    let from = corners.last().map(|corner| corner.at);
                    let placed = pointer.and_then(|at| snapped_point(&projection, model, at, *base, from, snapping));
                    hint = Some(match corners.len() {
                        1 => tr!("Click: end of the first side"),
                        _ => tr!("Click: width"),
                    }
                    .to_string());
                    if let (true, Some((at, node))) = (primary_click, placed) {
                        corners.push(Corner { at, node });
                        if corners.len() == 3 {
                            let ring = rectangle_from(corners[0].at, corners[1].at, corners[2].at);
                            let corners = [corners[0], corners[1], Corner { at: ring[2], node: None }, Corner { at: ring[3], node: None }];
                            let top = (*base + b3d::s3db::LEVEL).min(model.ceiling);
                            next_gesture = Some(Gesture::RectangleTop { corners, base: *base, on_part: *on_part, top });
                        }
                    }
                }
                _ => {
                    if let (Some((base, on_part)), Some(at)) = (plane, pointer) {
                        hint = Some(match on_part {
                            Some(_) => tr!("Click: first corner, on this top"),
                            None => tr!("Click: first corner, on the floor"),
                        }
                        .to_string());
                        if primary_click {
                            if let Some((at, node)) = snapped_point(&projection, model, at, base, None, snapping) {
                                next_gesture = Some(Gesture::Rectangle { corners: vec![Corner { at, node }], base, on_part });
                            }
                        }
                    } else if pointer.is_some() {
                        hint = Some(tr!("Rectangles are drawn on the floor of the building or on a flat top").to_string());
                    }
                }
            }
            if next_gesture.is_some() {
                session.gesture = next_gesture;
            }
        }
    }

    // ----- render -----
    let pixels_per_point = ui.ctx().pixels_per_point();
    let size = [(rect.width() * pixels_per_point).round().max(1.0) as u32, (rect.height() * pixels_per_point).round().max(1.0) as u32];
    let device = &render_state.device;
    let renderer = session.renderer.get_or_insert_with(|| Renderer3d::new(device));
    if session.render_target.as_ref().is_none_or(|target| target.size != size) {
        let reused_id = session.render_target.as_ref().map(|target| target.texture_id);
        session.render_target = Some(RenderTarget::new(renderer, device, &mut render_state.renderer.write(), size, reused_id));
        session.last_render = None;
    }
    // imagery on the ground around the building, sharper than the 3D View's (it covers less)
    let ground_source = app.imagery.active_source().map(|source| (source.id.clone(), app.imagery.offset(&source.id)));
    match (session.ground_imagery, ground_source) {
        (true, Some((source_id, offset))) => {
            let bounds = bounds_2d(&model.footprints);
            let half_size = ((bounds[2] - bounds[0]).max(bounds[3] - bounds[1]) * 0.5 + 80.0).max(100.0);
            let centre = [(bounds[0] + bounds[2]) / 2.0, (bounds[1] + bounds[3]) / 2.0];
            let (south_west, north_east) = (local.merc([centre[0] - half_size, centre[1] - half_size]), local.merc([centre[0] + half_size, centre[1] + half_size]));
            let bbox = [south_west[0], south_west[1], north_east[0], north_east[1]];
            let key = (source_id, bbox.map(|value| (value / 50.0).round() as i64), offset.map(|metres| (metres * 100.0).round() as i64));
            if session.ground_key.as_ref() != Some(&key) {
                session.ground_key = Some(key);
                session.ground_pending = app.imagery.compose_area(bbox, 2048).map(|receiver| (receiver, local));
            }
        }
        _ if session.ground_key.is_some() => {
            (session.ground_key, session.ground_pending) = (None, None);
            renderer.set_ground(device, &render_state.queue, None);
            session.last_render = None;
        }
        _ => {}
    }
    if let Some((receiver, ground_local)) = &session.ground_pending {
        match receiver.try_recv() {
            Ok(picture) => {
                if let Some((pixels, picture_size, covered)) = picture {
                    let (min, max) = (ground_local.of([covered[0], covered[1]]), ground_local.of([covered[2], covered[3]]));
                    renderer.set_ground(device, &render_state.queue, Some((&pixels, picture_size, [min[0] as f32, min[1] as f32, (max[0] - min[0]) as f32, (max[1] - min[1]) as f32])));
                }
                session.ground_pending = None;
                session.last_render = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => session.ground_pending = None,
        }
    }
    if !session.mesh_uploaded {
        session.gpu_mesh = GpuMesh::new(device, &scene.mesh);
        session.mesh_uploaded = true;
        session.last_render = None;
    }
    if session.last_render != Some((session.camera, size)) {
        if let Some(target) = &session.render_target {
            let bounds = scene.bounds.unwrap_or([-50.0, -50.0, 0.0, 50.0, 50.0, 10.0]);
            let scene_radius = ((bounds[3] - bounds[0]).powi(2) + (bounds[4] - bounds[1]).powi(2)).sqrt() / 2.0 + 50.0;
            let camera = session.camera;
            let eye = camera.eye();
            let aspect = size[0] as f32 / size[1].max(1) as f32;
            let (near, far) = ((camera.distance * 0.02).max(0.3), camera.distance * 4.0 + scene_radius * 4.0);
            let fog_start = camera.distance * 2.5;
            let viewpoint = Viewpoint {
                view: look_at(eye, camera.target, [0.0, 0.0, 1.0]),
                proj: perspective(FIELD_OF_VIEW, aspect, near, far),
                eye,
                focus: camera.target,
                shadow_radius: scene_radius.min(camera.distance * 1.6) + 10.0,
                fog: [fog_start, fog_start + scene_radius * 3.0 + 300.0],
                ao_radius: (camera.distance * 0.02).clamp(0.6, 12.0),
                ao_fade: camera.distance * 1.5,
            };
            let sky = r3::SKY.map(|channel| channel as f64);
            let options = RenderOptions { shadows: true, edges: true, ao: true, clear_color: [sky[0], sky[1], sky[2], 1.0] };
            renderer.render(device, &render_state.queue, target, &session.gpu_mesh, &viewpoint, &options);
        }
        session.last_render = Some((session.camera, size));
    }
    if let Some(target) = &session.render_target {
        ui.painter().image(target.texture_id, rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }

    // ----- overlays -----
    let painter = ui.painter_at(rect);
    let line = |painter: &egui::Painter, a: [f64; 3], b: [f64; 3], stroke: Stroke| {
        if let (Some(a), Some(b)) = (projection.project(a), projection.project(b)) {
            painter.line_segment([a, b], stroke);
        }
    };
    // the envelope stays visible behind the parts, faintly
    let faint = Stroke::new(1.0, ENVELOPE_COLOUR.gamma_multiply(0.35));
    for rings in &model.footprints {
        for ring in rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                line(&painter, [a[0], a[1], model.ceiling], [b[0], b[1], model.ceiling], faint);
            }
        }
    }
    let ring_at = |painter: &egui::Painter, footprints: &[Vec<Vec<Point2>>], z: f64, stroke: Stroke| {
        for ring in footprints.iter().flatten() {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                line(painter, [a[0], a[1], z], [b[0], b[1], z], stroke);
            }
        }
    };
    for part in model.parts.iter().filter(|part| part.top > model.ceiling + 0.05) {
        ring_at(&painter, &part.footprints, part.top, Stroke::new(2.0, REFUSED_COLOUR));
    }
    match &session.gesture {
        Some(Gesture::Height { part, handle, value, .. }) => {
            if let Some(shape) = model.parts.iter().find(|shape| shape.prim == *part) {
                let z = if *handle == Handle::Top && !shape.flat { *value - (shape.top - shape.wall_top) } else { *value };
                ring_at(&painter, &shape.footprints, z, Stroke::new(2.0, HOVER_COLOUR));
            }
        }
        None if session.tool == Tool::Push => {
            if let Some(hover) = hover.filter(|hover| hover.face != Face::Wall) {
                if let Some(shape) = model.parts.iter().find(|shape| shape.prim == hover.part) {
                    let z = if hover.face == Face::Top { shape.wall_top } else { shape.min };
                    ring_at(&painter, &shape.footprints, z, Stroke::new(2.0, HOVER_COLOUR));
                }
            }
        }
        Some(Gesture::Rectangle { corners, base, .. }) => {
            let from = corners.last().map(|corner| corner.at);
            let next = pointer.and_then(|at| snapped_point(&projection, model, at, *base, from, snapping));
            let mut points: Vec<Point2> = corners.iter().map(|corner| corner.at).collect();
            if let Some((at, _)) = next {
                if corners.len() == 2 {
                    points = rectangle_from(points[0], points[1], at).to_vec();
                    points.push(points[0]);
                } else {
                    points.push(at);
                }
                if let Some(screen) = projection.project([at[0], at[1], *base]) {
                    painter.circle_stroke(screen, 5.0, Stroke::new(1.5, HOVER_COLOUR));
                }
            }
            for pair in points.windows(2) {
                line(&painter, [pair[0][0], pair[0][1], *base], [pair[1][0], pair[1][1], *base], Stroke::new(2.0, HOVER_COLOUR));
            }
        }
        Some(Gesture::RectangleTop { corners, base, top, .. }) => {
            let colour = if refused_now.is_some() { REFUSED_COLOUR } else { HOVER_COLOUR };
            let stroke = Stroke::new(2.0, colour);
            for i in 0..4 {
                let (a, b) = (corners[i].at, corners[(i + 1) % 4].at);
                line(&painter, [a[0], a[1], *base], [b[0], b[1], *base], stroke);
                line(&painter, [a[0], a[1], *top], [b[0], b[1], *top], stroke);
                line(&painter, [a[0], a[1], *base], [a[0], a[1], *top], stroke);
            }
            let top_face: Vec<Pos2> = corners.iter().filter_map(|corner| projection.project([corner.at[0], corner.at[1], *top])).collect();
            if top_face.len() == 4 {
                painter.add(egui::Shape::convex_polygon(top_face, colour.gamma_multiply(0.25), Stroke::NONE));
            }
        }
        _ => {}
    }
    // the hint next to the pointer
    if let (Some(text), Some(at)) = (refused_now.as_ref().or(hint.as_ref()), pointer) {
        let colour = if refused_now.is_some() { REFUSED_COLOUR } else { Color32::WHITE };
        let galley = painter.layout_no_wrap(text.clone(), egui::FontId::proportional(12.0), colour);
        let position = at + Vec2::new(16.0, 14.0);
        painter.rect_filled(Rect::from_min_size(position - Vec2::new(4.0, 2.0), galley.size() + Vec2::new(8.0, 4.0)), 3.0, Color32::from_black_alpha(180));
        painter.galley(position, galley, colour);
    }
    let ceiling = model.ceiling;
    let (ceiling_tagged, coverage) = (model.ceiling_tagged, model.coverage);
    toolbar(ui, rect, session);
    status_box(ui, rect, coverage, ceiling, ceiling_tagged);
    let done_clicked = done_button(ui, rect);

    // ----- effects -----
    if let Some(selection) = select {
        let layer = &mut app.layers[layer_index];
        layer.selection = selection.into_iter().collect();
    }
    if let Some((part, handle, value)) = write {
        app.edit3d.as_mut().unwrap().gesture = None;
        write_height(app, part, handle, value);
    }
    if let Some((corners, base, on_part, top)) = create {
        let session = app.edit3d.as_mut().unwrap();
        session.gesture = None;
        let (outline, model) = (session.outline, session.model.take());
        if let Some(model) = model {
            if let Some(part) = add_part(app, &model, &local, outline, &corners, base, top, on_part) {
                app.layers[layer_index].selection = vec![part];
            }
            // stale or not, the next frame compares its data version
            app.edit3d.as_mut().unwrap().model = Some(model);
        }
    }
    if done_clicked || exit_requested {
        request_exit(app);
    }
    exit_dialog(app, ui.ctx());
}

/// Bottom and top of every building in the scene, the floor and the ceiling: heights a gesture snaps to.
fn scene_heights(scene: &Scene, model: &Model) -> Vec<f64> {
    let mut heights = vec![0.0, model.ceiling];
    for k in 0..scene.owner.len() {
        let (start, end) = (scene.start[k] as usize, scene.start[k + 1] as usize);
        let vertices = scene.mesh.tri[start * 3 * b3d::TRI_STRIDE..end * 3 * b3d::TRI_STRIDE].chunks_exact(b3d::TRI_STRIDE);
        let (low, high) = vertices.fold((f32::MAX, f32::MIN), |(low, high), vertex| (low.min(vertex[2]), high.max(vertex[2])));
        if low <= high {
            heights.extend([low as f64, high as f64]);
        }
    }
    for part in &model.parts {
        heights.extend([part.min, part.wall_top, part.top]);
    }
    heights.sort_by(f64::total_cmp);
    heights.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    heights
}

fn toolbar(ui: &mut Ui, rect: Rect, session: &mut Session) {
    let bar = Rect::from_min_size(rect.left_top() + Vec2::new(8.0, 8.0), Vec2::new(420.0, 28.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        egui::Frame::NONE.fill(Color32::from_rgba_unmultiplied(30, 32, 36, 220)).corner_radius(4).inner_margin(egui::Margin::symmetric(4, 2)).show(ui, |ui| {
            ui.horizontal(|ui| {
                for (tool, label, tooltip) in [
                    (Tool::Push, tr!("1 Push/pull"), tr!("Drag the top or the base of a part (key 1)")),
                    (Tool::Rectangle, tr!("2 Rectangle"), tr!("Draw a part: two corners, the width, then the height (key 2)")),
                ] {
                    if ui.selectable_label(session.tool == tool, label).on_hover_text(tooltip).clicked() {
                        session.tool = tool;
                        session.gesture = None;
                    }
                }
                ui.separator();
                ui.toggle_value(&mut session.height_steps, tr!("0.5 m steps")).on_hover_text(tr!("Heights move by 0.5 m when nothing else snaps; hold Ctrl to turn all snapping off"));
                if ui.toggle_value(&mut session.ground_imagery, tr!("Imagery")).on_hover_text(tr!("Imagery on the ground")).changed() {
                    session.last_render = None;
                }
            });
        });
    });
}

fn status_box(ui: &Ui, rect: Rect, coverage: f64, ceiling: f64, ceiling_tagged: bool) {
    let mut text = tr!("Parts cover {percent} % of the footprint", percent = format!("{:.0}", coverage * 100.0)).to_string();
    text.push_str(" · ");
    text.push_str(&if ceiling_tagged { tr!("height {height} m", height = b3d::quick::fmt(ceiling)).to_string() } else { tr!("no height: {height} m assumed", height = b3d::quick::fmt(ceiling)).to_string() });
    let colour = if coverage < 0.995 { Color32::from_rgb(0xF2, 0xA0, 0x6B) } else { Color32::from_rgb(0x8F, 0xD1, 0x9A) };
    let galley = ui.painter().layout_no_wrap(text, egui::FontId::proportional(12.0), colour);
    let box_rect = Rect::from_min_size(rect.left_bottom() + Vec2::new(8.0, -galley.size().y - 14.0), galley.size() + Vec2::new(12.0, 8.0));
    ui.painter().rect_filled(box_rect, 4.0, Color32::from_rgba_unmultiplied(30, 32, 36, 220));
    ui.painter().galley(box_rect.min + Vec2::new(6.0, 4.0), galley, colour);
    ui.interact(box_rect, ui.id().with("edit3d_coverage"), Sense::hover()).on_hover_text(tr!(
        "Renderers that follow Simple 3D Buildings ignore the outline of a building that has parts: what no part covers is left empty. OSM2World and rosm's 3D View still draw the whole outline while the parts cover less than 98 % of it."
    ));
}

fn done_button(ui: &mut Ui, rect: Rect) -> bool {
    let button_rect = Rect::from_min_size(rect.right_top() + Vec2::new(-108.0, 8.0), Vec2::new(100.0, 28.0));
    ui.put(button_rect, egui::Button::new(tr!("Done"))).on_hover_text(tr!("Leave 3D editing (Esc)")).clicked()
}

fn exit_dialog(app: &mut App, ctx: &egui::Context) {
    let Some(issues) = app.edit3d.as_ref().and_then(|session| session.exit_issues.clone()) else { return };
    let (choice, close_clicked) = crate::dialog::modal(ctx, "edit3d_exit", 460.0, crate::dialog::DialogHeader::new(tr!("Leave 3D editing?")), |ui| {
        crate::dialog::body(ui, |ui| {
            crate::dialog::label(ui, tr!("This building is not finished:"));
            for issue in &issues {
                crate::dialog::hint(ui, format!("• {issue}"));
            }
        });
        crate::dialog::footer(ui, |ui| {
            if crate::dialog::button(ui, tr!("Back to the building"), crate::dialog::ButtonKind::Primary, true).clicked() {
                return Some(false);
            }
            if crate::dialog::button(ui, tr!("Leave anyway"), crate::dialog::ButtonKind::Plain, true).clicked() {
                return Some(true);
            }
            None
        })
    });
    match (choice, close_clicked) {
        (Some(true), _) => leave(app),
        (Some(false), _) | (None, true) => app.edit3d.as_mut().unwrap().exit_issues = None,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(size: f64) -> Vec<Vec<Vec<Point2>>> {
        vec![vec![vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]]]]
    }

    fn part(footprints: Vec<Vec<Vec<Point2>>>, min: f64, top: f64) -> PartShape {
        PartShape { prim: Primitive::Way(1), footprints, min, wall_top: top, top, flat: true }
    }

    fn model(parts: Vec<PartShape>) -> Model {
        let footprints = square(10.0);
        let coverage = coverage(&footprints, &parts);
        Model { data_version: 0, footprints, ceiling: 12.0, ceiling_tagged: true, parts, coverage, nodes: Vec::new(), edges: Vec::new() }
    }

    #[test]
    fn coverage_and_hatch() {
        let half = vec![vec![vec![[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]]]];
        let model = model(vec![part(half, 0.0, 6.0)]);
        assert!((model.coverage - 0.5).abs() < 0.02, "{}", model.coverage);
        let mut mesh = b3d::Mesh::default();
        envelope_lines(&model, &mut mesh);
        // hatch lines only over the uncovered half (x > 5)
        let hatch: Vec<&[f32]> = mesh.line.chunks_exact(b3d::LINE_STRIDE).filter(|vertex| (vertex[2] - 0.03).abs() < 1e-4).collect();
        assert!(!hatch.is_empty());
        assert!(hatch.iter().all(|vertex| vertex[0] >= 5.0 - 1e-3), "{:?}", hatch.iter().map(|v| v[0]).collect::<Vec<_>>());
    }

    #[test]
    fn rectangle_refusals() {
        let model = model(vec![part(vec![vec![vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]]], 0.0, 6.0)]);
        let inside = [[5.0, 5.0], [9.0, 5.0], [9.0, 9.0], [5.0, 9.0]];
        assert!(refusal(&model, &inside, 0.0, 6.0).is_none());
        // on the footprint's edge is inside
        assert!(refusal(&model, &[[5.0, 0.0], [10.0, 0.0], [10.0, 4.0], [5.0, 4.0]], 0.0, 6.0).is_none());
        assert!(refusal(&model, &[[8.0, 8.0], [12.0, 8.0], [12.0, 9.0], [8.0, 9.0]], 0.0, 6.0).is_some());
        assert!(refusal(&model, &inside, 0.0, 13.0).is_some());
        // overlapping the part, unless above it
        let over_part = [[2.0, 2.0], [6.0, 2.0], [6.0, 6.0], [2.0, 6.0]];
        assert!(refusal(&model, &over_part, 0.0, 3.0).is_some());
        assert!(refusal(&model, &over_part, 6.0, 9.0).is_none());
        // sharing a side is not overlapping
        assert!(refusal(&model, &[[4.0, 0.0], [8.0, 0.0], [8.0, 4.0], [4.0, 4.0]], 0.0, 6.0).is_none());
    }

    #[test]
    fn rectangle_from_three_points() {
        let ring = rectangle_from([0.0, 0.0], [4.0, 0.0], [3.0, 2.5]);
        assert_eq!(ring[2], [4.0, 2.5]);
        assert_eq!(ring[3], [0.0, 2.5]);
    }

    #[test]
    fn height_on_the_vertical() {
        let camera = Camera { yaw: 0.0, pitch: 0.0001, distance: 50.0, target: [0.0, 0.0, 5.0] };
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let projection = Projection::new(&camera, rect);
        // looking level at the line: the screen centre is at the target's height
        let height = projection.height_on_vertical([0.0, 0.0, 0.0], rect.center()).unwrap();
        assert!((height - 5.0).abs() < 0.05, "{height}");
        let above = projection.height_on_vertical([0.0, 0.0, 0.0], rect.center() - Vec2::new(0.0, 100.0)).unwrap();
        assert!(above > 6.0, "{above}");
    }
}
