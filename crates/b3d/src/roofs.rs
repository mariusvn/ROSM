//! Roof and wall geometry (port of josm-3d-buildings Roofs, itself from the World Capital generator).
//!
//! A roof is the minimum of planes z = gx·x + gy·y + c above the top of the walls: two planes give a ridge,
//! four a hip, tangent planes a vault or a faceted dome. Each roof face is the part of the footprint where its
//! plane is the lowest; walls follow the roof line, so gables close the roof by themselves.
//! Frame: u along the ridge (longest side, unless roof:orientation=across or roof:direction), v across.

use crate::s3db::{LEVEL, Roof};

pub type P = [f64; 2];

/// Default slope of pitched roofs (degrees).
pub const PITCH: f64 = 25.0;

/// What the tags say about the roof; every field is optional (NaN).
#[derive(Clone, Copy, Debug)]
pub struct RoofTags {
    pub height: f64,
    pub angle: f64,
    pub levels: f64,
    pub direction: f64,
    pub across: bool,
}

impl Default for RoofTags {
    fn default() -> Self {
        RoofTags { height: f64::NAN, angle: f64::NAN, levels: f64::NAN, direction: f64::NAN, across: false }
    }
}

/// Normal of a smooth surface (dome, vault, cone): shaded facets without edges.
#[derive(Clone, Copy, Debug)]
pub enum Smooth {
    Dome { c: P, r: f64, h: f64 },
    Round { c: P, v: P, b: f64, h: f64 },
    Cone { c: P, r: f64, h: f64 },
}

