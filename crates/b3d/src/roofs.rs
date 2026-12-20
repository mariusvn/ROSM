//! Roof and wall geometry (port of josm-3d-buildings Roofs, itself from the World Capital generator).
//!
//! A roof is the minimum of planes z = gx·x + gy·y + c above the top of the walls: two planes give a ridge,
//! four a hip, tangent planes a vault or a faceted dome. Each roof face is the part of the footprint where its
//! plane is the lowest; walls follow the roof line, so gables close the roof by themselves.
//! Frame: u along the ridge (longest side, unless roof:orientation=across or roof:direction), v across.

use crate::s3db::{LEVEL, Roof};

pub type Point2 = [f64; 2];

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
/// c: centre, r: radius, h: height, v: unit vector across the vault, b: half width of the vault.
#[derive(Clone, Copy, Debug)]
pub enum Smooth {
    Dome { c: Point2, r: f64, h: f64 },
    Round { c: Point2, v: Point2, b: f64, h: f64 },
    Cone { c: Point2, r: f64, h: f64 },
}

impl Smooth {
    pub fn normal(&self, x: f64, y: f64) -> [f64; 3] {
        match *self {
            Smooth::Dome { c, r, h } => {
                let (dx, dy) = (x - c[0], y - c[1]);
                let distance = dx.hypot(dy);
                if distance < 1e-3 { [0.0, 0.0, 1.0] } else { up(dx / distance, dy / distance, ellipse_slope(distance, r, h)) }
            }
            Smooth::Round { c, v, b, h } => up(v[0], v[1], ellipse_slope((x - c[0]) * v[0] + (y - c[1]) * v[1], b, h)),
            Smooth::Cone { c, r, h } => {
                let (dx, dy) = (x - c[0], y - c[1]);
                let distance = dx.hypot(dy);
                if distance < 1e-3 { [0.0, 0.0, 1.0] } else { up(dx / distance, dy / distance, -h / r) }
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
        self.planes.iter().map(|plane| plane[0] * x + plane[1] * y + plane[2]).fold(f64::MAX, f64::min)
    }

    pub fn lowest(&self, x: f64, y: f64) -> usize {
        let (mut lowest_index, mut lowest_z) = (0, f64::MAX);
        for (index, plane) in self.planes.iter().enumerate() {
            let z = plane[0] * x + plane[1] * y + plane[2];
            if z < lowest_z {
                (lowest_index, lowest_z) = (index, z);
            }
        }
        lowest_index
    }

    /// Plane of gradient (gx, gy) with height `height` at (x, y).
    fn plane(&mut self, gx: f64, gy: f64, x: f64, y: f64, height: f64) {
        self.planes.push([gx, gy, height - gx * x - gy * y]);
    }

    /// Two planes meeting at a ridge of height `height` through `centre`, falling along ±`across` over `half_width`.
    fn gable(&mut self, height: f64, half_width: f64, centre: Point2, across: Point2) {
        let slope = height / half_width;
        self.plane(-slope * across[0], -slope * across[1], centre[0], centre[1], height);
        self.plane(slope * across[0], slope * across[1], centre[0], centre[1], height);
    }

    /// One plane per wall of a convex footprint, rising inwards with slope `slope_of(wall index)`, from height
    /// `lift`, `shift` metres inside.
    fn wall_planes(&mut self, outer: &[Point2], slope_of: impl Fn(usize) -> f64, lift: f64, shift: f64) {
        for i in 0..outer.len() {
            let (start, end) = (outer[i], outer[(i + 1) % outer.len()]);
            let (ex, ey) = (end[0] - start[0], end[1] - start[1]);
            let length = ex.hypot(ey);
            if length < 0.05 {
                continue;
            }
            let (inward_x, inward_y, slope) = (-ey / length, ex / length, slope_of(i));
            self.plane(slope * inward_x, slope * inward_y, start[0] + inward_x * shift, start[1] + inward_y * shift, lift);
        }
    }
}

/// Roof plan over a counter-clockwise outer ring; `max_height` is the room between min_height and height.
pub fn make(shape: Roof, tags: &RoofTags, outer: &[Point2], has_holes: bool, max_height: f64) -> Plan {
    let mut plan = Plan { shape, height: 0.0, planes: Vec::new(), smooth: None, cx: 0.0, cy: 0.0, radius: 0.0, run: 0.0 };
    if shape == Roof::Flat {
        plan.planes.push([0.0, 0.0, 0.0]);
        return plan;
    }
    let is_convex = !has_holes && convex(outer);
    let roof_frame = frame(outer, tags, shape);
    // c: ridge centre, u: along the ridge, v: across it, a: half length, b: half width
    let (c, u, a, b) = ([roof_frame[0], roof_frame[1]], [roof_frame[2], roof_frame[3]], roof_frame[4], roof_frame[5]);
    let v = [-u[1], u[0]];
    let centre = centroid(outer);
    let radius = outer.iter().map(|point| (point[0] - centre[0]).hypot(point[1] - centre[1])).fold(0.0, f64::max);
    (plan.cx, plan.cy, plan.radius) = (centre[0], centre[1], radius);
    let one_plane_per_wall = matches!(shape, Roof::Hipped | Roof::Pyramidal | Roof::Mansard);
    let slope_direction = if tags.direction.is_nan() { v } else { [tags.direction.to_radians().sin(), tags.direction.to_radians().cos()] };
    let (mut lowest_projection, mut highest_projection) = (f64::MAX, f64::MIN);
    for point in outer {
        let projection = point[0] * slope_direction[0] + point[1] * slope_direction[1];
        lowest_projection = lowest_projection.min(projection);
        highest_projection = highest_projection.max(projection);
    }
    let hip_run = if is_convex && one_plane_per_wall { deepest(outer) } else { b };
    let run = match shape {
        Roof::Skillion => highest_projection - lowest_projection,
        Roof::Dome | Roof::Onion | Roof::Cone => radius,
        _ if one_plane_per_wall && is_convex => hip_run,
        _ => b,
    };
    let tan = |degrees: f64| degrees.to_radians().tan();
    let default_height = match shape {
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
    let h = height(tags, run, default_height, max_height);
    plan.height = h;
    plan.run = run;
    plan.smooth = match shape {
        Roof::Dome => Some(Smooth::Dome { c: centre, r: radius, h }),
        Roof::Round => Some(Smooth::Round { c, v, b, h }),
        Roof::Cone => Some(Smooth::Cone { c: centre, r: radius, h }),
        _ => None,
    };
    match shape {
        Roof::Skillion => {
            let slope = h / (highest_projection - lowest_projection).max(0.1);
            plan.plane(-slope * slope_direction[0], -slope * slope_direction[1], slope_direction[0] * highest_projection, slope_direction[1] * highest_projection, 0.0);
        }
        Roof::Gabled => plan.gable(h, b, c, v),
        Roof::Saltbox => {
            // ridge moved: one short steep slope, one long slope
            let ridge_point = [c[0] + v[0] * 0.35 * b, c[1] + v[1] * 0.35 * b];
            let (steep_slope, gentle_slope) = (h / (0.65 * b), h / (1.35 * b));
            plan.plane(-steep_slope * v[0], -steep_slope * v[1], ridge_point[0], ridge_point[1], h);
            plan.plane(gentle_slope * v[0], gentle_slope * v[1], ridge_point[0], ridge_point[1], h);
        }
        Roof::HalfHipped => {
            plan.gable(h, b, c, v);
            let slope = h / b;
            plan.plane(-slope * u[0], -slope * u[1], c[0] + u[0] * a, c[1] + u[1] * a, 0.5 * h);
            plan.plane(slope * u[0], slope * u[1], c[0] - u[0] * a, c[1] - u[1] * a, 0.5 * h);
        }
        Roof::SideHipped => {
            plan.gable(h, b, c, v);
            let slope = h / b;
            plan.plane(-slope * u[0], -slope * u[1], c[0] + u[0] * (a - b), c[1] + u[1] * (a - b), h);
        }
        Roof::Hipped if is_convex => plan.wall_planes(outer, |_| h / hip_run, 0.0, 0.0),
        Roof::Hipped => {
            // quasi-rectangular hip (OSM2World does the same)
            plan.gable(h, b, c, v);
            let slope = h / b;
            plan.plane(-slope * u[0], -slope * u[1], c[0] + u[0] * (a - b), c[1] + u[1] * (a - b), h);
            plan.plane(slope * u[0], slope * u[1], c[0] - u[0] * (a - b), c[1] - u[1] * (a - b), h);
        }
        Roof::Pyramidal if is_convex => {
            let outer_ring = outer.to_vec();
            // apex over the centroid
            plan.wall_planes(
                outer,
                |i| {
                    let (start, end) = (outer_ring[i], outer_ring[(i + 1) % outer_ring.len()]);
                    let length = (end[0] - start[0]).hypot(end[1] - start[1]);
                    let (ex, ey) = ((end[0] - start[0]) / length, (end[1] - start[1]) / length);
                    h / (ex * (centre[1] - start[1]) - ey * (centre[0] - start[0])).max(0.5)
                },
                0.0,
                0.0,
            );
        }
        Roof::Pyramidal => {
            let (slope_along, slope_across) = (h / a, h / b);
            plan.plane(-slope_along * u[0], -slope_along * u[1], c[0], c[1], h);
            plan.plane(slope_along * u[0], slope_along * u[1], c[0], c[1], h);
            plan.plane(-slope_across * v[0], -slope_across * v[1], c[0], c[1], h);
            plan.plane(slope_across * v[0], slope_across * v[1], c[0], c[1], h);
        }
        Roof::Gambrel => {
            // steep lower slope over 45 % of the half width, then a gentle upper slope
            let (break_height, lower_run) = (0.62 * h, 0.45 * b);
            let (steep_slope, gentle_slope) = (break_height / lower_run, (h - break_height) / (b - lower_run));
            plan.plane(-steep_slope * v[0], -steep_slope * v[1], c[0] + v[0] * b, c[1] + v[1] * b, 0.0);
            plan.plane(steep_slope * v[0], steep_slope * v[1], c[0] - v[0] * b, c[1] - v[1] * b, 0.0);
            plan.plane(-gentle_slope * v[0], -gentle_slope * v[1], c[0], c[1], h);
            plan.plane(gentle_slope * v[0], gentle_slope * v[1], c[0], c[1], h);
        }
        Roof::Mansard if is_convex => {
            let (break_height, lower_run) = (0.7 * h, 0.3 * hip_run);
            plan.wall_planes(outer, |_| break_height / lower_run, 0.0, 0.0);
            plan.wall_planes(outer, |_| (h - break_height) / (hip_run - lower_run), break_height, lower_run);
        }
        Roof::Mansard => {
            let (break_height, lower_run) = (0.7 * h, 0.3 * b);
            let (steep_slope, gentle_slope) = (break_height / lower_run, (h - break_height) / (b - lower_run));
            plan.plane(-steep_slope * v[0], -steep_slope * v[1], c[0] + v[0] * b, c[1] + v[1] * b, 0.0);
            plan.plane(steep_slope * v[0], steep_slope * v[1], c[0] - v[0] * b, c[1] - v[1] * b, 0.0);
            plan.plane(-steep_slope * u[0], -steep_slope * u[1], c[0] + u[0] * a, c[1] + u[1] * a, 0.0);
            plan.plane(steep_slope * u[0], steep_slope * u[1], c[0] - u[0] * a, c[1] - u[1] * a, 0.0);
            plan.plane(-gentle_slope * v[0], -gentle_slope * v[1], c[0] + v[0] * (b - lower_run), c[1] + v[1] * (b - lower_run), break_height);
            plan.plane(gentle_slope * v[0], gentle_slope * v[1], c[0] - v[0] * (b - lower_run), c[1] - v[1] * (b - lower_run), break_height);
            plan.plane(-gentle_slope * u[0], -gentle_slope * u[1], c[0] + u[0] * (a - lower_run), c[1] + u[1] * (a - lower_run), break_height);
            plan.plane(gentle_slope * u[0], gentle_slope * u[1], c[0] - u[0] * (a - lower_run), c[1] - u[1] * (a - lower_run), break_height);
        }
        Roof::Round => {
            // barrel vault: planes tangent to a half ellipse across
            for facet in 0..12 {
                let angle = std::f64::consts::PI * (facet as f64 + 0.5) / 12.0;
                let (cos_angle, sin_angle) = (angle.cos(), angle.sin());
                let slope = h * cos_angle / (b * sin_angle);
                plan.plane(-slope * v[0], -slope * v[1], c[0] + v[0] * b * cos_angle, c[1] + v[1] * b * cos_angle, h * sin_angle);
            }
        }
        Roof::Dome => {
            // faceted dome: rings of tangent planes
            for elevation_degrees in [8.0f64, 22.0, 36.0, 50.0, 64.0, 78.0] {
                let elevation = elevation_degrees.to_radians();
                let (cos_elevation, sin_elevation) = (elevation.cos(), elevation.sin());
                for facet in 0..24 {
                    // every other ring is turned half a facet
                    let shift = if (elevation_degrees as i32 / 14) % 2 == 1 { std::f64::consts::PI / 24.0 } else { 0.0 };
                    let azimuth = facet as f64 * std::f64::consts::PI / 12.0 + shift;
                    let (ax, ay) = (azimuth.cos(), azimuth.sin());
                    let slope = h * cos_elevation / (radius * sin_elevation);
                    plan.plane(-slope * ax, -slope * ay, centre[0] + ax * radius * cos_elevation, centre[1] + ay * radius * cos_elevation, h * sin_elevation);
                }
            }
            plan.plane(0.0, 0.0, centre[0], centre[1], h);
        }
        Roof::Cone => {
            for facet in 0..32 {
                let azimuth = facet as f64 * std::f64::consts::PI / 16.0;
                let slope = h / radius;
                plan.plane(-slope * azimuth.cos(), -slope * azimuth.sin(), centre[0], centre[1], h);
            }
        }
        // the onion is drawn by its own profile: the walls see a flat roof
        Roof::Onion | Roof::Flat => plan.planes.push([0.0, 0.0, 0.0]),
    }
    plan
}

/// Roof height: roof:height, else roof:angle over the run, else roof:levels × 3 m, else the shape's default.
pub fn height(tags: &RoofTags, run: f64, fallback: f64, max: f64) -> f64 {
    let height = if !tags.height.is_nan() {
        tags.height
    } else if !tags.angle.is_nan() && tags.angle > 0.0 && tags.angle < 89.0 {
        tags.angle.to_radians().tan() * run
    } else if !tags.levels.is_nan() && tags.levels > 0.0 {
        tags.levels * LEVEL
    } else {
        fallback
    };
    height.min(max.max(0.3)).max(0.3)
}

/// Slope dz/dx of the half ellipse of half width `half_width` and height `height` at `x` from its centre.
fn ellipse_slope(x: f64, half_width: f64, height: f64) -> f64 {
    let ratio = (x / half_width).clamp(-0.98, 0.98);
    -height * ratio / (half_width * (1.0 - ratio * ratio).sqrt())
}

/// Unit normal of a surface sloping by `slope` along the horizontal unit direction (dx, dy).
fn up(dx: f64, dy: f64, slope: f64) -> [f64; 3] {
    let (nx, ny) = (-slope * dx, -slope * dy);
    let length = (nx * nx + ny * ny + 1.0).sqrt();
    [nx / length, ny / length, 1.0 / length]
}

/// Roof frame: centre, ridge axis u, half length A and half width B: [cx, cy, ux, uy, A, B].
pub fn frame(outer: &[Point2], tags: &RoofTags, shape: Roof) -> [f64; 6] {
    let point_count = outer.len();
    let (mut ux, mut uy);
    if !tags.direction.is_nan() && shape != Roof::Skillion {
        // the ridge is perpendicular to the slope direction
        let (dx, dy) = (tags.direction.to_radians().sin(), tags.direction.to_radians().cos());
        (ux, uy) = (-dy, dx);
    } else {
        // ridge parallel to the longest side (wiki: roof:orientation=along by default)
        let (mut longest_index, mut longest_squared) = (0, -1.0);
        for i in 0..point_count {
            let (start, end) = (outer[i], outer[(i + 1) % point_count]);
            let length_squared = (end[0] - start[0]).powi(2) + (end[1] - start[1]).powi(2);
            if length_squared > longest_squared {
                (longest_index, longest_squared) = (i, length_squared);
            }
        }
        let (start, end) = (outer[longest_index], outer[(longest_index + 1) % point_count]);
        let length = longest_squared.sqrt();
        (ux, uy) = ((end[0] - start[0]) / length, (end[1] - start[1]) / length);
        if tags.across {
            (ux, uy) = (-uy, ux);
        }
    }
    let (vx, vy) = (-uy, ux);
    let (mut u_min, mut u_max, mut v_min, mut v_max) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for point in outer {
        let (along, across) = (point[0] * ux + point[1] * uy, point[0] * vx + point[1] * vy);
        (u_min, u_max, v_min, v_max) = (u_min.min(along), u_max.max(along), v_min.min(across), v_max.max(across));
    }
    let (u_mid, v_mid) = ((u_min + u_max) / 2.0, (v_min + v_max) / 2.0);
    [ux * u_mid + vx * v_mid, uy * u_mid + vy * v_mid, ux, uy, ((u_max - u_min) / 2.0).max(0.5), ((v_max - v_min) / 2.0).max(0.5)]
}

/// Roof faces over the footprint: (plane index, convex counter-clockwise polygon), welded so neighbours share vertices.
pub fn faces(plan: &Plan, rings: &[Vec<Point2>]) -> Vec<(usize, Vec<Point2>)> {
    let mut faces = Vec::new();
    for piece in trapezoids(rings) {
        for (i, plane_i) in plan.planes.iter().enumerate() {
            let mut region = piece.clone();
            for (j, plane_j) in plan.planes.iter().enumerate() {
                if j == i || region.len() < 3 {
                    continue;
                }
                region = clip(&region, plane_i[0] - plane_j[0], plane_i[1] - plane_j[1], plane_i[2] - plane_j[2]);
            }
            if region.len() >= 3 && area(&region).abs() > 1e-6 {
                faces.push((i, region));
            }
        }
    }
    weld(&mut faces);
    faces
}

/// Trapezoidal decomposition (even-odd, holes included): convex counter-clockwise pieces between consecutive
/// vertex x coordinates. No triangulator needed, concave footprints and courtyards come out right.
pub fn trapezoids(rings: &[Vec<Point2>]) -> Vec<Vec<Point2>> {
    // [x0, y0, x1, y1] of the non-vertical edges
    let mut edges: Vec<[f64; 4]> = Vec::new();
    let mut vertex_xs: Vec<f64> = Vec::new();
    for ring in rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            vertex_xs.push(a[0]);
            if (a[0] - b[0]).abs() > 1e-9 {
                edges.push([a[0], a[1], b[0], b[1]]);
            }
        }
    }
    vertex_xs.sort_by(f64::total_cmp);
    let mut pieces = Vec::new();
    for k in 0..vertex_xs.len().saturating_sub(1) {
        let (x0, x1) = (vertex_xs[k], vertex_xs[k + 1]);
        if x1 - x0 < 1e-7 {
            continue;
        }
        let x_mid = (x0 + x1) / 2.0;
        // y of each crossing edge at x0, x1 and x_mid
        let mut crossings: Vec<[f64; 3]> = edges
            .iter()
            .filter(|edge| edge[0].min(edge[2]) <= x_mid && edge[0].max(edge[2]) >= x_mid)
            .map(|edge| {
                let slope = (edge[3] - edge[1]) / (edge[2] - edge[0]);
                [edge[1] + (x0 - edge[0]) * slope, edge[1] + (x1 - edge[0]) * slope, edge[1] + (x_mid - edge[0]) * slope]
            })
            .collect();
        crossings.sort_by(|a, b| a[2].total_cmp(&b[2]));
        for pair in crossings.chunks_exact(2) {
            let (below, above) = (pair[0], pair[1]);
            let mut polygon: Vec<Point2> = Vec::with_capacity(4);
            for corner in [[x0, below[0]], [x1, below[1]], [x1, above[1]], [x0, above[0]]] {
                if polygon.last().is_none_or(|last| dist2(*last, corner) > 1e-12) {
                    polygon.push(corner);
                }
            }
            if polygon.len() >= 3 && dist2(polygon[0], *polygon.last().unwrap()) < 1e-12 {
                polygon.pop();
            }
            if polygon.len() >= 3 {
                pieces.push(polygon);
            }
        }
    }
    pieces
}

/// Keeps the part of the polygon where w·p + k <= 0 (Sutherland-Hodgman).
pub fn clip(polygon: &[Point2], wx: f64, wy: f64, k: f64) -> Vec<Point2> {
    let mut clipped = Vec::with_capacity(polygon.len() + 2);
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        let (side_a, side_b) = (wx * a[0] + wy * a[1] + k, wx * b[0] + wy * b[1] + k);
        if side_a <= 0.0 {
            clipped.push(a);
        }
        if (side_a < 0.0 && side_b > 0.0) || (side_a > 0.0 && side_b < 0.0) {
            let t = side_a / (side_a - side_b);
            clipped.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    clipped
}

/// Welding: neighbouring faces must share their vertices exactly, otherwise the rasteriser leaves one-pixel cracks.
/// Nearly equal vertices become one, then a vertex lying on another face's edge (T-junction) is inserted there.
fn weld(faces: &mut [(usize, Vec<Point2>)]) {
    const TOLERANCE: f64 = 5e-3;
    let mut vertices: Vec<Point2> = Vec::new();
    let mut grid: ahash::AHashMap<(i64, i64), Vec<usize>> = ahash::AHashMap::new();
    let mut snap = |point: Point2, vertices: &mut Vec<Point2>| -> usize {
        let (cell_x, cell_y) = ((point[0] / TOLERANCE).floor() as i64, (point[1] / TOLERANCE).floor() as i64);
        for ix in cell_x - 1..=cell_x + 1 {
            for iy in cell_y - 1..=cell_y + 1 {
                if let Some(cell) = grid.get(&(ix, iy)) {
                    if let Some(&existing) = cell.iter().find(|&&index| dist2(vertices[index], point) < TOLERANCE * TOLERANCE) {
                        return existing;
                    }
                }
            }
        }
        grid.entry((cell_x, cell_y)).or_default().push(vertices.len());
        vertices.push(point);
        vertices.len() - 1
    };
    let mut face_indices: Vec<Vec<usize>> = faces
        .iter()
        .map(|(_, polygon)| {
            let mut indices: Vec<usize> = polygon.iter().map(|&point| snap(point, &mut vertices)).collect();
            indices.dedup();
            while indices.len() > 1 && indices.first() == indices.last() {
                indices.pop();
            }
            indices
        })
        .collect();
    for ((_, polygon), indices) in faces.iter_mut().zip(face_indices.iter_mut()) {
        let mut welded: Vec<usize> = Vec::with_capacity(indices.len() + 4);
        for k in 0..indices.len() {
            let (index_a, index_b) = (indices[k], indices[(k + 1) % indices.len()]);
            let (a, b) = (vertices[index_a], vertices[index_b]);
            welded.push(index_a);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length_squared = dx * dx + dy * dy;
            if length_squared < 1e-8 {
                continue;
            }
            let (x_min, x_max, y_min, y_max) = (a[0].min(b[0]) - TOLERANCE, a[0].max(b[0]) + TOLERANCE, a[1].min(b[1]) - TOLERANCE, a[1].max(b[1]) + TOLERANCE);
            // (position along a→b, vertex index) of the vertices lying on this edge
            let mut on_edge: Vec<(f64, usize)> = Vec::new();
            for (j, vertex) in vertices.iter().enumerate() {
                if j == index_a || j == index_b || vertex[0] < x_min || vertex[0] > x_max || vertex[1] < y_min || vertex[1] > y_max {
                    continue;
                }
                let t = ((vertex[0] - a[0]) * dx + (vertex[1] - a[1]) * dy) / length_squared;
                if t <= 0.0 || t >= 1.0 {
                    continue;
                }
                let (offset_x, offset_y) = (a[0] + dx * t - vertex[0], a[1] + dy * t - vertex[1]);
                if offset_x * offset_x + offset_y * offset_y <= TOLERANCE * TOLERANCE {
                    on_edge.push((t, j));
                }
            }
            on_edge.sort_by(|a, b| a.0.total_cmp(&b.0));
            welded.extend(on_edge.iter().map(|&(_, index)| index));
        }
        *polygon = welded.into_iter().map(|index| vertices[index]).collect();
    }
}

pub fn dist2(a: Point2, b: Point2) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// Signed area (positive for counter-clockwise rings).
pub fn area(ring: &[Point2]) -> f64 {
    let mut twice_area = 0.0;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        twice_area += a[0] * b[1] - b[0] * a[1];
    }
    twice_area / 2.0
}

/// Area centroid (vertex mean for degenerate rings).
pub fn centroid(ring: &[Point2]) -> Point2 {
    let (mut twice_area, mut x_sum, mut y_sum) = (0.0, 0.0, 0.0);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let cross = a[0] * b[1] - b[0] * a[1];
        twice_area += cross;
        x_sum += (a[0] + b[0]) * cross;
        y_sum += (a[1] + b[1]) * cross;
    }
    if twice_area.abs() < 1e-9 {
        let count = ring.len() as f64;
        return [ring.iter().map(|point| point[0]).sum::<f64>() / count, ring.iter().map(|point| point[1]).sum::<f64>() / count];
    }
    [x_sum / (3.0 * twice_area), y_sum / (3.0 * twice_area)]
}

