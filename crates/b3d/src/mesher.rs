//! One building outline or building:part (closed way or multipolygon) to triangles and edge lines, following
//! Simple 3D Buildings (port of josm-3d-buildings BuildingMesher). The ground is flat at z = 0: OSM heights are
//! measured from it. Coordinates are local metres (x east, y north, z up) around an origin.

use crate::roofs::{self, Point2, Plan, RoofTags};
use crate::s3db::{self, Roof};
use crate::Mesh;
use osm::{DataSet, Kind, Primitive};

pub const EDGE: u32 = 0x1E1E1E;
pub const EDGE_SELECTED: u32 = 0xFF8C00;
pub const SELECTED: u32 = 0xFF9A1F;

pub fn is_part(dataset: &DataSet, prim: Primitive) -> bool {
    dataset.tag(prim, "building:part").is_some_and(|value| value != "no")
}

pub fn is_building(dataset: &DataSet, prim: Primitive) -> bool {
    dataset.tag(prim, "building").is_some_and(|value| value != "no")
}

pub fn is_area(dataset: &DataSet, prim: Primitive) -> bool {
    if !dataset.is_live(prim) {
        return false;
    }
    match prim {
        Primitive::Way(way) => dataset.ways[way as usize].is_closed() && dataset.ways[way as usize].nodes.len() >= 4,
        Primitive::Relation(_) => dataset.tag(prim, "type") == Some("multipolygon"),
        Primitive::Node(_) => false,
    }
}

pub fn is_candidate(dataset: &DataSet, prim: Primitive) -> bool {
    (is_part(dataset, prim) || is_building(dataset, prim)) && is_area(dataset, prim)
}

/// Outer rings, each followed by its inner rings, in Mercator metres (closing point dropped).
pub fn footprints(dataset: &DataSet, prim: Primitive) -> Vec<Vec<Vec<Point2>>> {
    let positions = |ring: &[u32]| -> Vec<Point2> { ring.iter().map(|&node| dataset.nodes[node as usize].pos).collect() };
    match prim {
        Primitive::Way(way) => {
            let nodes = &dataset.ways[way as usize].nodes;
            vec![vec![positions(&nodes[..nodes.len() - 1])]]
        }
        Primitive::Relation(relation) => {
            let rings = osm::multipolygon_rings(dataset, relation);
            let outers: Vec<Vec<Point2>> = rings.iter().filter(|(_, is_outer)| *is_outer).map(|(ring, _)| positions(ring)).collect();
            let inners: Vec<Vec<Point2>> = rings.iter().filter(|(_, is_outer)| !is_outer).map(|(ring, _)| positions(ring)).collect();
            outers
                .into_iter()
                .map(|outer| {
                    let mut footprint = vec![outer.clone()];
                    footprint.extend(inners.iter().filter(|inner| osm::point_in_ring(inner[0], &outer)).cloned());
                    footprint
                })
                .collect()
        }
        Primitive::Node(_) => Vec::new(),
    }
}

/// Mean of the outer ring points (Mercator): where a part is, for outline lookups.
pub fn centre(dataset: &DataSet, prim: Primitive) -> Option<Point2> {
    let (mut sum, mut count) = ([0.0, 0.0], 0.0);
    for footprint in footprints(dataset, prim) {
        for point in &footprint[0] {
            sum = [sum[0] + point[0], sum[1] + point[1]];
            count += 1.0;
        }
    }
    (count > 0.0).then(|| [sum[0] / count, sum[1] / count])
}

fn contains(dataset: &DataSet, prim: Primitive, point: Point2) -> bool {
    footprints(dataset, prim).iter().any(|footprint| roofs::contains(footprint, point))
}

/// A point inside the area: its centre, or for concave shapes whose centre falls outside, a point on a scan line.
pub fn inner(dataset: &DataSet, prim: Primitive) -> Option<Point2> {
    let centre_point = centre(dataset, prim)?;
    if contains(dataset, prim, centre_point) {
        return Some(centre_point);
    }
    let all_footprints = footprints(dataset, prim);
    let ring = &all_footprints.first()?[0];
    let scan_y = centre_point[1] + 1e-4;
    let mut crossing_xs: Vec<f64> = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a[1] > scan_y) != (b[1] > scan_y) {
            crossing_xs.push(a[0] + (scan_y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
        }
    }
    crossing_xs.sort_by(f64::total_cmp);
    crossing_xs
        .chunks_exact(2)
        .map(|pair| [(pair[0] + pair[1]) / 2.0, scan_y])
        .find(|&candidate| contains(dataset, prim, candidate))
        .or(Some(centre_point))
}

