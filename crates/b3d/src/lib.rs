//! 3D buildings (Simple 3D Buildings), ported from the josm-3d-buildings plugin: tag reading, roofs as the
//! minimum of planes, walls that follow the roof line, and a scene with a per-building cache so editing one
//! building re-meshes only that building.

pub mod mesher;
pub mod quick;
pub mod roofs;
pub mod s3db;

use ahash::{AHashMap, AHashSet};
use osm::{DataSet, Primitive};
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

fn rgb(colour: u32) -> [f32; 3] {
    [((colour >> 16) & 255) as f32 / 255.0, ((colour >> 8) & 255) as f32 / 255.0, (colour & 255) as f32 / 255.0]
}

impl Mesh {
    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], normal_a: [f64; 3], normal_b: [f64; 3], normal_c: [f64; 3], colour: u32) {
        let colour_rgb = rgb(colour);
        for (position, normal) in [(a, normal_a), (b, normal_b), (c, normal_c)] {
            self.tri.extend([
                position[0] as f32,
                position[1] as f32,
                position[2] as f32,
                normal[0] as f32,
                normal[1] as f32,
                normal[2] as f32,
                colour_rgb[0],
                colour_rgb[1],
                colour_rgb[2],
            ]);
        }
    }

    /// Flat-shaded triangle (normal from the winding; the shader lights both sides).
    pub fn flat(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], colour: u32) {
        let (edge_ab, edge_ac) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let cross = [
            edge_ab[1] * edge_ac[2] - edge_ab[2] * edge_ac[1],
            edge_ab[2] * edge_ac[0] - edge_ab[0] * edge_ac[2],
            edge_ab[0] * edge_ac[1] - edge_ab[1] * edge_ac[0],
        ];
        let cross_length = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        if cross_length > 1e-12 {
            let normal = [cross[0] / cross_length, cross[1] / cross_length, cross[2] / cross_length];
            self.tri(a, b, c, normal, normal, normal, colour);
        }
    }

    pub fn quad(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], colour: u32) {
        self.flat(a, b, c, colour);
        self.flat(a, c, d, colour);
    }

    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], colour: u32) {
        let colour_rgb = rgb(colour);
        for position in [a, b] {
            self.line.extend([position[0] as f32, position[1] as f32, position[2] as f32, colour_rgb[0], colour_rgb[1], colour_rgb[2]]);
        }
    }

    pub fn triangles(&self) -> usize {
        self.tri.len() / TRI_STRIDE / 3
    }

    /// [minx, miny, minz, maxx, maxy, maxz] of the triangles.
    pub fn bounds(&self) -> Option<[f32; 6]> {
        let mut vertices = self.tri.chunks_exact(TRI_STRIDE);
        let first = vertices.next()?;
        let mut bounds = [first[0], first[1], first[2], first[0], first[1], first[2]];
        for vertex in vertices {
            for axis in 0..3 {
                bounds[axis] = bounds[axis].min(vertex[axis]);
                bounds[axis + 3] = bounds[axis + 3].max(vertex[axis]);
            }
        }
        Some(bounds)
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
    pub owner: Vec<Primitive>,
    pub start: Vec<u32>,
}

impl Scene {
    /// Building that owns triangle `triangle` (None for the ground).
    pub fn owner_of(&self, triangle: u32) -> Option<Primitive> {
        let index = self.start.partition_point(|&start| start <= triangle).checked_sub(1)?;
        self.owner.get(index).copied()
    }
}

struct CachedBuilding {
    signature: u64,
    mesh: Mesh,
    bounds: Option<[f32; 6]>,
}

/// Builds scenes and keeps each building's geometry until what it depends on changes.
#[derive(Default)]
pub struct SceneBuilder {
    cache: AHashMap<Primitive, CachedBuilding>,
    /// `DataSet::version` and `any_part_hides_outline` that `data_states` was worked out for.
    data_states_key: Option<(u64, bool)>,
    /// Of each building seen since: whether its parts hide it, and `data_signature`. Too slow to work out again
    /// for every building each time the view moves.
    data_states: AHashMap<Primitive, (bool, u64)>,
    /// Local frame origin (lat, lon), kept while the view stays near it.
    pub local: Option<mesher::Local>,
    layer: Option<String>,
    /// An outline with any building:part is hidden, however little of it the parts cover.
    pub any_part_hides_outline: bool,
    /// Never drawn: the building of the 3D edit mode (shown as its envelope) and the parts it hides.
    pub hidden: Vec<Primitive>,
}

