//! One building outline or building:part (closed way or multipolygon) to triangles and edge lines, following
//! Simple 3D Buildings (port of josm-3d-buildings BuildingMesher). The ground is flat at z = 0: OSM heights are
//! measured from it. Coordinates are local metres (x east, y north, z up) around an origin.

use crate::roofs::{self, P, Plan, RoofTags};
use crate::s3db::{self, Roof};
use crate::Mesh;
use osm::{DataSet, Kind, Prim};

pub const EDGE: u32 = 0x1E1E1E;
pub const EDGE_SELECTED: u32 = 0xFF8C00;
pub const SELECTED: u32 = 0xFF9A1F;

pub fn is_part(ds: &DataSet, p: Prim) -> bool {
    ds.tag(p, "building:part").is_some_and(|v| v != "no")
}

pub fn is_building(ds: &DataSet, p: Prim) -> bool {
    ds.tag(p, "building").is_some_and(|v| v != "no")
}

pub fn is_area(ds: &DataSet, p: Prim) -> bool {
    if !ds.is_live(p) {
        return false;
    }
    match p {
        Prim::Way(w) => ds.ways[w as usize].is_closed() && ds.ways[w as usize].nodes.len() >= 4,
        Prim::Rel(_) => ds.tag(p, "type") == Some("multipolygon"),
        Prim::Node(_) => false,
    }
}

pub fn is_candidate(ds: &DataSet, p: Prim) -> bool {
    (is_part(ds, p) || is_building(ds, p)) && is_area(ds, p)
}

/// Outer rings, each followed by its inner rings, in Mercator metres (closing point dropped).
pub fn footprints(ds: &DataSet, p: Prim) -> Vec<Vec<Vec<P>>> {
    let pos = |ring: &[u32]| -> Vec<P> { ring.iter().map(|&n| ds.nodes[n as usize].pos).collect() };
    match p {
        Prim::Way(w) => {
            let n = &ds.ways[w as usize].nodes;
            vec![vec![pos(&n[..n.len() - 1])]]
        }
        Prim::Rel(r) => {
            let rings = osm::mp_rings(ds, r);
            let outers: Vec<Vec<P>> = rings.iter().filter(|x| x.1).map(|x| pos(&x.0)).collect();
            let inners: Vec<Vec<P>> = rings.iter().filter(|x| !x.1).map(|x| pos(&x.0)).collect();
            outers
                .into_iter()
                .map(|o| {
                    let mut g = vec![o.clone()];
                    g.extend(inners.iter().filter(|i| osm::point_in_ring(i[0], &o)).cloned());
                    g
                })
                .collect()
        }
        Prim::Node(_) => Vec::new(),
    }
}

/// Mean of the outer ring points (Mercator): where a part is, for outline lookups.
pub fn centre(ds: &DataSet, p: Prim) -> Option<P> {
    let (mut s, mut n) = ([0.0, 0.0], 0.0);
    for fp in footprints(ds, p) {
        for q in &fp[0] {
            s = [s[0] + q[0], s[1] + q[1]];
            n += 1.0;
        }
    }
    (n > 0.0).then(|| [s[0] / n, s[1] / n])
}

fn contains(ds: &DataSet, p: Prim, c: P) -> bool {
    footprints(ds, p).iter().any(|fp| roofs::contains(fp, c))
}