/// Building and part areas whose index box touches `env` (ways from the spatial index, relations scanned).
pub fn areas_in(dataset: &DataSet, env: [f64; 4], keep: impl Fn(Primitive) -> bool) -> Vec<Primitive> {
    let mut found: Vec<Primitive> = dataset.query(env).filter(|&prim| matches!(prim, Primitive::Way(_)) && keep(prim)).collect();
    for relation in 0..dataset.relations.len() as u32 {
        let prim = Primitive::Relation(relation);
        if keep(prim) && dataset.prim_bbox(prim).is_some_and(|bbox| bbox[0] <= env[2] && bbox[2] >= env[0] && bbox[1] <= env[3] && bbox[3] >= env[1]) {
            found.push(prim);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// type=building relations that have `prim` as a member.
fn building_relations(dataset: &DataSet, prim: Primitive) -> Vec<u32> {
    dataset.parent_relations(prim).into_iter().filter(|&relation| dataset.tag(Primitive::Relation(relation), "type") == Some("building")).collect()
}

fn members_with_role(dataset: &DataSet, relation: u32, role: &str) -> Vec<Primitive> {
    dataset.relations[relation as usize]
        .members
        .iter()
        .filter(|member| dataset.strings.str(member.role) == role)
        .filter_map(|member| dataset.by_id(member.kind, member.id))
        .collect()
}

/// The outline a part belongs to: role outline of a type=building relation, else an outline around its centre.
pub fn outline_of(dataset: &DataSet, part: Primitive) -> Option<Primitive> {
    for relation in building_relations(dataset, part) {
        if let Some(&outline) = members_with_role(dataset, relation, "outline").first() {
            return Some(outline);
        }
    }
    let point = inner(dataset, part)?;
    areas_in(dataset, [point[0], point[1], point[0], point[1]], |prim| prim != part && is_building(dataset, prim) && !is_part(dataset, prim) && is_area(dataset, prim))
        .into_iter()
        .find(|&outline| contains(dataset, outline, point))
}

/// building:part areas of an outline (relation members, else parts whose centre is inside).
pub fn parts_of(dataset: &DataSet, outline: Primitive) -> Vec<Primitive> {
    let mut parts: Vec<Primitive> = Vec::new();
    for relation in building_relations(dataset, outline) {
        parts.extend(members_with_role(dataset, relation, "part").into_iter().filter(|&member| is_part(dataset, member)));
    }
    if let Some(bbox) = dataset.prim_bbox(outline) {
        for part in areas_in(dataset, bbox, |prim| prim != outline && is_part(dataset, prim) && is_area(dataset, prim)) {
            if !parts.contains(&part) && inner(dataset, part).is_some_and(|point| contains(dataset, outline, point)) {
                parts.push(part);
            }
        }
    }
    parts
}

/// Only the parts are drawn when they cover the outline (OSM2World hides the outline only then; a partly
/// covered outline is drawn whole, parts included). Coverage is sampled on a grid. `any_part_hides`: one part is
/// enough, for modelling a building part by part without the outline in the way.
pub fn hidden(dataset: &DataSet, outline: Primitive, any_part_hides: bool) -> bool {
    if is_part(dataset, outline) {
        return false;
    }
    let parts = parts_of(dataset, outline);
    if parts.is_empty() {
        return false;
    }
    if any_part_hides {
        return true;
    }
    let Some(bbox) = dataset.prim_bbox(outline) else { return false };
    let outline_footprints = footprints(dataset, outline);
    let part_footprints: Vec<_> = parts.iter().flat_map(|&part| footprints(dataset, part)).collect();
    let covers = |footprints: &[Vec<Vec<Point2>>], point: Point2| footprints.iter().any(|footprint| roofs::contains(footprint, point));
    let (mut samples_inside, mut samples_covered) = (0, 0);
    for i in 0..24 {
        for j in 0..24 {
            let sample = [bbox[0] + (bbox[2] - bbox[0]) * (i as f64 + 0.5) / 24.0, bbox[1] + (bbox[3] - bbox[1]) * (j as f64 + 0.5) / 24.0];
            if covers(&outline_footprints, sample) {
                samples_inside += 1;
                if covers(&part_footprints, sample) {
                    samples_covered += 1;
                }
            }
        }
    }
    samples_inside == 0 || samples_covered as f64 >= 0.98 * samples_inside as f64
}

/// Resolved heights, colours and roof of a building or part.
#[derive(Clone, Debug)]
pub struct Spec {
    pub min_height: f64,
    pub height: f64,
    pub levels: f64,
    pub inherited: bool,
    pub walls: bool,
    pub shape: Roof,
    pub roof: RoofTags,
    pub wall: u32,
    pub roof_colour: u32,
}

/// Tag changes shown before they are written (hover and typing previews): a None value removes the tag.
pub type Over<'a> = Option<&'a [(String, Option<String>)]>;

/// A tag as the preview sees it.
pub fn tag<'a>(dataset: &'a DataSet, prim: Primitive, over: Over<'a>, key: &str) -> Option<&'a str> {
    match over.and_then(|overrides| overrides.iter().find(|(overridden_key, _)| overridden_key == key)) {
        Some((_, value)) => value.as_deref(),
        None => dataset.tag(prim, key),
    }
}

pub fn spec(dataset: &DataSet, prim: Primitive, over: Over) -> Spec {
    let tag_value = |key: &str| tag(dataset, prim, over, key);
    let part = is_part(dataset, prim);
    let mut height = s3db::length(tag_value("height"));
    let mut levels = s3db::number(tag_value("building:levels"));
    let tagged_min_height = s3db::length(tag_value("min_height"));
    let tagged_min_level = s3db::number(tag_value("building:min_level"));
    let min_height = if !tagged_min_height.is_nan() {
        tagged_min_height
    } else if !tagged_min_level.is_nan() {
        tagged_min_level * s3db::LEVEL
    } else {
        0.0
    };
    let mut inherited = false;
    if part && height.is_nan() && levels.is_nan() {
        // parts inherit from their building (OSM2World)
        if let Some(outline) = outline_of(dataset, prim) {
            height = s3db::length(dataset.tag(outline, "height"));
            levels = s3db::number(dataset.tag(outline, "building:levels"));
            inherited = !height.is_nan() || !levels.is_nan();
        }
    }
    let shape = s3db::shape(tag_value("roof:shape"));
    let roof = RoofTags {
        height: s3db::length(tag_value("roof:height")),
        angle: s3db::number(tag_value("roof:angle")),
        levels: s3db::number(tag_value("roof:levels")),
        direction: s3db::direction(tag_value("roof:direction")),
        across: tag_value("roof:orientation") == Some("across"),
    };
    let walls = tag_value("building") != Some("roof") && tag_value("building:part") != Some("roof");
    let wall_colour_key = if tag_value("building:colour").is_some() || !part { "building:colour" } else { "colour" };
    let material = if tag_value("building:material").is_some() {
        tag_value("building:material")
    } else if part {
        tag_value("material")
    } else {
        None
    };
    let wall = s3db::colour(tag_value(wall_colour_key)).or_else(|| s3db::wall_material(material)).unwrap_or(s3db::DEFAULT_WALL);
    let is_flat = shape == Roof::Flat;
    let roof_colour = s3db::colour(tag_value("roof:colour"))
        .or_else(|| s3db::roof_material(tag_value("roof:material")))
        .unwrap_or(if is_flat { s3db::DEFAULT_FLAT_ROOF } else { s3db::DEFAULT_PITCHED_ROOF });
    Spec { min_height, height, levels, inherited, walls, shape, roof, wall, roof_colour }
}

/// [height or NaN, room for the roof, wall top when height is unknown].
fn heights(spec: &Spec) -> [f64; 3] {
    if !spec.height.is_nan() {
        return [spec.height, (spec.height - spec.min_height).max(0.0), f64::NAN];
    }
    let wall_height = if !spec.levels.is_nan() { spec.levels * s3db::LEVEL } else { s3db::DEFAULT_WALLS.max(spec.min_height + s3db::LEVEL) };
    [f64::NAN, 40.0, wall_height.max(spec.min_height)]
}

/// Converts Mercator positions to local metres around (lat0, lon0).
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub lat0: f64,
    pub lon0: f64,
    metres_per_degree_lon: f64,
    metres_per_degree_lat: f64,
}

impl Local {
    pub fn new(lat0: f64, lon0: f64) -> Self {
        let metres_per_degree_lat = 6371008.8 * std::f64::consts::PI / 180.0;
        Local { lat0, lon0, metres_per_degree_lon: metres_per_degree_lat * lat0.to_radians().cos(), metres_per_degree_lat }
    }

    pub fn of(&self, merc: Point2) -> Point2 {
        let (lat, lon) = osm::mercator_to_latlon(merc);
        [(lon - self.lon0) * self.metres_per_degree_lon, (lat - self.lat0) * self.metres_per_degree_lat]
    }

    /// Local metres back to Mercator.
    pub fn merc(&self, local: Point2) -> Point2 {
        osm::latlon_to_mercator(self.lat0 + local[1] / self.metres_per_degree_lat, self.lon0 + local[0] / self.metres_per_degree_lon)
    }

    /// A ring in local metres, repeated points dropped; None when fewer than 3 are left.
    fn ring(&self, mercator_ring: &[Point2]) -> Option<Vec<Point2>> {
        let mut local_ring: Vec<Point2> = Vec::with_capacity(mercator_ring.len());
        for &merc in mercator_ring {
            let point = self.of(merc);
            if local_ring.last().is_none_or(|last| roofs::dist2(*last, point) > 1e-8) {
                local_ring.push(point);
            }
        }
        while local_ring.len() > 1 && roofs::dist2(local_ring[0], *local_ring.last().unwrap()) < 1e-8 {
            local_ring.pop();
        }
        (local_ring.len() >= 3).then_some(local_ring)
    }
}

/// One footprint of a building, resolved: rings in local metres (outer first, counter-clockwise), roof plan,
/// height of the top of the walls.
pub struct Solid {
    pub rings: Vec<Vec<Point2>>,
    pub plan: Plan,
    pub wall_top: f64,
}

impl Solid {
    /// Highest point of the roof.
    pub fn top(&self) -> f64 {
        self.wall_top + self.plan.height
    }
}

pub fn solids(dataset: &DataSet, prim: Primitive, spec: &Spec, local: &Local) -> Vec<Solid> {
    let mut solids = Vec::new();
    for footprint in footprints(dataset, prim) {
        let mut rings: Vec<Vec<Point2>> = Vec::new();
        for mercator_ring in &footprint {
            match local.ring(mercator_ring) {
                Some(ring) if rings.is_empty() => rings.push(roofs::ccw(ring)),
                Some(ring) => rings.push(ring),
                // an unusable outer ring drops the whole footprint
                None if rings.is_empty() => break,
                None => {}
            }
        }
        if rings.is_empty() {
            continue;
        }
        let [height, roof_room, unknown_height_wall_top] = heights(spec);
        let plan = roofs::make(spec.shape, &spec.roof, &rings[0], rings.len() > 1, roof_room);
        let wall_top = if height.is_nan() { unknown_height_wall_top } else { spec.min_height.max(height - plan.height) };
        solids.push(Solid { rings, plan, wall_top });
    }
    solids
}

/// Appends the geometry of one building or part.
pub fn build(dataset: &DataSet, prim: Primitive, selected: bool, over: Over, local: &Local, out: &mut Mesh) {
    let spec = spec(dataset, prim, over);
    // a previewed building keeps its true colours: the tint would hide the colour being tried
    let tint = selected && over.is_none();
    let (wall_colour, roof_colour) =
        if tint { (mix(spec.wall, SELECTED, 0.3), mix(spec.roof_colour, SELECTED, 0.3)) } else { (spec.wall, spec.roof_colour) };
    let edge = if selected { EDGE_SELECTED } else { EDGE };
    for solid in solids(dataset, prim, &spec, local) {
        emit(&solid.plan, &solid.rings, spec.min_height, solid.wall_top, spec.walls, wall_colour, roof_colour, edge, out);
    }
}

/// Local frame centred on a building.
pub fn local_for(dataset: &DataSet, prim: Primitive) -> Option<Local> {
    let (lat, lon) = osm::mercator_to_latlon(centre(dataset, prim)?);
    Some(Local::new(lat, lon))
}

/// roof:height that gives this pitch on this building (its own run: half width, or the whole width for a skillion),
/// at most the room under its height.
pub fn roof_height_for(dataset: &DataSet, prim: Primitive, over: Over, degrees: f64) -> Option<f64> {
    let mut spec = spec(dataset, prim, over);
    spec.roof.height = f64::NAN;
    spec.roof.levels = f64::NAN;
    spec.roof.angle = degrees;
    // capped by the room under a tagged height, as renderers do: a taller roof would push the walls underground
    let local = local_for(dataset, prim)?;
    solids(dataset, prim, &spec, &local).first().map(|solid| solid.plan.height)
}

/// What the map shows for a selected building: roof frame and outline in local metres, top and base.
pub struct Hint {
    pub local: Local,
    pub shape: Roof,
    /// [cx, cy, ux, uy, A, B] (see roofs::frame)
    pub frame: [f64; 6],
    pub direction: f64,
    pub outer: Vec<Point2>,
    pub top: f64,
    pub wall_top: f64,
    pub min_height: f64,
    /// Roof pitch in degrees (0 for a flat roof).
    pub pitch: f64,
    /// Bearings of the outer walls, in degrees.
    pub walls: Vec<f64>,
    /// Where the height comes from: "height", "levels", "building" (inherited by a part) or "default".
    /// English identifiers: display them through `i18n::translate`.
    pub source: &'static str,
}

pub fn hint(dataset: &DataSet, prim: Primitive, over: Over) -> Option<Hint> {
    let spec = spec(dataset, prim, over);
    let local = local_for(dataset, prim)?;
    let solid = solids(dataset, prim, &spec, &local).into_iter().next()?;
    let frame = roofs::frame(&solid.rings[0], &spec.roof, spec.shape);
    let source = if spec.inherited {
        "building"
    } else if !spec.height.is_nan() {
        "height"
    } else if !spec.levels.is_nan() {
        "levels"
    } else {
        "default"
    };
    let pitch = if spec.shape == Roof::Flat || solid.plan.run <= 0.0 { 0.0 } else { (solid.plan.height / solid.plan.run).atan().to_degrees() };
    let outer = &solid.rings[0];
    let walls = (0..outer.len())
        .filter_map(|i| {
            let (start, end) = (outer[i], outer[(i + 1) % outer.len()]);
            ((end[0] - start[0]).hypot(end[1] - start[1]) > 1.0).then(|| (end[0] - start[0]).atan2(end[1] - start[1]).to_degrees().rem_euclid(360.0))
        })
        .collect();
    Some(Hint {
        local,
        shape: spec.shape,
        frame,
        direction: spec.roof.direction,
        top: solid.top(),
        wall_top: solid.wall_top,
        min_height: spec.min_height,
        pitch,
        walls,
        source,
        outer: solid.rings.into_iter().next()?,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit(plan: &Plan, rings: &[Vec<Point2>], min_height: f64, wall_top: f64, walls: bool, wall_colour: u32, roof_colour: u32, edge: u32, out: &mut Mesh) {
    // walls (they follow the roof line: gables come out by themselves)
    if walls {
        for ring in rings {
            let count = ring.len();
            for i in 0..count {
                let (a, b, previous) = (ring[i], ring[(i + 1) % count], ring[(i + count - 1) % count]);
                wall(plan, a, b, min_height, wall_top, wall_colour, edge, out, 0);
                if corner(previous, a, b) {
                    out.line([a[0], a[1], min_height], [a[0], a[1], wall_top + plan.at(a[0], a[1])], edge);
                }
            }
        }
        if min_height > 0.05 {
            // floating part: close it from below
            for piece in roofs::trapezoids(rings) {
                let down = [0.0, 0.0, -1.0];
                for k in 1..piece.len() - 1 {
                    out.tri(
                        [piece[0][0], piece[0][1], min_height],
                        [piece[k][0], piece[k][1], min_height],
                        [piece[k + 1][0], piece[k + 1][1], min_height],
                        down,
                        down,
                        down,
                        wall_colour,
                    );
                }
            }
        }
    }
    if plan.shape == Roof::Onion {
        onion(plan, &rings[0], wall_top, roof_colour, out);
        if !walls {
            outline(rings, wall_top, edge, out);
        }
        return;
    }
    for (plane_index, polygon) in roofs::faces(plan, rings) {
        let plane = plan.planes[plane_index];
        let flat_normal = normalize(-plane[0], -plane[1], 1.0);
        let count = polygon.len() as f64;
        let face_centre = [polygon.iter().map(|point| point[0]).sum::<f64>() / count, polygon.iter().map(|point| point[1]).sum::<f64>() / count];
        for k in 0..polygon.len() {
            // fan from the centre: one triangle per edge, T-junctions included
            let (edge_start, edge_end) = (polygon[k], polygon[(k + 1) % polygon.len()]);
            let on_roof = |x: f64, y: f64| [x, y, wall_top + plan.at(x, y)];
            let (a, b, c) = (on_roof(face_centre[0], face_centre[1]), on_roof(edge_start[0], edge_start[1]), on_roof(edge_end[0], edge_end[1]));
            match &plan.smooth {
                Some(smooth) => out.tri(a, b, c, smooth.normal(a[0], a[1]), smooth.normal(b[0], b[1]), smooth.normal(c[0], c[1]), roof_colour),
                None => out.tri(a, b, c, flat_normal, flat_normal, flat_normal, roof_colour),
            }
            // edges: ridges and hips (another plane is lower just across), and the eaves of a wall-less roof
            let (mid_x, mid_y) = ((edge_start[0] + edge_end[0]) / 2.0, (edge_start[1] + edge_end[1]) / 2.0);
            let (ex, ey) = (edge_end[0] - edge_start[0], edge_end[1] - edge_start[1]);
            let edge_length = ex.hypot(ey);
            if edge_length < 1e-4 {
                continue;
            }
            // 3 cm across the edge, outside this face
            let (across_x, across_y) = (mid_x + ey / edge_length * 0.03, mid_y - ex / edge_length * 0.03);
            let inside = roofs::contains(rings, [across_x, across_y]);
            let crease = inside && plan.smooth.is_none() && plan.at(across_x, across_y) < plane[0] * across_x + plane[1] * across_y + plane[2] - 1e-3;
            if crease || (!inside && !walls) {
                out.line(b, c, edge);
            }
        }
    }
}

/// Wall a→b from min_height up to the roof line, split where the lowest roof plane changes.
#[allow(clippy::too_many_arguments)]
fn wall(plan: &Plan, a: Point2, b: Point2, min_height: f64, wall_top: f64, colour: u32, edge: u32, out: &mut Mesh, depth: u32) {
    let (plane_index_a, plane_index_b) = (plan.lowest(a[0], a[1]), plan.lowest(b[0], b[1]));
    if plane_index_a != plane_index_b && depth < 24 {
        let (plane_a, plane_b) = (plan.planes[plane_index_a], plan.planes[plane_index_b]);
        // height of plane a above plane b
        let difference = |point: Point2| (plane_a[0] - plane_b[0]) * point[0] + (plane_a[1] - plane_b[1]) * point[1] + plane_a[2] - plane_b[2];
        let (difference_at_a, difference_at_b) = (difference(a), difference(b));
        if difference_at_b > 1e-9 && difference_at_a <= 0.0 {
            let t = difference_at_a / (difference_at_a - difference_at_b);
            if t > 1e-6 && t < 1.0 - 1e-6 {
                let split = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                wall(plan, a, split, min_height, wall_top, colour, edge, out, depth + 1);
                wall(plan, split, b, min_height, wall_top, colour, edge, out, depth + 1);
                return;
            }
        }
    }
    let (top_a, top_b) = (wall_top + plan.at(a[0], a[1]), wall_top + plan.at(b[0], b[1]));
    let (bottom_a, bottom_b, upper_b, upper_a) =
        ([a[0], a[1], min_height], [b[0], b[1], min_height], [b[0], b[1], min_height.max(top_b)], [a[0], a[1], min_height.max(top_a)]);
    if top_a - min_height > 0.01 || top_b - min_height > 0.01 {
        out.quad(bottom_a, bottom_b, upper_b, upper_a, colour);
        out.line(upper_a, upper_b, edge);
        out.line(bottom_a, bottom_b, edge);
    }
}

/// A visible corner between two wall segments (keeps round towers free of vertical lines).
fn corner(previous: Point2, a: Point2, b: Point2) -> bool {
    let (x1, y1, x2, y2) = (a[0] - previous[0], a[1] - previous[1], b[0] - a[0], b[1] - a[1]);
    let length_product = x1.hypot(y1) * x2.hypot(y2);
    length_product > 1e-9 && (x1 * x2 + y1 * y2) / length_product < 20f64.to_radians().cos()
}

fn outline(rings: &[Vec<Point2>], z: f64, edge: u32, out: &mut Mesh) {
    for ring in rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            out.line([a[0], a[1], z], [b[0], b[1], z], edge);
        }
    }
}

/// Onion dome: rings of the footprint scaled around its centroid, bulging out then closing to a tip.
fn onion(plan: &Plan, outer: &[Point2], wall_top: f64, colour: u32, out: &mut Mesh) {
    let (cx, cy, height) = (plan.cx, plan.cy, plan.height);
    let profile = &roofs::ONION;
    let count = outer.len();
    let rings: Vec<Vec<[f64; 3]>> = profile
        .iter()
        .map(|&[scale, height_fraction]| {
            outer.iter().map(|point| [cx + (point[0] - cx) * scale, cy + (point[1] - cy) * scale, wall_top + height * height_fraction]).collect()
        })
        .collect();
    let normal = |point: [f64; 3], profile_index: usize| {
        let (dx, dy) = (point[0] - cx, point[1] - cy);
        let distance = dx.hypot(dy);
        if distance < 1e-6 {
            return [0.0, 0.0, 1.0];
        }
        let (below, above) = (profile_index.saturating_sub(1), (profile_index + 1).min(profile.len() - 1));
        let (radius_change, height_change) = ((profile[above][0] - profile[below][0]) * plan.radius, (profile[above][1] - profile[below][1]) * height);
        normalize(dx / distance * height_change, dy / distance * height_change, -radius_change)
    };
    for k in 0..profile.len() - 1 {
        for i in 0..count {
            let (a, b, c, d) = (rings[k][i], rings[k][(i + 1) % count], rings[k + 1][(i + 1) % count], rings[k + 1][i]);
            out.tri(a, b, c, normal(a, k), normal(b, k), normal(c, k + 1), colour);
            if profile[k + 1][0] > 0.0 {
                out.tri(a, c, d, normal(a, k), normal(c, k + 1), normal(d, k + 1), colour);
            }
        }
    }
}

fn normalize(x: f64, y: f64, z: f64) -> [f64; 3] {
    let length = (x * x + y * y + z * z).sqrt();
    [x / length, y / length, z / length]
}

/// `a` blended towards `b` by `t` (0..1), per 8-bit channel of 0xRRGGBB colours.
pub fn mix(a: u32, b: u32, t: f64) -> u32 {
    let channel = |colour: u32, shift: u32| ((colour >> shift) & 255) as f64;
    let blend = |shift: u32| ((channel(a, shift) * (1.0 - t) + channel(b, shift) * t).round() as u32) << shift;
    blend(16) | blend(8) | blend(0)
}

/// The way members of a relation, as way indices.
pub fn is_way_member(dataset: &DataSet, relation: u32) -> impl Iterator<Item = u32> + '_ {
    dataset.relations[relation as usize].members.iter().filter(|member| member.kind == Kind::Way).filter_map(|member| match dataset.by_id(Kind::Way, member.id) {
        Some(Primitive::Way(way)) => Some(way),
        _ => None,
    })
}

/// Walls and roof of one footprint in local metres (tests).
#[cfg(test)]
pub fn emit_for_test(plan: &Plan, rings: &[Vec<Point2>], min_height: f64, wall_top: f64, out: &mut Mesh) {
    emit(plan, rings, min_height, wall_top, true, s3db::DEFAULT_WALL, s3db::DEFAULT_PITCHED_ROOF, EDGE, out);
}