/// Convex (small flats tolerated); the ring is counter-clockwise.
pub fn convex(ring: &[Point2]) -> bool {
    let count = ring.len();
    (0..count).all(|i| {
        let (a, b, c) = (ring[i], ring[(i + 1) % count], ring[(i + 2) % count]);
        let (e1x, e1y, e2x, e2y) = (b[0] - a[0], b[1] - a[1], c[0] - b[0], c[1] - b[1]);
        e1x * e2y - e1y * e2x >= -0.02 * e1x.hypot(e1y) * e2x.hypot(e2y)
    })
}

/// Distance from the deepest point of a convex footprint to its nearest wall (top of a hip).
pub fn deepest(ring: &[Point2]) -> f64 {
    let (mut x_min, mut y_min, mut x_max, mut y_max) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for point in ring {
        (x_min, y_min, x_max, y_max) = (x_min.min(point[0]), y_min.min(point[1]), x_max.max(point[0]), y_max.max(point[1]));
    }
    let mut deepest_distance: f64 = 0.5;
    for ix in 1..16 {
        for iy in 1..16 {
            let (px, py) = (x_min + (x_max - x_min) * ix as f64 / 16.0, y_min + (y_max - y_min) * iy as f64 / 16.0);
            let mut nearest_wall = f64::MAX;
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let length = dx.hypot(dy);
                if length < 0.05 {
                    continue;
                }
                nearest_wall = nearest_wall.min((dx * (py - a[1]) - dy * (px - a[0])) / length);
            }
            deepest_distance = deepest_distance.max(nearest_wall);
        }
    }
    deepest_distance
}

/// Even-odd containment over all rings.
pub fn contains(rings: &[Vec<Point2>], point: Point2) -> bool {
    let mut inside = false;
    for ring in rings {
        let count = ring.len();
        for i in 0..count {
            let (a, b) = (ring[i], ring[(i + count - 1) % count]);
            if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
        }
    }
    inside
}

/// Onion profile: radius scale and height fraction from the base to the tip.
pub const ONION: [[f64; 2]; 13] = [
    [1.00, 0.00], [1.10, 0.06], [1.17, 0.14], [1.19, 0.23], [1.15, 0.33], [1.04, 0.43],
    [0.86, 0.53], [0.64, 0.63], [0.43, 0.72], [0.26, 0.81], [0.13, 0.89], [0.05, 0.95], [0.00, 1.00],
];

/// The ring turned counter-clockwise.
pub fn ccw(mut ring: Vec<Point2>) -> Vec<Point2> {
    if area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}