/// A point inside the area: its centre, or for concave shapes whose centre falls outside, a point on a scan line.
pub fn inner(ds: &DataSet, p: Prim) -> Option<P> {
    let c = centre(ds, p)?;
    if contains(ds, p, c) {
        return Some(c);
    }
    let fps = footprints(ds, p);
    let ring = &fps.first()?[0];
    let y = c[1] + 1e-4;
    let mut xs: Vec<f64> = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a[1] > y) != (b[1] > y) {
            xs.push(a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.chunks_exact(2).map(|x| [(x[0] + x[1]) / 2.0, y]).find(|&q| contains(ds, p, q)).or(Some(c))
}

/// Building and part areas whose index box touches `env` (ways from the spatial index, relations scanned).
pub fn areas_in(ds: &DataSet, env: [f64; 4], keep: impl Fn(Prim) -> bool) -> Vec<Prim> {
    let mut out: Vec<Prim> = ds.query(env).filter(|&q| matches!(q, Prim::Way(_)) && keep(q)).collect();
    for r in 0..ds.rels.len() as u32 {
        let q = Prim::Rel(r);
        if keep(q) && ds.prim_bbox(q).is_some_and(|b| b[0] <= env[2] && b[2] >= env[0] && b[1] <= env[3] && b[3] >= env[1]) {
            out.push(q);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// type=building relations that have `p` as a member, with its role.
fn building_rels(ds: &DataSet, p: Prim) -> Vec<u32> {
    ds.parent_rels(p).into_iter().filter(|&r| ds.tag(Prim::Rel(r), "type") == Some("building")).collect()
}

fn members_with_role(ds: &DataSet, r: u32, role: &str) -> Vec<Prim> {
    ds.rels[r as usize].members.iter().filter(|m| ds.strings.str(m.role) == role).filter_map(|m| ds.by_id(m.kind, m.id)).collect()
}

/// The outline a part belongs to: role outline of a type=building relation, else an outline around its centre.
pub fn outline_of(ds: &DataSet, part: Prim) -> Option<Prim> {
    for r in building_rels(ds, part) {
        if let Some(&o) = members_with_role(ds, r, "outline").first() {
            return Some(o);
        }
    }
    let c = inner(ds, part)?;
    areas_in(ds, [c[0], c[1], c[0], c[1]], |q| q != part && is_building(ds, q) && !is_part(ds, q) && is_area(ds, q)).into_iter().find(|&q| contains(ds, q, c))
}

/// building:part areas of an outline (relation members, else parts whose centre is inside).
pub fn parts_of(ds: &DataSet, outline: Prim) -> Vec<Prim> {
    let mut res: Vec<Prim> = Vec::new();
    for r in building_rels(ds, outline) {
        res.extend(members_with_role(ds, r, "part").into_iter().filter(|&q| is_part(ds, q)));
    }
    if let Some(b) = ds.prim_bbox(outline) {
        for q in areas_in(ds, b, |q| q != outline && is_part(ds, q) && is_area(ds, q)) {
            if !res.contains(&q) && inner(ds, q).is_some_and(|c| contains(ds, outline, c)) {
                res.push(q);
            }
        }
    }
    res
}

/// Only the parts are drawn when they cover the outline (OSM2World hides the outline only then; a partly
/// covered outline is drawn whole, parts included). Coverage is sampled on a grid.
pub fn hidden(ds: &DataSet, outline: Prim) -> bool {
    if is_part(ds, outline) {
        return false;
    }
    let parts = parts_of(ds, outline);
    if parts.is_empty() {
        return false;
    }
    let Some(b) = ds.prim_bbox(outline) else { return false };
    let (mut inside, mut covered) = (0, 0);
    for i in 0..24 {
        for j in 0..24 {
            let q = [b[0] + (b[2] - b[0]) * (i as f64 + 0.5) / 24.0, b[1] + (b[3] - b[1]) * (j as f64 + 0.5) / 24.0];
            if contains(ds, outline, q) {
                inside += 1;
                if parts.iter().any(|&p| contains(ds, p, q)) {
                    covered += 1;
                }
            }
        }
    }
    inside == 0 || covered as f64 >= 0.98 * inside as f64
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
pub fn tag<'a>(ds: &'a DataSet, p: Prim, over: Over<'a>, k: &str) -> Option<&'a str> {
    match over.and_then(|o| o.iter().find(|t| t.0 == k)) {
        Some(t) => t.1.as_deref(),
        None => ds.tag(p, k),
    }
}

pub fn spec(ds: &DataSet, p: Prim, over: Over) -> Spec {
    let t = |k: &str| tag(ds, p, over, k);
    let part = is_part(ds, p);
    let mut height = s3db::length(t("height"));
    let mut levels = s3db::number(t("building:levels"));
    let mh = s3db::length(t("min_height"));
    let ml = s3db::number(t("building:min_level"));
    let min_height = if !mh.is_nan() { mh } else if !ml.is_nan() { ml * s3db::LEVEL } else { 0.0 };
    let mut inherited = false;
    if part && height.is_nan() && levels.is_nan() {
        // parts inherit from their building (OSM2World)
        if let Some(o) = outline_of(ds, p) {
            height = s3db::length(ds.tag(o, "height"));
            levels = s3db::number(ds.tag(o, "building:levels"));
            inherited = !height.is_nan() || !levels.is_nan();
        }
    }
    let shape = s3db::shape(t("roof:shape"));
    let roof = RoofTags {
        height: s3db::length(t("roof:height")),
        angle: s3db::number(t("roof:angle")),
        levels: s3db::number(t("roof:levels")),
        direction: s3db::direction(t("roof:direction")),
        across: t("roof:orientation") == Some("across"),
    };
    let walls = t("building") != Some("roof") && t("building:part") != Some("roof");
    let wall_key = if t("building:colour").is_some() || !part { "building:colour" } else { "colour" };
    let material = if t("building:material").is_some() { t("building:material") } else if part { t("material") } else { None };
    let wall = s3db::colour(t(wall_key)).or_else(|| s3db::wall_material(material)).unwrap_or(s3db::DEFAULT_WALL);
    let flat = shape == Roof::Flat;
    let roof_colour = s3db::colour(t("roof:colour"))
        .or_else(|| s3db::roof_material(t("roof:material")))
        .unwrap_or(if flat { s3db::DEFAULT_FLAT_ROOF } else { s3db::DEFAULT_PITCHED_ROOF });
    Spec { min_height, height, levels, inherited, walls, shape, roof, wall, roof_colour }
}

/// [height or NaN, room for the roof, wall top when height is unknown].
fn heights(s: &Spec) -> [f64; 3] {
    if !s.height.is_nan() {
        return [s.height, (s.height - s.min_height).max(0.0), f64::NAN];
    }
    let walls = if !s.levels.is_nan() { s.levels * s3db::LEVEL } else { s3db::DEFAULT_WALLS.max(s.min_height + s3db::LEVEL) };
    [f64::NAN, 40.0, walls.max(s.min_height)]
}

/// Converts Mercator positions to local metres around (lat0, lon0).
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub lat0: f64,
    pub lon0: f64,
    kx: f64,
    ky: f64,
}

impl Local {
    pub fn new(lat0: f64, lon0: f64) -> Self {
        let ky = 6371008.8 * std::f64::consts::PI / 180.0;
        Local { lat0, lon0, kx: ky * lat0.to_radians().cos(), ky }
    }

    pub fn of(&self, merc: P) -> P {
        let (lat, lon) = osm::to_latlon(merc);
        [(lon - self.lon0) * self.kx, (lat - self.lat0) * self.ky]
    }

    /// Local metres back to Mercator.
    pub fn merc(&self, p: P) -> P {
        osm::to_merc(self.lat0 + p[1] / self.ky, self.lon0 + p[0] / self.kx)
    }

    /// A ring in local metres, repeated points dropped; None when fewer than 3 are left.
    fn ring(&self, r: &[P]) -> Option<Vec<P>> {
        let mut out: Vec<P> = Vec::with_capacity(r.len());
        for &m in r {
            let q = self.of(m);
            if out.last().is_none_or(|l| roofs::dist2(*l, q) > 1e-8) {
                out.push(q);
            }
        }
        while out.len() > 1 && roofs::dist2(out[0], *out.last().unwrap()) < 1e-8 {
            out.pop();
        }
        (out.len() >= 3).then_some(out)
    }
}

/// One footprint of a building, resolved: rings in local metres (outer first, counter-clockwise), roof plan,
/// height of the top of the walls.
pub struct Solid {
    pub rings: Vec<Vec<P>>,
    pub plan: Plan,
    pub wall_top: f64,
}

impl Solid {
    /// Highest point of the roof.
    pub fn top(&self) -> f64 {
        self.wall_top + self.plan.height
    }
}

pub fn solids(ds: &DataSet, p: Prim, s: &Spec, local: &Local) -> Vec<Solid> {
    let mut out = Vec::new();
    for fp in footprints(ds, p) {
        let mut rings: Vec<Vec<P>> = Vec::new();
        for r in &fp {
            match local.ring(r) {
                Some(r) if rings.is_empty() => rings.push(roofs::ccw(r)),
                Some(r) => rings.push(r),
                None if rings.is_empty() => break,
                None => {}
            }
        }
        if rings.is_empty() {
            continue;
        }
        let h = heights(s);
        let plan = roofs::make(s.shape, &s.roof, &rings[0], rings.len() > 1, h[1]);
        let wall_top = if h[0].is_nan() { h[2] } else { s.min_height.max(h[0] - plan.height) };
        out.push(Solid { rings, plan, wall_top });
    }
    out
}

/// Appends the geometry of one building or part.
pub fn build(ds: &DataSet, p: Prim, selected: bool, over: Over, local: &Local, out: &mut Mesh) {
    let s = spec(ds, p, over);
    // a previewed building keeps its true colours: the tint would hide the colour being tried
    let tint = selected && over.is_none();
    let (wall_c, roof_c) = if tint { (mix(s.wall, SELECTED, 0.3), mix(s.roof_colour, SELECTED, 0.3)) } else { (s.wall, s.roof_colour) };
    let edge = if selected { EDGE_SELECTED } else { EDGE };
    for so in solids(ds, p, &s, local) {
        emit(&so.plan, &so.rings, s.min_height, so.wall_top, s.walls, wall_c, roof_c, edge, out);
    }
}

/// Local frame centred on a building.
pub fn local_for(ds: &DataSet, p: Prim) -> Option<Local> {
    let (lat, lon) = osm::to_latlon(centre(ds, p)?);
    Some(Local::new(lat, lon))
}

/// roof:height that gives this pitch on this building (its own run: half width, or the whole width for a skillion),
/// at most the room under its height.
pub fn roof_height_for(ds: &DataSet, p: Prim, over: Over, degrees: f64) -> Option<f64> {
    let mut s = spec(ds, p, over);
    s.roof.height = f64::NAN;
    s.roof.levels = f64::NAN;
    s.roof.angle = degrees;
    // capped by the room under a tagged height, as renderers do: a taller roof would push the walls underground
    let local = local_for(ds, p)?;
    solids(ds, p, &s, &local).first().map(|so| so.plan.height)
}

/// What the map shows for a selected building: roof frame and outline in local metres, top and base.
pub struct Hint {
    pub local: Local,
    pub shape: Roof,
    /// [cx, cy, ux, uy, A, B] (see roofs::frame)
    pub frame: [f64; 6],
    pub direction: f64,
    pub outer: Vec<P>,
    pub top: f64,
    pub wall_top: f64,
    pub min_height: f64,
    /// Roof pitch in degrees (0 for a flat roof).
    pub pitch: f64,
    /// Bearings of the outer walls, in degrees.
    pub walls: Vec<f64>,
    /// Where the height comes from: "height", "niveaux", "bâtiment" or "défaut".
    pub source: &'static str,
}

pub fn hint(ds: &DataSet, p: Prim, over: Over) -> Option<Hint> {
    let s = spec(ds, p, over);
    let local = local_for(ds, p)?;
    let so = solids(ds, p, &s, &local).into_iter().next()?;
    let frame = roofs::frame(&so.rings[0], &s.roof, s.shape);
    let source = if s.inherited { "bâtiment" } else if !s.height.is_nan() { "height" } else if !s.levels.is_nan() { "niveaux" } else { "défaut" };
    let pitch = if s.shape == Roof::Flat || so.plan.run <= 0.0 { 0.0 } else { (so.plan.height / so.plan.run).atan().to_degrees() };
    let o = &so.rings[0];
    let walls = (0..o.len())
        .filter_map(|i| {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            ((b[0] - a[0]).hypot(b[1] - a[1]) > 1.0).then(|| (b[0] - a[0]).atan2(b[1] - a[1]).to_degrees().rem_euclid(360.0))
        })
        .collect();
    Some(Hint { local, shape: s.shape, frame, direction: s.roof.direction, top: so.top(), wall_top: so.wall_top, min_height: s.min_height, pitch, walls, source, outer: so.rings.into_iter().next()? })
}

#[allow(clippy::too_many_arguments)]
fn emit(plan: &Plan, rings: &[Vec<P>], min_h: f64, wall_top: f64, walls: bool, wall_c: u32, roof_c: u32, edge: u32, out: &mut Mesh) {
    // walls (they follow the roof line: gables come out by themselves)
    if walls {
        for ring in rings {
            let n = ring.len();
            for i in 0..n {
                let (a, b, prev) = (ring[i], ring[(i + 1) % n], ring[(i + n - 1) % n]);
                wall(plan, a, b, min_h, wall_top, wall_c, edge, out, 0);
                if corner(prev, a, b) {
                    out.line([a[0], a[1], min_h], [a[0], a[1], wall_top + plan.at(a[0], a[1])], edge);
                }
            }
        }
        if min_h > 0.05 {
            // floating part: close it from below
            for t in roofs::trapezoids(rings) {
                let n = [0.0, 0.0, -1.0];
                for k in 1..t.len() - 1 {
                    out.tri([t[0][0], t[0][1], min_h], [t[k][0], t[k][1], min_h], [t[k + 1][0], t[k + 1][1], min_h], n, n, n, wall_c);
                }
            }
        }
    }
    if plan.shape == Roof::Onion {
        onion(plan, &rings[0], wall_top, roof_c, out);
        if !walls {
            outline(rings, wall_top, edge, out);
        }
        return;
    }
    // roof faces
    for (pi, poly) in roofs::faces(plan, rings) {
        let pl = plan.planes[pi];
        let flat_n = norm(-pl[0], -pl[1], 1.0);
        let n = poly.len() as f64;
        let c = [poly.iter().map(|q| q[0]).sum::<f64>() / n, poly.iter().map(|q| q[1]).sum::<f64>() / n];
        for k in 0..poly.len() {
            // fan from the centre: one triangle per edge, T-junctions included
            let (q0, q1) = (poly[k], poly[(k + 1) % poly.len()]);
            let za = |x: f64, y: f64| [x, y, wall_top + plan.at(x, y)];
            let (a, b, cc) = (za(c[0], c[1]), za(q0[0], q0[1]), za(q1[0], q1[1]));
            match &plan.smooth {
                Some(sm) => out.tri(a, b, cc, sm.normal(a[0], a[1]), sm.normal(b[0], b[1]), sm.normal(cc[0], cc[1]), roof_c),
                None => out.tri(a, b, cc, flat_n, flat_n, flat_n, roof_c),
            }
            // edges: ridges and hips (another plane is lower just across), and the eaves of a wall-less roof
            let (mx, my, ex, ey) = ((q0[0] + q1[0]) / 2.0, (q0[1] + q1[1]) / 2.0, q1[0] - q0[0], q1[1] - q0[1]);
            let el = ex.hypot(ey);
            if el < 1e-4 {
                continue;
            }
            let (ox, oy) = (mx + ey / el * 0.03, my - ex / el * 0.03);
            let inside = roofs::contains(rings, [ox, oy]);
            let crease = inside && plan.smooth.is_none() && plan.at(ox, oy) < pl[0] * ox + pl[1] * oy + pl[2] - 1e-3;
            if crease || (!inside && !walls) {
                out.line(b, cc, edge);
            }
        }
    }
}

/// Wall a→b from min_h up to the roof line, split where the lowest roof plane changes.
#[allow(clippy::too_many_arguments)]
fn wall(plan: &Plan, a: P, b: P, min_h: f64, wall_top: f64, col: u32, edge: u32, out: &mut Mesh, depth: u32) {
    let (ia, ib) = (plan.lowest(a[0], a[1]), plan.lowest(b[0], b[1]));
    if ia != ib && depth < 24 {
        let (pa, pb) = (plan.planes[ia], plan.planes[ib]);
        let g = |p: P| (pa[0] - pb[0]) * p[0] + (pa[1] - pb[1]) * p[1] + pa[2] - pb[2];
        let (g0, g1) = (g(a), g(b));
        if g1 > 1e-9 && g0 <= 0.0 {
            let t = g0 / (g0 - g1);
            if t > 1e-6 && t < 1.0 - 1e-6 {
                let m = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                wall(plan, a, m, min_h, wall_top, col, edge, out, depth + 1);
                wall(plan, m, b, min_h, wall_top, col, edge, out, depth + 1);
                return;
            }
        }
    }
    let (ta, tb) = (wall_top + plan.at(a[0], a[1]), wall_top + plan.at(b[0], b[1]));
    let (a0, b0, b1, a1) = ([a[0], a[1], min_h], [b[0], b[1], min_h], [b[0], b[1], min_h.max(tb)], [a[0], a[1], min_h.max(ta)]);
    if ta - min_h > 0.01 || tb - min_h > 0.01 {
        out.quad(a0, b0, b1, a1, col);
        out.line(a1, b1, edge);
        out.line(a0, b0, edge);
    }
}

/// A visible corner between two wall segments (keeps round towers free of vertical lines).
fn corner(prev: P, a: P, b: P) -> bool {
    let (x1, y1, x2, y2) = (a[0] - prev[0], a[1] - prev[1], b[0] - a[0], b[1] - a[1]);
    let l = x1.hypot(y1) * x2.hypot(y2);
    l > 1e-9 && (x1 * x2 + y1 * y2) / l < 20f64.to_radians().cos()
}

fn outline(rings: &[Vec<P>], z: f64, edge: u32, out: &mut Mesh) {
    for r in rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            out.line([a[0], a[1], z], [b[0], b[1], z], edge);
        }
    }
}

/// Onion dome: rings of the footprint scaled around its centroid, bulging out then closing to a tip.
fn onion(plan: &Plan, outer: &[P], wall_top: f64, col: u32, out: &mut Mesh) {
    let (cx, cy, h) = (plan.cx, plan.cy, plan.height);
    let prof = &roofs::ONION;
    let n = outer.len();
    let pts: Vec<Vec<[f64; 3]>> = prof.iter().map(|pr| outer.iter().map(|p| [cx + (p[0] - cx) * pr[0], cy + (p[1] - cy) * pr[0], wall_top + h * pr[1]]).collect()).collect();
    let normal = |p: [f64; 3], k: usize| {
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let m = dx.hypot(dy);
        if m < 1e-6 {
            return [0.0, 0.0, 1.0];
        }
        let (k0, k1) = (k.saturating_sub(1), (k + 1).min(prof.len() - 1));
        let (dr, dz) = ((prof[k1][0] - prof[k0][0]) * plan.radius, (prof[k1][1] - prof[k0][1]) * h);
        norm(dx / m * dz, dy / m * dz, -dr)
    };
    for k in 0..prof.len() - 1 {
        for i in 0..n {
            let (a, b, c, d) = (pts[k][i], pts[k][(i + 1) % n], pts[k + 1][(i + 1) % n], pts[k + 1][i]);
            out.tri(a, b, c, normal(a, k), normal(b, k), normal(c, k + 1), col);
            if prof[k + 1][0] > 0.0 {
                out.tri(a, c, d, normal(a, k), normal(c, k + 1), normal(d, k + 1), col);
            }
        }
    }
}

fn norm(x: f64, y: f64, z: f64) -> [f64; 3] {
    let l = (x * x + y * y + z * z).sqrt();
    [x / l, y / l, z / l]
}

pub fn mix(a: u32, b: u32, t: f64) -> u32 {
    let ch = |c: u32, s: u32| ((c >> s) & 255) as f64;
    let m = |s: u32| ((ch(a, s) * (1.0 - t) + ch(b, s) * t).round() as u32) << s;
    m(16) | m(8) | m(0)
}

/// Kind check used by the scene: members of relations that are areas.
pub fn is_way_member(ds: &DataSet, r: u32) -> impl Iterator<Item = u32> + '_ {
    ds.rels[r as usize].members.iter().filter(|m| m.kind == Kind::Way).filter_map(|m| match ds.by_id(Kind::Way, m.id) {
        Some(Prim::Way(w)) => Some(w),
        _ => None,
    })
}

/// Walls and roof of one footprint in local metres (tests).
#[cfg(test)]
pub fn emit_for_test(plan: &Plan, rings: &[Vec<P>], min_h: f64, wall_top: f64, out: &mut Mesh) {
    emit(plan, rings, min_h, wall_top, true, s3db::DEFAULT_WALL, s3db::DEFAULT_PITCHED_ROOF, EDGE, out);
}