impl SceneBuilder {
    /// Buildings whose box touches `area` (Mercator), plus the selection's buildings. `preview` shows tag
    /// changes on some buildings before they are written.
    pub fn build(&mut self, layer: &str, dataset: &DataSet, area: [f64; 4], selection: &[Primitive], preview: Option<(&[Primitive], &[(String, Option<String>)])>) -> Scene {
        if self.layer.as_deref() != Some(layer) {
            self.cache.clear();
            self.data_states_key = None;
            self.local = None;
            self.layer = Some(layer.to_string());
        }
        let centre = osm::mercator_to_latlon([(area[0] + area[2]) / 2.0, (area[1] + area[3]) / 2.0]);
        // far from the origin, f32 positions lose precision: start a new frame
        if self.local.is_none_or(|frame| ((frame.lat0 - centre.0).powi(2) + (frame.lon0 - centre.1).powi(2)).sqrt() > 0.2) {
            self.local = Some(mesher::Local::new(centre.0, centre.1));
            self.cache.clear();
        }
        let local = self.local.unwrap();
        let data_states_key = Some((dataset.version, self.any_part_hides_outline));
        if self.data_states_key != data_states_key {
            self.data_states_key = data_states_key;
            self.data_states.clear();
        }
        let selected_set: AHashSet<Primitive> = selection.iter().copied().collect();
        let mut candidates = mesher::areas_in(dataset, area, |prim| mesher::is_candidate(dataset, prim));
        let mut scene = Scene::default();
        if candidates.len() > MAX_PRIMITIVES {
            scene.capped = true;
            candidates.truncate(MAX_PRIMITIVES);
        }
        for &prim in selection {
            if mesher::is_candidate(dataset, prim) && !candidates.contains(&prim) {
                candidates.push(prim);
            }
        }
        let mut drawn = Vec::with_capacity(candidates.len());
        for &prim in &candidates {
            let selected = is_selected(dataset, prim, &selected_set);
            let (hidden_by_parts, data_signature) =
                *self.data_states.entry(prim).or_insert_with(|| (mesher::hidden(dataset, prim, self.any_part_hides_outline), data_signature(dataset, prim)));
            let hidden = self.hidden.contains(&prim) || hidden_by_parts;
            let tag_overrides = preview.filter(|(previewed, _)| previewed.contains(&prim)).map(|(_, overrides)| overrides);
            let mut hasher = ahash::AHasher::default();
            (data_signature, selected, hidden, tag_overrides).hash(&mut hasher);
            let building_signature = hasher.finish();
            if self.cache.get(&prim).is_none_or(|cached| cached.signature != building_signature) {
                let mut mesh = Mesh::default();
                if !hidden {
                    mesher::build(dataset, prim, selected, tag_overrides, &local, &mut mesh);
                }
                let bounds = mesh.bounds();
                self.cache.insert(prim, CachedBuilding { signature: building_signature, mesh, bounds });
            }
            if !hidden {
                if mesher::is_part(dataset, prim) {
                    scene.parts += 1;
                } else {
                    scene.buildings += 1;
                }
            }
            if let Some(bounds) = self.cache[&prim].bounds {
                scene.bounds = Some(union(scene.bounds, bounds));
                if selected {
                    scene.focus = Some(union(scene.focus, bounds));
                }
            }
            drawn.push(prim);
        }
        let candidate_set: AHashSet<Primitive> = candidates.iter().copied().collect();
        self.cache.retain(|prim, _| candidate_set.contains(prim));
        let triangle_floats: usize = drawn.iter().map(|prim| self.cache[prim].mesh.tri.len()).sum();
        let line_floats: usize = drawn.iter().map(|prim| self.cache[prim].mesh.line.len()).sum();
        scene.mesh.tri.reserve(triangle_floats + 6 * TRI_STRIDE);
        scene.mesh.line.reserve(line_floats);
        for prim in drawn {
            let cached = &self.cache[&prim];
            scene.owner.push(prim);
            scene.start.push((scene.mesh.tri.len() / TRI_STRIDE / 3) as u32);
            scene.mesh.tri.extend_from_slice(&cached.mesh.tri);
            scene.mesh.line.extend_from_slice(&cached.mesh.line);
        }
        // the ground owns nothing: its range starts after the last building
        scene.start.push((scene.mesh.tri.len() / TRI_STRIDE / 3) as u32);
        ground(&mut scene);
        scene
    }
}

