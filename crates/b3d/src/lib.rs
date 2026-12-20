//! 3D buildings (Simple 3D Buildings), ported from the josm-3d-buildings plugin: tag reading, roofs as the
//! minimum of planes, walls that follow the roof line, and a scene with a per-building cache so editing one
//! building re-meshes only that building.

pub mod mesher;
pub mod quick;
pub mod roofs;
pub mod s3db;

use ahash::{AHashMap, AHashSet};
use osm::{DataSet, Prim};
use std::hash::{Hash, Hasher};

/// Geometry in local metres (x east, y north, z up). Triangles: 9 floats per vertex (position, normal, rgb).
/// Lines: 6 floats per vertex (position, rgb). Colours are sRGB in 0..1.
#[derive(Default, Clone)]
pub struct Mesh {
    pub tri: Vec<f32>,
    pub line: Vec<f32>,
}

pub const TRI_STRIDE: usize = 9;
pub const LINE_STRIDE: usize = 6;

fn rgb(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

impl Mesh {
    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], na: [f64; 3], nb: [f64; 3], nc: [f64; 3], col: u32) {
        let k = rgb(col);
        for (p, n) in [(a, na), (b, nb), (c, nc)] {
            self.tri.extend([p[0] as f32, p[1] as f32, p[2] as f32, n[0] as f32, n[1] as f32, n[2] as f32, k[0], k[1], k[2]]);
        }
    }

    /// Flat-shaded triangle (normal from the winding; the shader lights both sides).
    pub fn flat(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], col: u32) {
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l > 1e-12 {
            let n = [n[0] / l, n[1] / l, n[2] / l];
            self.tri(a, b, c, n, n, n, col);
        }
    }

    pub fn quad(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], col: u32) {
        self.flat(a, b, c, col);
        self.flat(a, c, d, col);
    }

    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], col: u32) {
        let k = rgb(col);
        for p in [a, b] {
            self.line.extend([p[0] as f32, p[1] as f32, p[2] as f32, k[0], k[1], k[2]]);
        }
    }

    pub fn triangles(&self) -> usize {
        self.tri.len() / TRI_STRIDE / 3
    }

    /// [minx, miny, minz, maxx, maxy, maxz] of the triangles.
    pub fn bounds(&self) -> Option<[f32; 6]> {
        let mut it = self.tri.chunks_exact(TRI_STRIDE);
        let f = it.next()?;
        let mut b = [f[0], f[1], f[2], f[0], f[1], f[2]];
        for v in it {
            for k in 0..3 {
                b[k] = b[k].min(v[k]);
                b[k + 3] = b[k + 3].max(v[k]);
            }
        }
        Some(b)
    }
}

pub const MAX_PRIMITIVES: usize = 25_000;
pub const GROUND: u32 = 0xC9CEC3;

/// Ready-to-upload scene: the buildings, then the ground.
#[derive(Default)]
pub struct Scene {
    pub mesh: Mesh,
    /// Of the buildings, None when there are none.
    pub bounds: Option<[f32; 6]>,
    /// Of the selected buildings.
    pub focus: Option<[f32; 6]>,
    pub buildings: usize,
    pub parts: usize,
    /// More buildings than MAX_PRIMITIVES in the area: some are left out.
    pub capped: bool,
    /// Triangle ranges per building, for picking: owner[i] owns triangles start[i]..start[i+1].
    pub owner: Vec<Prim>,
    pub start: Vec<u32>,
}

impl Scene {
    /// Building that owns triangle t (None for the ground).
    pub fn owner_of(&self, t: u32) -> Option<Prim> {
        let i = self.start.partition_point(|&s| s <= t).checked_sub(1)?;
        self.owner.get(i).copied()
    }
}

struct Entry {
    sig: u64,
    mesh: Mesh,
    bounds: Option<[f32; 6]>,
}

/// Builds scenes and keeps each building's geometry until what it depends on changes.
#[derive(Default)]
pub struct SceneBuilder {
    cache: AHashMap<Prim, Entry>,
    /// Local frame origin (lat, lon), kept while the view stays near it.
    pub local: Option<mesher::Local>,
    layer: Option<String>,
}