impl Smooth {
    pub fn normal(&self, x: f64, y: f64) -> [f64; 3] {
        match *self {
            Smooth::Dome { c, r, h } => {
                let (dx, dy) = (x - c[0], y - c[1]);
                let m = dx.hypot(dy);
                if m < 1e-3 { [0.0, 0.0, 1.0] } else { up(dx / m, dy / m, ellipse(m, r, h)) }
            }
            Smooth::Round { c, v, b, h } => up(v[0], v[1], ellipse((x - c[0]) * v[0] + (y - c[1]) * v[1], b, h)),
            Smooth::Cone { c, r, h } => {
                let (dx, dy) = (x - c[0], y - c[1]);
                let m = dx.hypot(dy);
                if m < 1e-3 { [0.0, 0.0, 1.0] } else { up(dx / m, dy / m, -h / r) }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub shape: Roof,
    pub height: f64,
    /// [gx, gy, c]
    pub planes: Vec<[f64; 3]>,
    pub smooth: Option<Smooth>,
    /// Centre and radius, for the onion.
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
    /// Horizontal distance the roof rises over (half width, whole width for a skillion): pitch = atan(height / run).
    pub run: f64,
}

impl Plan {
    pub fn at(&self, x: f64, y: f64) -> f64 {
        self.planes.iter().map(|p| p[0] * x + p[1] * y + p[2]).fold(f64::MAX, f64::min)
    }

    pub fn lowest(&self, x: f64, y: f64) -> usize {
        let mut best = (0, f64::MAX);
        for (i, p) in self.planes.iter().enumerate() {
            let v = p[0] * x + p[1] * y + p[2];
            if v < best.1 {
                best = (i, v);
            }
        }
        best.0
    }

    /// Plane of gradient g with height h at (x, y).
    fn plane(&mut self, gx: f64, gy: f64, x: f64, y: f64, h: f64) {
        self.planes.push([gx, gy, h - gx * x - gy * y]);
    }

    fn gable(&mut self, h: f64, b: f64, c: P, v: P) {
        let k = h / b;
        self.plane(-k * v[0], -k * v[1], c[0], c[1], h);
        self.plane(k * v[0], k * v[1], c[0], c[1], h);
    }

    /// One plane per wall of a convex footprint, rising inwards with slope k, from height lift, shift metres inside.
    fn edges(&mut self, outer: &[P], k: impl Fn(usize) -> f64, lift: f64, shift: f64) {
        for i in 0..outer.len() {
            let (a, b) = (outer[i], outer[(i + 1) % outer.len()]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let len = ex.hypot(ey);
            if len < 0.05 {
                continue;
            }
            let (nx, ny, s) = (-ey / len, ex / len, k(i));
            self.plane(s * nx, s * ny, a[0] + nx * shift, a[1] + ny * shift, lift);
        }
    }
}

/// Roof plan over a counter-clockwise outer ring; `max_height` is the room between min_height and height.
pub fn make(shape: Roof, tags: &RoofTags, outer: &[P], has_holes: bool, max_height: f64) -> Plan {
    let mut plan = Plan { shape, height: 0.0, planes: Vec::new(), smooth: None, cx: 0.0, cy: 0.0, radius: 0.0, run: 0.0 };
    if shape == Roof::Flat {
        plan.planes.push([0.0, 0.0, 0.0]);
        return plan;
    }
    let convex = !has_holes && convex(outer);
    let f = frame(outer, tags, shape);
    let (c, u, a, b) = ([f[0], f[1]], [f[2], f[3]], f[4], f[5]);
    let v = [-u[1], u[0]];
    let ctr = centroid(outer);
    let r = outer.iter().map(|p| (p[0] - ctr[0]).hypot(p[1] - ctr[1])).fold(0.0, f64::max);
    (plan.cx, plan.cy, plan.radius) = (ctr[0], ctr[1], r);
    let edge_family = matches!(shape, Roof::Hipped | Roof::Pyramidal | Roof::Mansard);
    let d = if tags.direction.is_nan() { v } else { [tags.direction.to_radians().sin(), tags.direction.to_radians().cos()] };
    let (mut s_min, mut s_max) = (f64::MAX, f64::MIN);
    for p in outer {
        let s = p[0] * d[0] + p[1] * d[1];
        s_min = s_min.min(s);
        s_max = s_max.max(s);
    }
    let m = if convex && edge_family { deepest(outer) } else { b };
    let run = match shape {
        Roof::Skillion => s_max - s_min,
        Roof::Dome | Roof::Onion | Roof::Cone => r,
        _ if edge_family && convex => m,
        _ => b,
    };
    let tan = |deg: f64| deg.to_radians().tan();
    let def = match shape {
        Roof::Skillion => tan(12.0) * run,
        Roof::Pyramidal => tan(30.0) * run,
        Roof::Gambrel => run * 0.8,
        Roof::Mansard => (run * 0.9).min(4.0),
        Roof::Round => run * 0.6,
        Roof::Dome => run,
        Roof::Onion => run * 1.6,
        Roof::Cone => tan(55.0) * run,
        _ => tan(PITCH) * run,
    };
    let h = height(tags, run, def, max_height);
    plan.height = h;
    plan.run = run;
    plan.smooth = match shape {
        Roof::Dome => Some(Smooth::Dome { c: ctr, r, h }),
        Roof::Round => Some(Smooth::Round { c, v, b, h }),
        Roof::Cone => Some(Smooth::Cone { c: ctr, r, h }),
        _ => None,
    };
    match shape {
        Roof::Skillion => {
            let k = h / (s_max - s_min).max(0.1);
            plan.plane(-k * d[0], -k * d[1], d[0] * s_max, d[1] * s_max, 0.0);
        }
        Roof::Gabled => plan.gable(h, b, c, v),
        Roof::Saltbox => {
            // ridge moved: one short steep slope, one long slope
            let rr = [c[0] + v[0] * 0.35 * b, c[1] + v[1] * 0.35 * b];
            let (k1, k2) = (h / (0.65 * b), h / (1.35 * b));
            plan.plane(-k1 * v[0], -k1 * v[1], rr[0], rr[1], h);
            plan.plane(k2 * v[0], k2 * v[1], rr[0], rr[1], h);
        }
        Roof::HalfHipped => {
            plan.gable(h, b, c, v);
            let k = h / b;
            plan.plane(-k * u[0], -k * u[1], c[0] + u[0] * a, c[1] + u[1] * a, 0.5 * h);
            plan.plane(k * u[0], k * u[1], c[0] - u[0] * a, c[1] - u[1] * a, 0.5 * h);
        }
        Roof::SideHipped => {
            plan.gable(h, b, c, v);
            let k = h / b;
            plan.plane(-k * u[0], -k * u[1], c[0] + u[0] * (a - b), c[1] + u[1] * (a - b), h);
        }
        Roof::Hipped if convex => plan.edges(outer, |_| h / m, 0.0, 0.0),
        Roof::Hipped => {
            // quasi-rectangular hip (OSM2World does the same)
            plan.gable(h, b, c, v);
            let k = h / b;
            plan.plane(-k * u[0], -k * u[1], c[0] + u[0] * (a - b), c[1] + u[1] * (a - b), h);
            plan.plane(k * u[0], k * u[1], c[0] - u[0] * (a - b), c[1] - u[1] * (a - b), h);
        }
        Roof::Pyramidal if convex => {
            let o = outer.to_vec();
            // apex over the centroid
            plan.edges(
                outer,
                |i| {
                    let (p, q) = (o[i], o[(i + 1) % o.len()]);
                    let len = (q[0] - p[0]).hypot(q[1] - p[1]);
                    let (ex, ey) = ((q[0] - p[0]) / len, (q[1] - p[1]) / len);
                    h / (ex * (ctr[1] - p[1]) - ey * (ctr[0] - p[0])).max(0.5)
                },
                0.0,
                0.0,
            );
        }
        Roof::Pyramidal => {
            let (ku, kv) = (h / a, h / b);
            plan.plane(-ku * u[0], -ku * u[1], c[0], c[1], h);
            plan.plane(ku * u[0], ku * u[1], c[0], c[1], h);
            plan.plane(-kv * v[0], -kv * v[1], c[0], c[1], h);
            plan.plane(kv * v[0], kv * v[1], c[0], c[1], h);
        }
        Roof::Gambrel => {
            // steep lower slope over 45 % of the half width, then a gentle upper slope
            let (hb, low) = (0.62 * h, 0.45 * b);
            let (k1, k2) = (hb / low, (h - hb) / (b - low));
            plan.plane(-k1 * v[0], -k1 * v[1], c[0] + v[0] * b, c[1] + v[1] * b, 0.0);
            plan.plane(k1 * v[0], k1 * v[1], c[0] - v[0] * b, c[1] - v[1] * b, 0.0);
            plan.plane(-k2 * v[0], -k2 * v[1], c[0], c[1], h);
            plan.plane(k2 * v[0], k2 * v[1], c[0], c[1], h);
        }
        Roof::Mansard if convex => {
            let (hb, low) = (0.7 * h, 0.3 * m);
            plan.edges(outer, |_| hb / low, 0.0, 0.0);
            plan.edges(outer, |_| (h - hb) / (m - low), hb, low);
        }
        Roof::Mansard => {
            let (hb, low) = (0.7 * h, 0.3 * b);
            let (k1, k2) = (hb / low, (h - hb) / (b - low));
            plan.plane(-k1 * v[0], -k1 * v[1], c[0] + v[0] * b, c[1] + v[1] * b, 0.0);
            plan.plane(k1 * v[0], k1 * v[1], c[0] - v[0] * b, c[1] - v[1] * b, 0.0);
            plan.plane(-k1 * u[0], -k1 * u[1], c[0] + u[0] * a, c[1] + u[1] * a, 0.0);
            plan.plane(k1 * u[0], k1 * u[1], c[0] - u[0] * a, c[1] - u[1] * a, 0.0);
            plan.plane(-k2 * v[0], -k2 * v[1], c[0] + v[0] * (b - low), c[1] + v[1] * (b - low), hb);
            plan.plane(k2 * v[0], k2 * v[1], c[0] - v[0] * (b - low), c[1] - v[1] * (b - low), hb);
            plan.plane(-k2 * u[0], -k2 * u[1], c[0] + u[0] * (a - low), c[1] + u[1] * (a - low), hb);
            plan.plane(k2 * u[0], k2 * u[1], c[0] - u[0] * (a - low), c[1] - u[1] * (a - low), hb);
        }
        Roof::Round => {
            // barrel vault: planes tangent to a half ellipse across
            for k in 0..12 {
                let t = std::f64::consts::PI * (k as f64 + 0.5) / 12.0;
                let (cs, sn) = (t.cos(), t.sin());
                let s = h * cs / (b * sn);
                plan.plane(-s * v[0], -s * v[1], c[0] + v[0] * b * cs, c[1] + v[1] * b * cs, h * sn);
            }
        }
        Roof::Dome => {
            // faceted dome: rings of tangent planes
            for e in [8.0f64, 22.0, 36.0, 50.0, 64.0, 78.0] {
                let t = e.to_radians();
                let (cs, sn) = (t.cos(), t.sin());
                for mm in 0..24 {
                    let shift = if (e as i32 / 14) % 2 == 1 { std::f64::consts::PI / 24.0 } else { 0.0 };
                    let an = mm as f64 * std::f64::consts::PI / 12.0 + shift;
                    let (ax, ay) = (an.cos(), an.sin());
                    let s = h * cs / (r * sn);
                    plan.plane(-s * ax, -s * ay, ctr[0] + ax * r * cs, ctr[1] + ay * r * cs, h * sn);
                }
            }
            plan.plane(0.0, 0.0, ctr[0], ctr[1], h);
        }
        Roof::Cone => {
            for mm in 0..32 {
                let an = mm as f64 * std::f64::consts::PI / 16.0;
                let s = h / r;
                plan.plane(-s * an.cos(), -s * an.sin(), ctr[0], ctr[1], h);
            }
        }
        // the onion is drawn by its own profile: the walls see a flat roof
        Roof::Onion | Roof::Flat => plan.planes.push([0.0, 0.0, 0.0]),
    }
    plan
}

/// Roof height: roof:height, else roof:angle over the run, else roof:levels × 3 m, else the shape's default.
pub fn height(t: &RoofTags, run: f64, fallback: f64, max: f64) -> f64 {
    let h = if !t.height.is_nan() {
        t.height
    } else if !t.angle.is_nan() && t.angle > 0.0 && t.angle < 89.0 {
        t.angle.to_radians().tan() * run
    } else if !t.levels.is_nan() && t.levels > 0.0 {
        t.levels * LEVEL
    } else {
        fallback
    };
    h.min(max.max(0.3)).max(0.3)
}

fn ellipse(x: f64, r: f64, h: f64) -> f64 {
    let k = (x / r).clamp(-0.98, 0.98);
    -h * k / (r * (1.0 - k * k).sqrt())
}

fn up(dx: f64, dy: f64, slope: f64) -> [f64; 3] {
    let (nx, ny) = (-slope * dx, -slope * dy);
    let l = (nx * nx + ny * ny + 1.0).sqrt();
    [nx / l, ny / l, 1.0 / l]
}

/// Roof frame: centre, ridge axis u, half length A and half width B: [cx, cy, ux, uy, A, B].
pub fn frame(outer: &[P], tags: &RoofTags, shape: Roof) -> [f64; 6] {
    let n = outer.len();
    let (mut ux, mut uy);
    if !tags.direction.is_nan() && shape != Roof::Skillion {
        // the ridge is perpendicular to the slope direction
        let (dx, dy) = (tags.direction.to_radians().sin(), tags.direction.to_radians().cos());
        (ux, uy) = (-dy, dx);
    } else {
        // ridge parallel to the longest side (wiki: roof:orientation=along by default)
        let mut best = (0, -1.0);
        for i in 0..n {
            let (a, b) = (outer[i], outer[(i + 1) % n]);
            let l = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
            if l > best.1 {
                best = (i, l);
            }
        }
        let (a, b) = (outer[best.0], outer[(best.0 + 1) % n]);
        let l = best.1.sqrt();
        (ux, uy) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
        if tags.across {
            (ux, uy) = (-uy, ux);
        }
    }
    let (vx, vy) = (-uy, ux);
    let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in outer {
        let (a, b) = (p[0] * ux + p[1] * uy, p[0] * vx + p[1] * vy);
        (u0, u1, v0, v1) = (u0.min(a), u1.max(a), v0.min(b), v1.max(b));
    }
    let (um, vm) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    [ux * um + vx * vm, uy * um + vy * vm, ux, uy, ((u1 - u0) / 2.0).max(0.5), ((v1 - v0) / 2.0).max(0.5)]
}

/// Roof faces over the footprint: (plane index, convex counter-clockwise polygon), welded so neighbours share vertices.
pub fn faces(plan: &Plan, rings: &[Vec<P>]) -> Vec<(usize, Vec<P>)> {
    let mut out = Vec::new();
    for piece in trapezoids(rings) {
        for (i, pi) in plan.planes.iter().enumerate() {
            let mut region = piece.clone();
            for (j, pj) in plan.planes.iter().enumerate() {
                if j == i || region.len() < 3 {
                    continue;
                }
                region = clip(&region, pi[0] - pj[0], pi[1] - pj[1], pi[2] - pj[2]);
            }
            if region.len() >= 3 && area(&region).abs() > 1e-6 {
                out.push((i, region));
            }
        }
    }
    weld(&mut out);
    out
}

/// Trapezoidal decomposition (even-odd, holes included): convex counter-clockwise pieces between consecutive
/// vertex x coordinates. No triangulator needed, concave footprints and courtyards come out right.
pub fn trapezoids(rings: &[Vec<P>]) -> Vec<Vec<P>> {
    let mut edges: Vec<[f64; 4]> = Vec::new();
    let mut xs: Vec<f64> = Vec::new();
    for r in rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            xs.push(a[0]);
            if (a[0] - b[0]).abs() > 1e-9 {
                edges.push([a[0], a[1], b[0], b[1]]);
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    let mut out = Vec::new();
    for k in 0..xs.len().saturating_sub(1) {
        let (x0, x1) = (xs[k], xs[k + 1]);
        if x1 - x0 < 1e-7 {
            continue;
        }
        let xm = (x0 + x1) / 2.0;
        let mut cross: Vec<[f64; 3]> = edges
            .iter()
            .filter(|e| e[0].min(e[2]) <= xm && e[0].max(e[2]) >= xm)
            .map(|e| {
                let s = (e[3] - e[1]) / (e[2] - e[0]);
                [e[1] + (x0 - e[0]) * s, e[1] + (x1 - e[0]) * s, e[1] + (xm - e[0]) * s]
            })
            .collect();
        cross.sort_by(|p, q| p[2].total_cmp(&q[2]));
        for pair in cross.chunks_exact(2) {
            let (lo, hi) = (pair[0], pair[1]);
            let mut poly: Vec<P> = Vec::with_capacity(4);
            for p in [[x0, lo[0]], [x1, lo[1]], [x1, hi[1]], [x0, hi[0]]] {
                if poly.last().is_none_or(|l| dist2(*l, p) > 1e-12) {
                    poly.push(p);
                }
            }
            if poly.len() >= 3 && dist2(poly[0], *poly.last().unwrap()) < 1e-12 {
                poly.pop();
            }
            if poly.len() >= 3 {
                out.push(poly);
            }
        }
    }
    out
}

/// Keeps the part of the polygon where w·p + k <= 0 (Sutherland-Hodgman).
pub fn clip(poly: &[P], wx: f64, wy: f64, k: f64) -> Vec<P> {
    let mut res = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fa, fb) = (wx * a[0] + wy * a[1] + k, wx * b[0] + wy * b[1] + k);
        if fa <= 0.0 {
            res.push(a);
        }
        if (fa < 0.0 && fb > 0.0) || (fa > 0.0 && fb < 0.0) {
            let t = fa / (fa - fb);
            res.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    res
}

/// Welding: neighbouring faces must share their vertices exactly, otherwise the rasteriser leaves one-pixel cracks.
/// Nearly equal vertices become one, then a vertex lying on another face's edge (T-junction) is inserted there.
fn weld(faces: &mut [(usize, Vec<P>)]) {
    const TOL: f64 = 5e-3;
    let mut pts: Vec<P> = Vec::new();
    let mut grid: ahash::AHashMap<(i64, i64), Vec<usize>> = ahash::AHashMap::new();
    let mut snap = |p: P, pts: &mut Vec<P>| -> usize {
        let (gx, gy) = ((p[0] / TOL).floor() as i64, (p[1] / TOL).floor() as i64);
        for ix in gx - 1..=gx + 1 {
            for iy in gy - 1..=gy + 1 {
                if let Some(l) = grid.get(&(ix, iy)) {
                    if let Some(&j) = l.iter().find(|&&j| dist2(pts[j], p) < TOL * TOL) {
                        return j;
                    }
                }
            }
        }
        grid.entry((gx, gy)).or_default().push(pts.len());
        pts.push(p);
        pts.len() - 1
    };
    // faces as indices into pts
    let mut idx: Vec<Vec<usize>> = faces
        .iter()
        .map(|f| {
            let mut v: Vec<usize> = f.1.iter().map(|&p| snap(p, &mut pts)).collect();
            v.dedup();
            while v.len() > 1 && v.first() == v.last() {
                v.pop();
            }
            v
        })
        .collect();
    for (f, ids) in faces.iter_mut().zip(idx.iter_mut()) {
        let mut res: Vec<usize> = Vec::with_capacity(ids.len() + 4);
        for k in 0..ids.len() {
            let (ia, ib) = (ids[k], ids[(k + 1) % ids.len()]);
            let (a, b) = (pts[ia], pts[ib]);
            res.push(ia);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            if l2 < 1e-8 {
                continue;
            }
            let (x0, x1, y0, y1) = (a[0].min(b[0]) - TOL, a[0].max(b[0]) + TOL, a[1].min(b[1]) - TOL, a[1].max(b[1]) + TOL);
            let mut on: Vec<(f64, usize)> = Vec::new();
            for (j, p) in pts.iter().enumerate() {
                if j == ia || j == ib || p[0] < x0 || p[0] > x1 || p[1] < y0 || p[1] > y1 {
                    continue;
                }
                let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2;
                if t <= 0.0 || t >= 1.0 {
                    continue;
                }
                let (ex, ey) = (a[0] + dx * t - p[0], a[1] + dy * t - p[1]);
                if ex * ex + ey * ey <= TOL * TOL {
                    on.push((t, j));
                }
            }
            on.sort_by(|u, w| u.0.total_cmp(&w.0));
            res.extend(on.iter().map(|o| o.1));
        }
        f.1 = res.into_iter().map(|i| pts[i]).collect();
    }
}

pub fn dist2(a: P, b: P) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

pub fn area(r: &[P]) -> f64 {
    let mut s = 0.0;
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}

/// Area centroid (vertex mean for degenerate rings).
pub fn centroid(r: &[P]) -> P {
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..r.len() {
        let (p, q) = (r[i], r[(i + 1) % r.len()]);
        let c = p[0] * q[1] - q[0] * p[1];
        a += c;
        x += (p[0] + q[0]) * c;
        y += (p[1] + q[1]) * c;
    }
    if a.abs() < 1e-9 {
        let n = r.len() as f64;
        return [r.iter().map(|p| p[0]).sum::<f64>() / n, r.iter().map(|p| p[1]).sum::<f64>() / n];
    }
    [x / (3.0 * a), y / (3.0 * a)]
}

/// Convex (small flats tolerated); the ring is counter-clockwise.
pub fn convex(r: &[P]) -> bool {
    let n = r.len();
    (0..n).all(|i| {
        let (a, b, c) = (r[i], r[(i + 1) % n], r[(i + 2) % n]);
        let (e1x, e1y, e2x, e2y) = (b[0] - a[0], b[1] - a[1], c[0] - b[0], c[1] - b[1]);
        e1x * e2y - e1y * e2x >= -0.02 * e1x.hypot(e1y) * e2x.hypot(e2y)
    })
}

/// Distance from the deepest point of a convex footprint to its nearest wall (top of a hip).
pub fn deepest(r: &[P]) -> f64 {
    let (mut mnx, mut mny, mut mxx, mut mxy) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in r {
        (mnx, mny, mxx, mxy) = (mnx.min(p[0]), mny.min(p[1]), mxx.max(p[0]), mxy.max(p[1]));
    }
    let mut best: f64 = 0.5;
    for ix in 1..16 {
        for iy in 1..16 {
            let (px, py) = (mnx + (mxx - mnx) * ix as f64 / 16.0, mny + (mxy - mny) * iy as f64 / 16.0);
            let mut m = f64::MAX;
            for i in 0..r.len() {
                let (a, b) = (r[i], r[(i + 1) % r.len()]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let len = dx.hypot(dy);
                if len < 0.05 {
                    continue;
                }
                m = m.min((dx * (py - a[1]) - dy * (px - a[0])) / len);
            }
            best = best.max(m);
        }
    }
    best
}

/// Even-odd containment over all rings.
pub fn contains(rings: &[Vec<P>], p: P) -> bool {
    let mut c = false;
    for r in rings {
        let n = r.len();
        for i in 0..n {
            let (a, b) = (r[i], r[(i + n - 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                c = !c;
            }
        }
    }
    c
}

/// Onion profile: radius scale and height fraction from the base to the tip.
pub const ONION: [[f64; 2]; 13] = [
    [1.00, 0.00], [1.10, 0.06], [1.17, 0.14], [1.19, 0.23], [1.15, 0.33], [1.04, 0.43],
    [0.86, 0.53], [0.64, 0.63], [0.43, 0.72], [0.26, 0.81], [0.13, 0.89], [0.05, 0.95], [0.00, 1.00],
];

pub fn ccw(mut r: Vec<P>) -> Vec<P> {
    if area(&r) < 0.0 {
        r.reverse();
    }
    r
}