/// Selected itself, or one of its nodes or member ways is (editing a vertex highlights its building).
fn is_selected(dataset: &DataSet, prim: Primitive, selected_set: &AHashSet<Primitive>) -> bool {
    if selected_set.is_empty() {
        return false;
    }
    if selected_set.contains(&prim) {
        return true;
    }
    let way_or_node_selected = |way: u32| selected_set.contains(&Primitive::Way(way)) || dataset.ways[way as usize].nodes.iter().any(|&node| selected_set.contains(&Primitive::Node(node)));
    match prim {
        Primitive::Way(way) => dataset.ways[way as usize].nodes.iter().any(|&node| selected_set.contains(&Primitive::Node(node))),
        Primitive::Relation(relation) => mesher::is_way_member(dataset, relation).any(way_or_node_selected),
        Primitive::Node(_) => false,
    }
}

/// Hash of the data the geometry depends on: tags, node positions, and the outline's tags for parts.
fn data_signature(dataset: &DataSet, prim: Primitive) -> u64 {
    let mut hasher = ahash::AHasher::default();
    let hash_tags = |hasher: &mut ahash::AHasher, tagged: Primitive| {
        for &(key, value) in &dataset.tags(tagged).0 {
            dataset.strings.str(key).hash(hasher);
            dataset.strings.str(value).hash(hasher);
        }
    };
    let hash_node_positions = |hasher: &mut ahash::AHasher, way: u32| {
        for &node in &dataset.ways[way as usize].nodes {
            let position = dataset.nodes[node as usize].pos;
            (position[0].to_bits(), position[1].to_bits()).hash(hasher);
        }
    };
    hash_tags(&mut hasher, prim);
    match prim {
        Primitive::Way(way) => hash_node_positions(&mut hasher, way),
        Primitive::Relation(relation) => {
            for member in &dataset.relations[relation as usize].members {
                dataset.strings.str(member.role).hash(&mut hasher);
            }
            for way in mesher::is_way_member(dataset, relation) {
                hash_node_positions(&mut hasher, way);
            }
        }
        Primitive::Node(_) => {}
    }
    if mesher::is_part(dataset, prim) {
        if let Some(outline) = mesher::outline_of(dataset, prim) {
            hash_tags(&mut hasher, outline);
        }
    }
    hasher.finish()
}

fn union(a: Option<[f32; 6]>, b: [f32; 6]) -> [f32; 6] {
    match a {
        None => b,
        Some(a) => [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2]), a[3].max(b[3]), a[4].max(b[4]), a[5].max(b[5])],
    }
}

/// The ground square around buildings of these bounds, local metres [min x, min y, max x, max y].
pub fn ground_square(bounds: Option<[f32; 6]>) -> [f64; 4] {
    let bounds = bounds.unwrap_or([-50.0, -50.0, 0.0, 50.0, 50.0, 10.0]);
    let (centre_x, centre_y) = (((bounds[0] + bounds[3]) / 2.0) as f64, ((bounds[1] + bounds[4]) / 2.0) as f64);
    let half_size = (3.0 * (bounds[3] - bounds[0]).max(bounds[4] - bounds[1]) as f64).max(200.0);
    [centre_x - half_size, centre_y - half_size, centre_x + half_size, centre_y + half_size]
}