impl SceneBuilder {
    /// Buildings whose box touches `area` (Mercator), plus the selection's buildings. `preview` shows tag
    /// changes on some buildings before they are written.
    pub fn build(&mut self, layer: &str, ds: &DataSet, area: [f64; 4], selection: &[Prim], preview: Option<(&[Prim], &[(String, Option<String>)])>) -> Scene {
        if self.layer.as_deref() != Some(layer) {
            self.cache.clear();
            self.local = None;
            self.layer = Some(layer.to_string());
        }
        let centre = osm::to_latlon([(area[0] + area[2]) / 2.0, (area[1] + area[3]) / 2.0]);
        // far from the origin, f32 positions lose precision: start a new frame
        if self.local.is_none_or(|l| ((l.lat0 - centre.0).powi(2) + (l.lon0 - centre.1).powi(2)).sqrt() > 0.2) {
            self.local = Some(mesher::Local::new(centre.0, centre.1));
            self.cache.clear();
        }
        let local = self.local.unwrap();
        let sel: AHashSet<Prim> = selection.iter().copied().collect();
        let mut cands = mesher::areas_in(ds, area, |q| mesher::is_candidate(ds, q));
        let mut scene = Scene::default();
        if cands.len() > MAX_PRIMITIVES {
            scene.capped = true;
            cands.truncate(MAX_PRIMITIVES);
        }
        for &p in selection {
            if mesher::is_candidate(ds, p) && !cands.contains(&p) {
                cands.push(p);
            }
        }
        let mut used = Vec::with_capacity(cands.len());
        for &p in &cands {
            let selected = is_selected(ds, p, &sel);
            let hidden = mesher::hidden(ds, p);
            let over = preview.filter(|v| v.0.contains(&p)).map(|v| v.1);
            let mut sig = signature(ds, p, selected, hidden);
            if let Some(o) = over {
                let mut h = ahash::AHasher::default();
                (sig, o).hash(&mut h);
                sig = h.finish();
            }
            if self.cache.get(&p).is_none_or(|e| e.sig != sig) {
                let mut mesh = Mesh::default();
                if !hidden {
                    mesher::build(ds, p, selected, over, &local, &mut mesh);
                }
                let bounds = mesh.bounds();
                self.cache.insert(p, Entry { sig, mesh, bounds });
            }
            if !hidden {
                if mesher::is_part(ds, p) {
                    scene.parts += 1;
                } else {
                    scene.buildings += 1;
                }
            }
            let e = &self.cache[&p];
            if let Some(b) = e.bounds {
                scene.bounds = Some(union(scene.bounds, b));
                if selected {
                    scene.focus = Some(union(scene.focus, b));
                }
            }
            used.push(p);
        }
        let keep: AHashSet<Prim> = cands.iter().copied().collect();
        self.cache.retain(|p, _| keep.contains(p));
        let tri_len: usize = used.iter().map(|p| self.cache[p].mesh.tri.len()).sum();
        let line_len: usize = used.iter().map(|p| self.cache[p].mesh.line.len()).sum();
        scene.mesh.tri.reserve(tri_len + 6 * TRI_STRIDE);
        scene.mesh.line.reserve(line_len);
        for p in used {
            let e = &self.cache[&p];
            scene.owner.push(p);
            scene.start.push((scene.mesh.tri.len() / TRI_STRIDE / 3) as u32);
            scene.mesh.tri.extend_from_slice(&e.mesh.tri);
            scene.mesh.line.extend_from_slice(&e.mesh.line);
        }
        // the ground owns nothing: its range starts after the last building
        scene.start.push((scene.mesh.tri.len() / TRI_STRIDE / 3) as u32);
        ground(&mut scene);
        scene
    }
}

/// Selected itself, or one of its nodes or member ways is (editing a vertex highlights its building).
fn is_selected(ds: &DataSet, p: Prim, sel: &AHashSet<Prim>) -> bool {
    if sel.is_empty() {
        return false;
    }
    if sel.contains(&p) {
        return true;
    }
    match p {
        Prim::Way(w) => ds.ways[w as usize].nodes.iter().any(|&n| sel.contains(&Prim::Node(n))),
        Prim::Rel(r) => mesher::is_way_member(ds, r).any(|w| sel.contains(&Prim::Way(w)) || ds.ways[w as usize].nodes.iter().any(|&n| sel.contains(&Prim::Node(n)))),
        Prim::Node(_) => false,
    }
}

/// Hash of what the geometry depends on: tags, node positions, selection, hidden, and the outline's tags for parts.
fn signature(ds: &DataSet, p: Prim, selected: bool, hidden: bool) -> u64 {
    let mut h = ahash::AHasher::default();
    let tags = |h: &mut ahash::AHasher, q: Prim| {
        for &(k, v) in &ds.tags(q).0 {
            ds.strings.str(k).hash(h);
            ds.strings.str(v).hash(h);
        }
    };
    let nodes = |h: &mut ahash::AHasher, w: u32| {
        for &n in &ds.ways[w as usize].nodes {
            let q = ds.nodes[n as usize].pos;
            (q[0].to_bits(), q[1].to_bits()).hash(h);
        }
    };
    tags(&mut h, p);
    (selected, hidden).hash(&mut h);
    match p {
        Prim::Way(w) => nodes(&mut h, w),
        Prim::Rel(r) => {
            for m in &ds.rels[r as usize].members {
                ds.strings.str(m.role).hash(&mut h);
            }
            for w in mesher::is_way_member(ds, r) {
                nodes(&mut h, w);
            }
        }
        Prim::Node(_) => {}
    }
    if mesher::is_part(ds, p) {
        if let Some(o) = mesher::outline_of(ds, p) {
            tags(&mut h, o);
        }
    }
    h.finish()
}

fn union(a: Option<[f32; 6]>, b: [f32; 6]) -> [f32; 6] {
    match a {
        None => b,
        Some(a) => [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2]), a[3].max(b[3]), a[4].max(b[4]), a[5].max(b[5])],
    }
}

/// Ground square around the buildings, a little below 0 so it never fights with floors.
fn ground(s: &mut Scene) {
    let b = s.bounds.unwrap_or([-50.0, -50.0, 0.0, 50.0, 50.0, 10.0]);
    let (cx, cy) = (((b[0] + b[3]) / 2.0) as f64, ((b[1] + b[4]) / 2.0) as f64);
    let r = (3.0 * (b[3] - b[0]).max(b[4] - b[1]) as f64).max(200.0);
    let (z, up) = (-0.02, [0.0, 0.0, 1.0]);
    let p = [[cx - r, cy - r, z], [cx + r, cy - r, z], [cx + r, cy + r, z], [cx - r, cy + r, z]];
    s.mesh.tri(p[0], p[1], p[2], up, up, up, GROUND);
    s.mesh.tri(p[0], p[2], p[3], up, up, up, GROUND);
}

#[cfg(test)]
mod tests {
    use super::*;
    use roofs::RoofTags;
    use s3db::Roof;

    fn house() -> Vec<[f64; 2]> {
        vec![[-6.0, -4.0], [6.0, -4.0], [6.0, 4.0], [-6.0, 4.0]]
    }

    #[test]
    fn gabled_roof() {
        let plan = roofs::make(Roof::Gabled, &RoofTags::default(), &house(), false, 40.0);
        // default pitch 25° over the 4 m half width
        assert!((plan.height - 4.0 * 25f64.to_radians().tan()).abs() < 1e-9);
        assert!((plan.at(0.0, 0.0) - plan.height).abs() < 1e-9 && plan.at(0.0, 4.0).abs() < 1e-9);
        let faces = roofs::faces(&plan, &[house()]);
        let planes: AHashSet<usize> = faces.iter().map(|f| f.0).collect();
        assert_eq!(planes.len(), 2);
    }

    #[test]
    fn every_shape_meshes() {
        for shape in [Roof::Flat, Roof::Skillion, Roof::Gabled, Roof::Saltbox, Roof::HalfHipped, Roof::SideHipped, Roof::Hipped, Roof::Pyramidal, Roof::Gambrel, Roof::Mansard, Roof::Round, Roof::Dome, Roof::Onion, Roof::Cone] {
            let plan = roofs::make(shape, &RoofTags::default(), &house(), false, 40.0);
            let mut m = Mesh::default();
            mesher::emit_for_test(&plan, &[house()], 0.0, 6.0, &mut m);
            let b = m.bounds().unwrap();
            assert!(m.triangles() > 8, "{shape:?}");
            // tangent planes (vault, dome) stand a little above the ideal surface
            assert!(b[2] >= -1e-6 && b[5] as f64 <= 6.0 + plan.height * 1.02 + 1e-3 && b[5] >= 6.0, "{shape:?} {b:?}");
            for v in m.tri.chunks_exact(TRI_STRIDE) {
                let l = (v[3] * v[3] + v[4] * v[4] + v[5] * v[5]).sqrt();
                assert!((l - 1.0).abs() < 1e-3, "{shape:?} normal {l}");
            }
        }
    }