/// Ground square around the buildings, a little below 0 so it never fights with floors.
fn ground(scene: &mut Scene) {
    let [min_x, min_y, max_x, max_y] = ground_square(scene.bounds);
    let (z, up) = (-0.02, [0.0, 0.0, 1.0]);
    let corners = [[min_x, min_y, z], [max_x, min_y, z], [max_x, max_y, z], [min_x, max_y, z]];
    scene.mesh.tri(corners[0], corners[1], corners[2], up, up, up, GROUND);
    scene.mesh.tri(corners[0], corners[2], corners[3], up, up, up, GROUND);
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
            let mut mesh = Mesh::default();
            mesher::emit_for_test(&plan, &[house()], 0.0, 6.0, &mut mesh);
            let bounds = mesh.bounds().unwrap();
            assert!(mesh.triangles() > 8, "{shape:?}");
            // tangent planes (vault, dome) stand a little above the ideal surface
            assert!(bounds[2] >= -1e-6 && bounds[5] as f64 <= 6.0 + plan.height * 1.02 + 1e-3 && bounds[5] >= 6.0, "{shape:?} {bounds:?}");
            for vertex in mesh.tri.chunks_exact(TRI_STRIDE) {
                let normal_length = (vertex[3] * vertex[3] + vertex[4] * vertex[4] + vertex[5] * vertex[5]).sqrt();
                assert!((normal_length - 1.0).abs() < 1e-3, "{shape:?} normal {normal_length}");
            }
        }
    }

    #[test]
    fn courtyard_and_heights() {
        let outer = vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
        let hole = vec![[5.0, 5.0], [5.0, 15.0], [15.0, 15.0], [15.0, 5.0]];
        let pieces = roofs::trapezoids(&[outer.clone(), hole.clone()]);
        let area: f64 = pieces.iter().map(|piece| roofs::area(piece).abs()).sum();
        assert!((area - 300.0).abs() < 1e-6, "{area}");
        let dataset = osm::read_osm(
            "<osm><node id='1' version='1' lat='0' lon='0'/><node id='2' version='1' lat='0' lon='0.0002'/><node id='3' version='1' lat='0.0001' lon='0.0002'/><node id='4' version='1' lat='0.0001' lon='0'/>\
             <way id='10' version='1'><nd ref='1'/><nd ref='2'/><nd ref='3'/><nd ref='4'/><nd ref='1'/><tag k='building' v='yes'/><tag k='building:levels' v='4'/><tag k='roof:shape' v='hipped'/><tag k='roof:height' v='3'/></way></osm>",
        )
        .unwrap();
        let mut scene_builder = SceneBuilder::default();
        let area = dataset.way_bbox(0).unwrap();
        let scene = scene_builder.build("t", &dataset, area, &[], None);
        assert_eq!(scene.buildings, 1);
        let bounds = scene.bounds.unwrap();
        // 4 levels of walls (12 m) and a 3 m roof
        assert!((bounds[5] - 15.0).abs() < 1e-3, "{bounds:?}");
        assert_eq!(scene.owner_of(0), Some(Primitive::Way(0)));
        // a preview changes the mesh without touching the data, and goes away with it
        let flat_override = [("roof:shape".to_string(), Some("flat".to_string())), ("roof:height".to_string(), None)];
        let flat = scene_builder.build("t", &dataset, area, &[], Some((&[Primitive::Way(0)], &flat_override)));
        assert!((flat.bounds.unwrap()[5] - 12.0).abs() < 1e-3);
        assert!((scene_builder.build("t", &dataset, area, &[], None).bounds.unwrap()[5] - 15.0).abs() < 1e-3);
        // a 30° pitch on the 11.1 m wide house, as a gabled roof: tan 30° × 5.56 m
        let gabled = [("roof:shape".to_string(), Some("gabled".to_string()))];
        let roof_height = mesher::roof_height_for(&dataset, Primitive::Way(0), Some(&gabled), 30.0).unwrap();
        assert!((roof_height - 30f64.to_radians().tan() * 5.56).abs() < 0.02, "{roof_height}");
        // 80° would be taller than a building tagged height=15: capped to the room
        let tall = [gabled[0].clone(), ("height".to_string(), Some("15".to_string()))];
        assert!((mesher::roof_height_for(&dataset, Primitive::Way(0), Some(&tall), 80.0).unwrap() - 15.0).abs() < 1e-6);
        let hint = mesher::hint(&dataset, Primitive::Way(0), None).unwrap();
        assert!((hint.top - 15.0).abs() < 1e-6 && hint.source == "levels");
        // the ridge runs along the long (east-west) side
        assert!(hint.frame[2].abs() > 0.99, "{:?}", hint.frame);
        let round_trip = hint.local.merc(hint.local.of(dataset.nodes[0].pos));
        assert!((round_trip[0] - dataset.nodes[0].pos[0]).abs() < 1e-6 && (round_trip[1] - dataset.nodes[0].pos[1]).abs() < 1e-6);
    }

    #[test]
    fn outline_hidden_by_a_partial_part_only_on_request() {
        let mut dataset = osm::read_osm(
            "<osm><node id='1' version='1' lat='0' lon='0'/><node id='2' version='1' lat='0' lon='0.0004'/><node id='3' version='1' lat='0.0002' lon='0.0004'/><node id='4' version='1' lat='0.0002' lon='0'/>\
             <node id='5' version='1' lat='0.00005' lon='0.00005'/><node id='6' version='1' lat='0.00005' lon='0.0001'/><node id='7' version='1' lat='0.0001' lon='0.0001'/><node id='8' version='1' lat='0.0001' lon='0.00005'/>\
             <way id='10' version='1'><nd ref='1'/><nd ref='2'/><nd ref='3'/><nd ref='4'/><nd ref='1'/><tag k='building' v='yes'/></way>\
             <way id='11' version='1'><nd ref='5'/><nd ref='6'/><nd ref='7'/><nd ref='8'/><nd ref='5'/><tag k='building:part' v='yes'/></way></osm>",
        )
        .unwrap();
        let area = dataset.way_bbox(0).unwrap();
        let mut scene_builder = SceneBuilder::default();
        assert_eq!(scene_builder.build("t", &dataset, area, &[], None).buildings, 1);
        scene_builder.any_part_hides_outline = true;
        let scene = scene_builder.build("t", &dataset, area, &[], None);
        assert_eq!((scene.buildings, scene.parts), (0, 1));
        // an edit is seen even though the hidden outlines are remembered between builds
        let mut edit = dataset.edit();
        edit.set_tag(Primitive::Way(1), "building:part", None);
        edit.commit("untag the part");
        let scene = scene_builder.build("t", &dataset, area, &[], None);
        assert_eq!((scene.buildings, scene.parts), (1, 0));
    }

    #[test]
    fn sample_files() {
        for path in ["../../data/sample.osm", "../../data/jaques coeur.osm"] {
            let Ok(text) = std::fs::read_to_string(path) else { continue };
            let dataset = osm::read_osm(&text).unwrap();
            let all = dataset.nodes.iter().map(|node| node.pos).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |bbox, position| {
                [bbox[0].min(position[0]), bbox[1].min(position[1]), bbox[2].max(position[0]), bbox[3].max(position[1])]
            });
            let mut scene_builder = SceneBuilder::default();
            let scene = scene_builder.build("t", &dataset, all, &[], None);
            assert!(scene.buildings > 10, "{path}: {}", scene.buildings);
            let bounds = scene.bounds.unwrap();
            assert!(bounds[5] < 400.0 && bounds[2] > -1.0, "{path}: {bounds:?}");
            // a second build reuses every building
            let started = std::time::Instant::now();
            let again = scene_builder.build("t", &dataset, all, &[], None);
            assert_eq!(again.mesh.tri.len(), scene.mesh.tri.len());
            eprintln!("{path}: {} buildings, {} parts, {} triangles, rebuild from cache {:?}", scene.buildings, scene.parts, scene.mesh.triangles(), started.elapsed());
        }
    }
}