    #[test]
    fn courtyard_and_heights() {
        let outer = vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
        let hole = vec![[5.0, 5.0], [5.0, 15.0], [15.0, 15.0], [15.0, 5.0]];
        let pieces = roofs::trapezoids(&[outer.clone(), hole.clone()]);
        let area: f64 = pieces.iter().map(|p| roofs::area(p).abs()).sum();
        assert!((area - 300.0).abs() < 1e-6, "{area}");
        let d = osm::read_osm(
            "<osm><node id='1' version='1' lat='0' lon='0'/><node id='2' version='1' lat='0' lon='0.0002'/><node id='3' version='1' lat='0.0001' lon='0.0002'/><node id='4' version='1' lat='0.0001' lon='0'/>\
             <way id='10' version='1'><nd ref='1'/><nd ref='2'/><nd ref='3'/><nd ref='4'/><nd ref='1'/><tag k='building' v='yes'/><tag k='building:levels' v='4'/><tag k='roof:shape' v='hipped'/><tag k='roof:height' v='3'/></way></osm>",
        )
        .unwrap();
        let mut sb = SceneBuilder::default();
        let area = d.way_bbox(0).unwrap();
        let s = sb.build("t", &d, area, &[], None);
        assert_eq!(s.buildings, 1);
        let b = s.bounds.unwrap();
        // 4 levels of walls (12 m) and a 3 m roof
        assert!((b[5] - 15.0).abs() < 1e-3, "{b:?}");
        assert_eq!(s.owner_of(0), Some(Prim::Way(0)));
        // a preview changes the mesh without touching the data, and goes away with it
        let over = [("roof:shape".to_string(), Some("flat".to_string())), ("roof:height".to_string(), None)];
        let flat = sb.build("t", &d, area, &[], Some((&[Prim::Way(0)], &over)));
        assert!((flat.bounds.unwrap()[5] - 12.0).abs() < 1e-3);
        assert!((sb.build("t", &d, area, &[], None).bounds.unwrap()[5] - 15.0).abs() < 1e-3);
        // a 30° pitch on the 11.1 m wide house, as a gabled roof: tan 30° × 5.56 m
        let gabled = [("roof:shape".to_string(), Some("gabled".to_string()))];
        let h = mesher::roof_height_for(&d, Prim::Way(0), Some(&gabled), 30.0).unwrap();
        assert!((h - 30f64.to_radians().tan() * 5.56).abs() < 0.02, "{h}");
        // 80° would be taller than a building tagged height=15: capped to the room
        let tall = [gabled[0].clone(), ("height".to_string(), Some("15".to_string()))];
        assert!((mesher::roof_height_for(&d, Prim::Way(0), Some(&tall), 80.0).unwrap() - 15.0).abs() < 1e-6);
        let hint = mesher::hint(&d, Prim::Way(0), None).unwrap();
        assert!((hint.top - 15.0).abs() < 1e-6 && hint.source == "niveaux");
        // the ridge runs along the long (east-west) side
        assert!(hint.frame[2].abs() > 0.99, "{:?}", hint.frame);
        let back = hint.local.merc(hint.local.of(d.nodes[0].pos));
        assert!((back[0] - d.nodes[0].pos[0]).abs() < 1e-6 && (back[1] - d.nodes[0].pos[1]).abs() < 1e-6);
    }

    #[test]
    fn sample_files() {
        for f in ["../../data/sample.osm", "../../data/jaques coeur.osm"] {
            let Ok(text) = std::fs::read_to_string(f) else { continue };
            let d = osm::read_osm(&text).unwrap();
            let all = (0..d.nodes.len()).map(|i| d.nodes[i].pos).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
            let mut sb = SceneBuilder::default();
            let s = sb.build("t", &d, all, &[], None);
            assert!(s.buildings > 10, "{f}: {}", s.buildings);
            let b = s.bounds.unwrap();
            assert!(b[5] < 400.0 && b[2] > -1.0, "{f}: {b:?}");
            // a second build reuses every building
            let t0 = std::time::Instant::now();
            let again = sb.build("t", &d, all, &[], None);
            assert_eq!(again.mesh.tri.len(), s.mesh.tri.len());
            eprintln!("{f}: {} buildings, {} parts, {} triangles, rebuild from cache {:?}", s.buildings, s.parts, s.mesh.triangles(), t0.elapsed());
        }
    }
}
