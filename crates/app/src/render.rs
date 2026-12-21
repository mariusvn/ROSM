//! 2D map renderer on wgpu. Data is cut into square Mercator tiles; each tile owns its GPU buffers
//! (area triangles, line segments as instanced quads, node markers) with positions relative to the tile
//! origin, so f32 stays precise at any zoom. An edit only re-tessellates the tiles it touches.

use crate::style::{self, node_style, way_style};
use crate::view::View;
use ahash::{AHashMap, AHashSet};
use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;
use osm::{DataSet, Primitive};
use rayon::prelude::*;
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// Side of a render tile, in Mercator metres.
pub const TILE_SIZE: f64 = 1024.0;
/// Tile column and row (Mercator position divided by `TILE_SIZE`).
type TileKey = (i32, i32);

fn tile_key_of(mercator: [f64; 2]) -> TileKey {
    ((mercator[0] / TILE_SIZE).floor() as i32, (mercator[1] / TILE_SIZE).floor() as i32)
}

fn tile_origin(key: TileKey) -> [f64; 2] {
    [key.0 as f64 * TILE_SIZE, key.1 as f64 * TILE_SIZE]
}

/// Vertex of an area (fields in the order of the shader's vertex locations 0..5).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct AreaVertex {
    /// Mercator metres relative to the tile origin.
    position: [f32; 2],
    /// Inward offset direction of a band vertex (zero on the outline and for fill triangles). For pattern
    /// triangles, x holds the area's top instead, where the stripes start.
    band_direction: [f32; 2],
    color: u32,
    /// Polygon area / perimeter in Mercator metres: how thick the area is.
    thickness: f32,
    /// 0 = full-fill triangle, 1 = band triangle, 2 = full fill with the intermittent water stripe pattern.
    kind: f32,
    /// Depth of this area inside its tile: the band is clipped to the pixels its own interior marked.
    depth: f32,
}

/// Depth ids (`depth_of`): each thick area marks its interior with its own id, the smallest area keeping
/// the pixel, and its band passes the depth test only where the stored id is its own. The stencil then lets
/// each pixel be banded once, so overlapping band pieces never blend twice.
const DEPTH_ID_STEP: f32 = 1.0 / (1 << 20) as f32;
/// Format of the depth/stencil buffer eframe is asked for (main.rs: depth 24, stencil 8).
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// Width of JOSM-style partial fill, in points: the band along the inside of an area's outline.
/// When the area is too thin on screen for the band, it is filled completely instead.
pub const PARTIAL_FILL_BAND_POINTS: f32 = 22.0;

/// One line segment, drawn as an instanced quad.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineInstance {
    start: [f32; 2],
    end: [f32; 2],
    color: u32,
    /// Points; a negative value `-(row + 1)` picks a row of the preview theme's zoom-dependent width table.
    width: f32,
    /// Dash length in points (0: solid).
    dash: f32,
    /// Distance along the way at `start`, in Mercator metres, so dashes continue across segments.
    dash_offset: f32,
    /// Gap between dashes in points.
    gap: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MarkerInstance {
    position: [f32; 2],
    color: u32,
    /// Points.
    size: f32,
    /// 0 = square, 1 = circle.
    shape: u32,
    /// The marker is hidden above this many Mercator metres per point.
    max_metres_per_point: f32,
}

/// Per-tile uniforms (field order and padding match `struct U` in the shader).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TileUniforms {
    /// Tile origin minus the view centre, in Mercator metres.
    tile_offset: [f32; 2],
    /// Physical pixels per Mercator metre.
    pixels_per_metre: f32,
    /// Mercator metres per point (marker visibility).
    metres_per_point: f32,
    /// Half the viewport size in physical pixels.
    half_viewport: [f32; 2],
    pixels_per_point: f32,
    alpha: f32,
    /// Partial-fill band width in physical pixels.
    band_pixels: f32,
    _padding: [f32; 3],
    /// Preview theme line widths at the current zoom, in points (rows of carto_style::WIDTHS).
    widths: [[f32; 4]; 16],
}

/// Spacing of the per-tile uniforms in the uniform buffer (dynamic offsets must be 256-aligned).
const UNIFORM_STRIDE: u64 = 512;

const SHADER: &str = r#"
struct U { off: vec2f, ppm: f32, mercator_metres_per_point: f32, half: vec2f, pixels_per_point: f32, alpha: f32, band: f32, p0: f32, p1: f32, p2: f32, widths: array<vec4f, 16> };
@group(0) @binding(0) var<uniform> u: U;

fn px(p: vec2f) -> vec2f { return (p + u.off) * u.ppm; }
fn clip(s: vec2f) -> vec4f { return vec4f(s / u.half, 0.0, 1.0); }
fn col(c: u32) -> vec4f { let k = unpack4x8unorm(c); return vec4f(k.rgb, k.a * u.alpha); }

struct FO { @builtin(position) pos: vec4f, @location(0) c: vec4f, @location(1) @interpolate(flat) pat: f32, @location(2) wy: f32 };
const NONE = FO(vec4f(2.0, 2.0, 2.0, 1.0), vec4f(0.0), 0.0, 0.0);
// JOSM partial fill. An area thick enough on screen gets a band along the inside of its outline,
// a thin one is filled completely. Same vertex buffer, three passes:
// full fill (thin areas), interior mark in depth (thick areas), band clipped to that mark.
@vertex fn vs_full(@location(0) p: vec2f, @location(1) m: vec2f, @location(2) c: u32,
                   @location(3) r: f32, @location(4) kind: f32, @location(5) z: f32) -> FO {
    if ((kind > 0.5 && kind < 1.5) || r * u.ppm >= u.band) { return NONE; }
    // kind 2: carto's intermittent water stripes, from the top of the area (m.x), as Mapnik aligns patterns
    var o = FO(clip(px(p)), col(c), kind, (m.x - p.y) * u.ppm);
    o.pos.z = z;
    return o;
}
@vertex fn vs_mark_inside(@location(0) p: vec2f, @location(1) m: vec2f, @location(2) c: u32,
                   @location(3) r: f32, @location(4) kind: f32, @location(5) z: f32) -> FO {
    if (kind > 0.5 || r * u.ppm < u.band) { return NONE; }
    var o = FO(clip(px(p)), vec4f(0.0), 0.0, 0.0);
    o.pos.z = z;
    return o;
}
@vertex fn vs_band(@location(0) p: vec2f, @location(1) m: vec2f, @location(2) c: u32,
                   @location(3) r: f32, @location(4) kind: f32, @location(5) z: f32) -> FO {
    if (kind < 0.5 || r * u.ppm < u.band) { return NONE; }
    var o = FO(clip(px(p) + m * u.band), col(c), 0.0, 0.0);
    o.pos.z = z;
    return o;
}
@fragment fn fs_fill(i: FO) -> @location(0) vec4f {
    if (i.pat > 1.5) {
        let k = i.wy / u.pixels_per_point + 3.0;
        if (k - floor(k / 4.0) * 4.0 >= 2.0) { discard; }
    }
    return vec4f(i.c.rgb * i.c.a, i.c.a);
}

struct LO { @builtin(position) pos: vec4f, @location(0) c: vec4f, @location(1) q: vec2f,
            @location(2) len_hw: vec2f, @location(3) dash: vec2f, @location(4) gap: f32 };
@vertex fn vs_line(@builtin(vertex_index) vi: u32, @location(0) a: vec2f, @location(1) b: vec2f,
                   @location(2) c: u32, @location(3) w: f32, @location(4) dash: f32, @location(5) d0: f32,
                   @location(6) gap: f32) -> LO {
    let pa = px(a); let pb = px(b);
    var d = pb - pa; let len = length(d);
    if (len > 1e-6) { d = d / len; } else { d = vec2f(1.0, 0.0); }
    let n = vec2f(-d.y, d.x);
    // negative widths are rows of the preview theme's width tables, worked out for the current zoom
    var wpt = w;
    if (w < 0.0) { let k = u32(-w - 0.5); wpt = u.widths[k / 4u][k % 4u]; }
    if (wpt <= 0.0) { var o: LO; o.pos = vec4f(2.0, 2.0, 2.0, 1.0); return o; }
    let hw = 0.5 * wpt * u.pixels_per_point;
    let e = hw + 1.0;
    let corner = array<vec2f, 6>(vec2f(0.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
                                 vec2f(0.0, -1.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0))[vi];
    let along = mix(-e, len + e, corner.x);
    let across = corner.y * e;
    let s = pa + d * along + n * across;
    var o: LO;
    o.pos = clip(s); o.c = col(c); o.q = vec2f(along, across); o.len_hw = vec2f(len, hw);
    o.dash = vec2f(dash * u.pixels_per_point, d0 * u.ppm);
    o.gap = gap * u.pixels_per_point;
    return o;
}
@fragment fn fs_line(i: LO) -> @location(0) vec4f {
    let len = i.len_hw.x; let hw = i.len_hw.y;
    let ext = max(max(-i.q.x, i.q.x - len), 0.0);
    let dist = length(vec2f(ext, i.q.y));
    var a = clamp(hw + 0.5 - dist, 0.0, 1.0);
    if (i.dash.x > 0.0) {
        let period = i.dash.x + i.gap;
        let t = i.dash.y + clamp(i.q.x, 0.0, len);
        if (t - floor(t / period) * period > i.dash.x) { a = 0.0; }
    }
    let k = i.c.a * a;
    if (k <= 0.0) { discard; }
    return vec4f(i.c.rgb * k, k);
}

struct MO { @builtin(position) pos: vec4f, @location(0) c: vec4f, @location(1) q: vec2f,
            @location(2) @interpolate(flat) shape_r: vec2f };
@vertex fn vs_mark(@builtin(vertex_index) vi: u32, @location(0) p: vec2f, @location(1) c: u32,
                   @location(2) size: f32, @location(3) shape: u32, @location(4) max_mercator_metres_per_point: f32) -> MO {
    var o: MO;
    let corner = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
                                 vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0))[vi];
    let r = 0.5 * size * u.pixels_per_point;
    let e = r + 1.0;
    if (u.mercator_metres_per_point > max_mercator_metres_per_point) { o.pos = vec4f(2.0, 2.0, 2.0, 1.0); return o; }
    o.pos = clip(px(p) + corner * e);
    o.c = col(c); o.q = corner * e; o.shape_r = vec2f(f32(shape), r);
    return o;
}
@fragment fn fs_mark(i: MO) -> @location(0) vec4f {
    let r = i.shape_r.y;
    var dist: f32;
    if (i.shape_r.x > 0.5) { dist = length(i.q) - r; } else { dist = max(abs(i.q.x), abs(i.q.y)) - r; }
    let a = clamp(0.5 - dist, 0.0, 1.0);
    // dark rim so markers stay readable over fills and lines
    let rim = clamp(dist + 1.5, 0.0, 1.0);
    let rgb = mix(i.c.rgb, vec3f(0.05), rim * 0.8);
    let k = i.c.a * a;
    if (k <= 0.0) { discard; }
    return vec4f(rgb * k, k);
}
"#;

struct Pipelines {
    fill: wgpu::RenderPipeline,
    /// Preview theme: whole fills sorted by depth.
    fill_depth_sorted: wgpu::RenderPipeline,
    mark_interior: wgpu::RenderPipeline,
    band: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    marker: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

impl Pipelines {
    fn new(device: &wgpu::Device, color_format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("map2d"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map2d"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<TileUniforms>() as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("map2d"), bind_group_layouts: &[Some(&bind_group_layout)], immediate_size: 0 });
        // the shaders output premultiplied colours
        let blend = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let depth_state = |compare, write| Some(wgpu::DepthStencilState {
            format: depth_format,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        });
        let once_per_pixel = wgpu::StencilFaceState { compare: wgpu::CompareFunction::Equal, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op: wgpu::StencilOperation::IncrementClamp };
        let band_depth_state = Some(wgpu::DepthStencilState {
            format: depth_format,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Equal),
            stencil: wgpu::StencilState { front: once_per_pixel, back: once_per_pixel, read_mask: 0xff, write_mask: 0xff },
            bias: Default::default(),
        });
        let no_depth_test = || depth_state(wgpu::CompareFunction::Always, false);
        let make_pipeline = |vertex_entry: &str, fragment_entry: &str, attributes: &[wgpu::VertexAttribute], stride: usize, step: wgpu::VertexStepMode, depth: Option<wgpu::DepthStencilState>, color_writes: wgpu::ColorWrites| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vertex_entry),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vertex_entry),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode: step, attributes }],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: depth,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fragment_entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: color_format, blend: Some(blend), write_mask: color_writes })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let make_plain_pipeline = |vertex_entry: &str, fragment_entry: &str, attributes: &[wgpu::VertexAttribute], stride: usize, step: wgpu::VertexStepMode| {
            make_pipeline(vertex_entry, fragment_entry, attributes, stride, step, no_depth_test(), wgpu::ColorWrites::ALL)
        };
        let area_attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32, 5 => Float32];
        let area_stride = std::mem::size_of::<AreaVertex>();
        let mark_interior = make_pipeline("vs_mark_inside", "fs_fill", &area_attributes, area_stride, wgpu::VertexStepMode::Vertex, depth_state(wgpu::CompareFunction::Less, true), wgpu::ColorWrites::empty());
        let band = make_pipeline("vs_band", "fs_fill", &area_attributes, area_stride, wgpu::VertexStepMode::Vertex, band_depth_state, wgpu::ColorWrites::ALL);
        let fill = make_plain_pipeline("vs_full", "fs_fill", &area_attributes, area_stride, wgpu::VertexStepMode::Vertex);
        // preview theme: whole fills, the nearest (higher style, then smaller area) kept whatever the tile order
        let fill_depth_sorted = make_pipeline("vs_full", "fs_fill", &area_attributes, area_stride, wgpu::VertexStepMode::Vertex, depth_state(wgpu::CompareFunction::Less, true), wgpu::ColorWrites::ALL);
        let line = make_plain_pipeline(
            "vs_line",
            "fs_line",
            &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32, 5 => Float32, 6 => Float32],
            std::mem::size_of::<LineInstance>(),
            wgpu::VertexStepMode::Instance,
        );
        let marker = make_plain_pipeline(
            "vs_mark",
            "fs_mark",
            &wgpu::vertex_attr_array![0 => Float32x2, 1 => Uint32, 2 => Float32, 3 => Uint32, 4 => Float32],
            std::mem::size_of::<MarkerInstance>(),
            wgpu::VertexStepMode::Instance,
        );
        Pipelines { fill, fill_depth_sorted, mark_interior, band, line, marker, bind_group_layout }
    }
}

/// Objects whose geometry is drawn in one tile (indices into the data set), placed by their centre.
#[derive(Default)]
struct Tile {
    ways: Vec<u32>,
    nodes: Vec<u32>,
    /// Multipolygon relations with an area style (filled, outlines come from their member ways).
    multipolygons: Vec<u32>,
    /// Extent of everything drawn by the tile, which can reach past the tile itself.
    bbox: Option<[f64; 4]>,
    gpu: Option<TileBuffers>,
}

/// GPU buffers of a tile, each with its element count.
#[derive(Clone)]
struct TileBuffers {
    fill: Option<(wgpu::Buffer, u32)>,
    line: Option<(wgpu::Buffer, u32)>,
    marker: Option<(wgpu::Buffer, u32)>,
}

/// CPU side of a tile, before upload.
struct TileGeometry {
    fill: Vec<AreaVertex>,
    line: Vec<LineInstance>,
    marker: Vec<MarkerInstance>,
    bbox: Option<[f64; 4]>,
}

/// Full-fill triangles plus band pieces: an inward rectangle per edge and a wedge per vertex (fills the gap
/// at concave corners). The pieces overlap and cross thin parts freely: the depth test clips them to the
/// area's interior and draws each pixel once. `rings[0]` is the outline, the others are holes; `triangle_indices`
/// index the rings' points one after the other. `carto_z` is the preview theme's style z (None in the JOSM
/// theme); `depth_salt` sets apart areas of about the same size.
fn area_geometry(rings: &[Vec<[f64; 2]>], triangle_indices: &[u32], color: u32, depth_salt: u64, carto_z: Option<i8>, pattern: bool, out: &mut Vec<AreaVertex>) {
    if rings.first().is_none_or(|outline| outline.len() < 3) {
        return;
    }
    let signed_area_and_perimeter = |points: &[[f64; 2]]| {
        let count = points.len();
        let (mut twice_area, mut perimeter) = (0.0, 0.0);
        for i in 0..count {
            let (p, q) = (points[i], points[(i + 1) % count]);
            twice_area += p[0] * q[1] - q[0] * p[1];
            perimeter += (q[0] - p[0]).hypot(q[1] - p[1]);
        }
        (twice_area / 2.0, perimeter)
    };
    let (mut area, mut perimeter) = (0.0, 0.0);
    for (ring_index, ring) in rings.iter().enumerate() {
        let (ring_area, ring_perimeter) = signed_area_and_perimeter(ring);
        area += if ring_index == 0 { ring_area.abs() } else { -ring_area.abs() };
        perimeter += ring_perimeter;
    }
    if perimeter <= 0.0 {
        return;
    }
    let thickness = (area.max(0.0) / perimeter) as f32;
    let depth = match carto_z {
        Some(z) => carto_depth(z, area),
        None => depth_of(area, depth_salt),
    };
    let to_f32 = |p: [f64; 2]| [p[0] as f32, p[1] as f32];
    let all_points: Vec<[f64; 2]> = rings.iter().flatten().copied().collect();
    let top = rings[0].iter().map(|p| p[1]).fold(f64::MIN, f64::max) as f32;
    let fill_kind = if pattern { 2.0 } else { 0.0 };
    out.extend(triangle_indices.iter().map(|&i| AreaVertex { position: to_f32(all_points[i as usize]), band_direction: [top, 0.0], color, thickness, kind: fill_kind, depth }));
    let band_vertex = |position: [f32; 2], band_direction: [f32; 2]| AreaVertex { position, band_direction, color, thickness, kind: 1.0, depth };
    for (ring_index, points) in rings.iter().enumerate() {
        let count = points.len();
        if count < 3 {
            continue;
        }
        // inward unit normal of each edge: interior on the left of a counter-clockwise outline, outside a hole
        let ring_area = signed_area_and_perimeter(points).0;
        let inward_sign = if (ring_area > 0.0) == (ring_index == 0) { 1.0 } else { -1.0 };
        let normals: Vec<[f32; 2]> = (0..count)
            .map(|i| {
                let (p, q) = (points[i], points[(i + 1) % count]);
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let length = dx.hypot(dy).max(1e-12);
                [(-dy / length * inward_sign) as f32, (dx / length * inward_sign) as f32]
            })
            .collect();
        for i in 0..count {
            let j = (i + 1) % count;
            let (a, b, normal) = (to_f32(points[i]), to_f32(points[j]), normals[i]);
            out.extend([band_vertex(a, [0.0; 2]), band_vertex(b, [0.0; 2]), band_vertex(b, normal), band_vertex(a, [0.0; 2]), band_vertex(b, normal), band_vertex(a, normal)]);
            // wedge at vertex j between this edge's normal and the next one's
            let next_normal = normals[j];
            let (sum_x, sum_y) = (normal[0] + next_normal[0], normal[1] + next_normal[1]);
            let sum_length = (sum_x * sum_x + sum_y * sum_y).sqrt();
            if sum_length > 1e-3 {
                let bisector = [sum_x / sum_length, sum_y / sum_length];
                out.extend([band_vertex(b, [0.0; 2]), band_vertex(b, normal), band_vertex(b, bisector), band_vertex(b, [0.0; 2]), band_vertex(b, bisector), band_vertex(b, next_normal)]);
            }
        }
    }
}

/// Depth id of an area's interior mark and band: smaller areas are nearer and the mark keeps the nearest,
/// so an area inside another keeps its band whatever order tiles and areas are drawn in. A few bits of
/// the object's index set apart areas of about the same size.
fn depth_of(area: f64, salt: u64) -> f32 {
    let size_fraction = (area.max(1.0).log2() / 48.0).clamp(0.0, 1.0);
    let id = ((size_fraction * (1u32 << 17) as f64) as u32) * 4 + (salt % 4) as u32;
    0.25 + id as f32 * DEPTH_ID_STEP
}

/// Preview theme depth of a fill: a higher style z is nearer, then a smaller area.
fn carto_depth(z: i8, area: f64) -> f32 {
    let size_fraction = (area.max(1.0).log2() / 48.0).clamp(0.0, 1.0) as f32;
    0.75 - (z as f32 + 128.0) / 256.0 * 0.5 + size_fraction * (0.5 / 256.0) * 0.99
}

/// Bounding box of a relation's member ways.
fn relation_bbox(dataset: &DataSet, relation: u32) -> Option<[f64; 4]> {
    dataset.relations[relation as usize]
        .members
        .iter()
        .filter(|member| member.kind == osm::Kind::Way)
        .filter_map(|member| match dataset.by_id(osm::Kind::Way, member.id) {
            Some(Primitive::Way(way)) => dataset.way_bbox(way),
            _ => None,
        })
        .reduce(osm::union)
}

fn is_filled_multipolygon(dataset: &DataSet, relation: u32) -> bool {
    let rel = &dataset.relations[relation as usize];
    !rel.meta.deleted && dataset.tag(Primitive::Relation(relation), "type") == Some("multipolygon") && style::multipolygon_fill(dataset, &rel.tags).is_some()
}

/// Greyed-out objects (filters) drawn grey, without casing.
fn filtered_style(dataset: &DataSet, prim: Primitive, mut way_style: style::WayStyle) -> style::WayStyle {
    if crate::filters::visibility(dataset, prim) == crate::filters::Visibility::Greyed {
        way_style.color = crate::filters::greyed(way_style.color);
        way_style.fill = way_style.fill.map(crate::filters::greyed);
        way_style.casing = 0;
    }
    way_style
}

fn tessellate(dataset: &DataSet, key: TileKey, tile: &Tile) -> TileGeometry {
    let origin = tile_origin(key);
    let tile_relative = |p: [f64; 2]| [(p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32];
    let mut geometry = TileGeometry { fill: Vec::new(), line: Vec::new(), marker: Vec::new(), bbox: None };
    // ways, and multipolygons (marked with the high bit), in draw order
    const RELATION_BIT: u32 = 1 << 31;
    let mut styled: Vec<(style::WayStyle, u32)> = tile.ways.iter().map(|&way| (filtered_style(dataset, Primitive::Way(way), way_style(dataset, &dataset.ways[way as usize])), way)).collect();
    styled.extend(tile.multipolygons.iter().filter_map(|&relation| {
        style::multipolygon_fill(dataset, &dataset.relations[relation as usize].tags).map(|way_style| (filtered_style(dataset, Primitive::Relation(relation), way_style), relation | RELATION_BIT))
    }));
    // same z: larger areas first, so smaller ones lie on top (as openstreetmap-carto orders by way_area)
    let bbox_area = |item: u32| -> f64 {
        let bbox = if item & RELATION_BIT != 0 { relation_bbox(dataset, item & !RELATION_BIT) } else { dataset.way_bbox(item) };
        bbox.map_or(0.0, |b| (b[2] - b[0]) * (b[3] - b[1]))
    };
    let mut sort_keyed: Vec<(i8, f64, style::WayStyle, u32)> = styled.into_iter().map(|(way_style, item)| (way_style.z, if way_style.fill.is_some() { -bbox_area(item) } else { 0.0 }, way_style, item)).collect();
    sort_keyed.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let draw_order: Vec<(style::WayStyle, u32)> = sort_keyed.into_iter().map(|(_, _, way_style, item)| (way_style, item)).collect();
    // (way, width, colour, dash)
    let mut casings: Vec<(u32, f32, u32, f32)> = Vec::new();
    let carto_theme = style::theme() == style::Theme::Carto;
    let carto_z = |way_style: &style::WayStyle| carto_theme.then_some(way_style.z);
    let mut earcut = earcut::Earcut::<f64>::new();
    let mut triangle_indices: Vec<u32> = Vec::new();
    for (way_style, item) in &draw_order {
        if item & RELATION_BIT != 0 {
            let relation = item & !RELATION_BIT;
            if let Some(bbox) = relation_bbox(dataset, relation) {
                extend_bbox(&mut geometry.bbox, bbox);
            }
            let ring_points = |ring: &[u32]| -> Vec<[f64; 2]> { ring.iter().map(|&node| dataset.nodes[node as usize].pos).map(|p| [p[0] - origin[0], p[1] - origin[1]]).collect() };
            let rings: Vec<(Vec<[f64; 2]>, bool)> = osm::multipolygon_rings(dataset, relation).iter().map(|(ring, is_outer)| (ring_points(ring), *is_outer)).collect();
            for (outer, _) in rings.iter().filter(|(_, is_outer)| *is_outer) {
                let mut outer_and_holes = vec![outer.clone()];
                outer_and_holes.extend(rings.iter().filter(|(ring, is_outer)| !is_outer && osm::point_in_ring(ring[0], outer)).map(|(ring, _)| ring.clone()));
                let mut hole_starts = Vec::new();
                let mut next_start = 0;
                for ring in &outer_and_holes[..outer_and_holes.len() - 1] {
                    next_start += ring.len() as u32;
                    hole_starts.push(next_start);
                }
                earcut.earcut(outer_and_holes.iter().flatten().copied(), &hole_starts, &mut triangle_indices);
                area_geometry(&outer_and_holes, &triangle_indices, way_style.fill.unwrap(), relation as u64, carto_z(way_style), way_style.pattern, &mut geometry.fill);
            }
            continue;
        }
        let way_index = *item;
        let way = &dataset.ways[way_index as usize];
        if let Some(bbox) = dataset.way_bbox(way_index) {
            extend_bbox(&mut geometry.bbox, bbox);
        }
        if let (Some(fill), true) = (way_style.fill, way.is_closed()) {
            let outline: Vec<[f64; 2]> = way.nodes[..way.nodes.len() - 1]
                .iter()
                .map(|&node| {
                    let p = dataset.nodes[node as usize].pos;
                    [p[0] - origin[0], p[1] - origin[1]]
                })
                .collect();
            earcut.earcut(outline.iter().copied(), &[] as &[u32], &mut triangle_indices);
            area_geometry(&[outline], &triangle_indices, fill, way_index as u64, carto_z(way_style), way_style.pattern, &mut geometry.fill);
        }
        if way_style.casing != 0 {
            casings.push((way_index, way_style.casing_width, way_style.casing, way_style.casing_dash));
        }
        if way_style.color >> 24 == 0 {
            continue;
        }
        let mut distance_along = 0.0f64;
        for segment in way.nodes.windows(2) {
            let (a, b) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
            let gap = if way_style.gap > 0.0 { way_style.gap } else { way_style.dash };
            geometry.line.push(LineInstance { start: tile_relative(a), end: tile_relative(b), color: way_style.color, width: way_style.width, dash: way_style.dash, dash_offset: distance_along as f32, gap });
            distance_along += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
    }
    // casings go under every line of the tile (inserted before them)
    let mut casing_lines: Vec<LineInstance> = Vec::new();
    for (way_index, width, color, dash) in casings {
        let mut distance_along = 0.0f64;
        for segment in dataset.ways[way_index as usize].nodes.windows(2) {
            let (a, b) = (dataset.nodes[segment[0] as usize].pos, dataset.nodes[segment[1] as usize].pos);
            casing_lines.push(LineInstance { start: tile_relative(a), end: tile_relative(b), color, width, dash, dash_offset: distance_along as f32, gap: dash / 2.0 });
            distance_along += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
    }
    if !casing_lines.is_empty() {
        casing_lines.append(&mut geometry.line);
        geometry.line = casing_lines;
    }
    for &node_index in &tile.nodes {
        let node = &dataset.nodes[node_index as usize];
        let mut node_style = node_style(node, dataset.node_use(node_index));
        if crate::filters::visibility(dataset, Primitive::Node(node_index)) == crate::filters::Visibility::Greyed {
            node_style.color = crate::filters::greyed(node_style.color);
        }
        extend_bbox(&mut geometry.bbox, [node.pos[0], node.pos[1], node.pos[0], node.pos[1]]);
        geometry.marker.push(MarkerInstance { position: tile_relative(node.pos), color: node_style.color, size: node_style.size, shape: node_style.shape as u32, max_metres_per_point: node_style.max_mercator_metres_per_point });
    }
    // tagged and junction nodes on top
    geometry.marker.sort_by(|a, b| a.max_metres_per_point.total_cmp(&b.max_metres_per_point));
    geometry
}

fn extend_bbox(bbox: &mut Option<[f64; 4]>, added: [f64; 4]) {
    *bbox = Some(bbox.map_or(added, |current| osm::union(current, added)));
}

/// GPU cache of one data layer.
#[derive(Default)]
pub struct LayerGpu {
    tiles: AHashMap<TileKey, Tile>,
    tile_of_prim: AHashMap<Primitive, TileKey>,
    /// Member way id → multipolygons drawn from it, so editing the way redraws their fill.
    multipolygons_of_way: AHashMap<i64, Vec<u32>>,
    /// `DataSet::generation`, theme, wireframe and filters the tiles were built for; another value means rebuild
    /// everything.
    built_for: Option<(u64, style::Theme, bool, u64)>,
}

impl LayerGpu {
    /// Moves `prim` to the tile of its current position (or drops it), marking the tiles involved dirty.
    fn place(&mut self, dataset: &DataSet, prim: Primitive, dirty_tiles: &mut AHashSet<TileKey>) {
        if let Some(previous_key) = self.tile_of_prim.remove(&prim) {
            dirty_tiles.insert(previous_key);
            if let Some(tile) = self.tiles.get_mut(&previous_key) {
                match prim {
                    Primitive::Node(node) => tile.nodes.retain(|&other| other != node),
                    Primitive::Way(way) => tile.ways.retain(|&other| other != way),
                    Primitive::Relation(relation) => tile.multipolygons.retain(|&other| other != relation),
                }
            }
        }
        if !dataset.is_live(prim) || crate::filters::visibility(dataset, prim) == crate::filters::Visibility::Hidden {
            return;
        }
        let bbox_centre_key = |b: [f64; 4]| tile_key_of([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0]);
        let key = match prim {
            Primitive::Node(node) => tile_key_of(dataset.nodes[node as usize].pos),
            Primitive::Way(way) => match dataset.way_bbox(way) {
                Some(bbox) => bbox_centre_key(bbox),
                None => return,
            },
            Primitive::Relation(relation) if is_filled_multipolygon(dataset, relation) => match relation_bbox(dataset, relation) {
                Some(bbox) => {
                    for member in dataset.relations[relation as usize].members.iter().filter(|member| member.kind == osm::Kind::Way) {
                        let relations = self.multipolygons_of_way.entry(member.id).or_default();
                        if !relations.contains(&relation) {
                            relations.push(relation);
                        }
                    }
                    bbox_centre_key(bbox)
                }
                None => return,
            },
            Primitive::Relation(_) => return,
        };
        let tile = self.tiles.entry(key).or_default();
        match prim {
            Primitive::Node(node) => tile.nodes.push(node),
            Primitive::Way(way) => tile.ways.push(way),
            Primitive::Relation(relation) => tile.multipolygons.push(relation),
        }
        self.tile_of_prim.insert(prim, key);
        dirty_tiles.insert(key);
    }

    /// Brings the GPU tiles up to date with the data set. Returns the number of tiles rebuilt.
    pub fn sync(&mut self, dataset: &mut DataSet, device: &wgpu::Device) -> usize {
        let mut dirty_tiles = AHashSet::new();
        let built_for = Some((dataset.generation, style::theme(), style::wireframe(), crate::filters::version()));
        if self.built_for != built_for {
            self.built_for = built_for;
            dataset.take_dirty();
            self.tiles.clear();
            self.tile_of_prim.clear();
            self.multipolygons_of_way.clear();
            let prims: Vec<Primitive> = dataset.live_prims().collect();
            for prim in prims {
                self.place(dataset, prim, &mut dirty_tiles);
            }
        } else {
            let changed = dataset.take_dirty();
            if changed.is_empty() {
                return 0;
            }
            let mut affected_multipolygons: Vec<u32> = Vec::new();
            for prim in changed {
                if let Primitive::Way(way) = prim {
                    affected_multipolygons.extend(self.multipolygons_of_way.get(&dataset.ways[way as usize].meta.id).into_iter().flatten());
                }
                self.place(dataset, prim, &mut dirty_tiles);
            }
            affected_multipolygons.sort_unstable();
            affected_multipolygons.dedup();
            for relation in affected_multipolygons {
                self.place(dataset, Primitive::Relation(relation), &mut dirty_tiles);
            }
        }
        let dataset: &DataSet = dataset;
        let keys: Vec<TileKey> = dirty_tiles.into_iter().filter(|key| self.tiles.contains_key(key)).collect();
        let tiles = &self.tiles;
        let geometries: Vec<(TileKey, TileGeometry)> = keys.par_iter().map(|&key| (key, tessellate(dataset, key, &tiles[&key]))).collect();
        let rebuilt_count = geometries.len();
        for (key, geometry) in geometries {
            let tile = self.tiles.get_mut(&key).unwrap();
            if tile.ways.is_empty() && tile.nodes.is_empty() && tile.multipolygons.is_empty() {
                self.tiles.remove(&key);
                continue;
            }
            let upload = |data: &[u8], count: usize| {
                (count > 0).then(|| (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: data, usage: wgpu::BufferUsages::VERTEX }), count as u32))
            };
            tile.bbox = geometry.bbox;
            tile.gpu = Some(TileBuffers {
                fill: upload(bytemuck::cast_slice(&geometry.fill), geometry.fill.len()),
                line: upload(bytemuck::cast_slice(&geometry.line), geometry.line.len()),
                marker: upload(bytemuck::cast_slice(&geometry.marker), geometry.marker.len()),
            });
        }
        rebuilt_count
    }
}

/// CPU side of a full layer build (for `--bench`): (tiles, line segments).
pub fn bench_tessellate(dataset: &mut DataSet) -> (usize, usize) {
    let mut layer_gpu = LayerGpu::default();
    let mut dirty_tiles = AHashSet::new();
    dataset.take_dirty();
    let prims: Vec<Primitive> = dataset.live_prims().collect();
    for prim in prims {
        layer_gpu.place(dataset, prim, &mut dirty_tiles);
    }
    let dataset: &DataSet = dataset;
    let keys: Vec<TileKey> = dirty_tiles.into_iter().collect();
    let segment_count: usize = keys.par_iter().map(|key| tessellate(dataset, *key, &layer_gpu.tiles[key]).line.len()).sum();
    (keys.len(), segment_count)
}

struct TileDraw {
    uniform_offset: u32,
    buffers: TileBuffers,
}

/// Renderer shared by all layers: pipelines plus the per-frame uniform ring.
pub struct Map2d {
    pipelines: Arc<Pipelines>,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Number of tile uniform slots in `uniform_buffer`.
    uniform_capacity: u64,
}

impl Map2d {
    pub fn new(render_state: &egui_wgpu::RenderState) -> Self {
        let pipelines = Arc::new(Pipelines::new(&render_state.device, render_state.target_format, DEPTH_FORMAT));
        let (uniform_buffer, bind_group) = Self::allocate_uniforms(&render_state.device, &pipelines, 256);
        Map2d { pipelines, uniform_buffer, bind_group, uniform_capacity: 256 }
    }

    fn allocate_uniforms(device: &wgpu::Device, pipelines: &Pipelines, capacity: u64) -> (wgpu::Buffer, wgpu::BindGroup) {
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("map2d uniforms"),
            size: capacity * UNIFORM_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipelines.bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniform_buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(std::mem::size_of::<TileUniforms>() as u64),
                }),
            }],
        });
        (uniform_buffer, bind_group)
    }

    /// Builds this frame's paint callback for the visible tiles of `layers` (drawn in order, with an alpha each).
    pub fn frame(&mut self, render_state: &egui_wgpu::RenderState, view: &View, layers: &[(&LayerGpu, f32)]) -> egui::PaintCallback {
        let visible_bbox = view.visible();
        let pixels_per_metre = (view.pixels_per_point as f64 / view.mercator_metres_per_point()) as f32;
        // preview theme widths for this zoom (between two whole levels: interpolated between their widths)
        let mut widths = [[0f32; 4]; 16];
        let zoom = view.zoom_step as f32 / crate::view::STEPS_PER_LEVEL as f32;
        let (lower_level, fraction) = (zoom.floor().clamp(0.0, 20.0) as usize, zoom.fract());
        for (i, row) in crate::carto_style::WIDTHS.iter().enumerate().take(64) {
            widths[i / 4][i % 4] = row[lower_level] * (1.0 - fraction) + row[(lower_level + 1).min(20)] * fraction;
        }
        let carto_theme = style::theme() == style::Theme::Carto;
        let mut uniform_bytes: Vec<u8> = Vec::new();
        let mut draws = Vec::new();
        for (layer_gpu, alpha) in layers {
            for (key, tile) in &layer_gpu.tiles {
                let (Some(bbox), Some(buffers)) = (tile.bbox, &tile.gpu) else { continue };
                if bbox[2] < visible_bbox[0] || bbox[0] > visible_bbox[2] || bbox[3] < visible_bbox[1] || bbox[1] > visible_bbox[3] {
                    continue;
                }
                let origin = tile_origin(*key);
                let uniforms = TileUniforms {
                    tile_offset: [(origin[0] - view.center[0]) as f32, (origin[1] - view.center[1]) as f32],
                    pixels_per_metre,
                    metres_per_point: view.mercator_metres_per_point() as f32,
                    half_viewport: [view.rect.width() * view.pixels_per_point / 2.0, view.rect.height() * view.pixels_per_point / 2.0],
                    pixels_per_point: view.pixels_per_point,
                    alpha: *alpha,
                    // the preview theme fills every area completely
                    band_pixels: if carto_theme { 1e30 } else { PARTIAL_FILL_BAND_POINTS * view.pixels_per_point },
                    _padding: [0.0; 3],
                    widths,
                };
                let uniform_offset = uniform_bytes.len() as u32;
                uniform_bytes.extend_from_slice(bytemuck::bytes_of(&uniforms));
                uniform_bytes.resize(uniform_bytes.len() + UNIFORM_STRIDE as usize - std::mem::size_of::<TileUniforms>(), 0);
                draws.push(TileDraw { uniform_offset, buffers: buffers.clone() });
            }
        }
        let needed_slots = (draws.len() as u64).max(1);
        if needed_slots > self.uniform_capacity {
            self.uniform_capacity = needed_slots.next_power_of_two();
            (self.uniform_buffer, self.bind_group) = Self::allocate_uniforms(&render_state.device, &self.pipelines, self.uniform_capacity);
        }
        if !uniform_bytes.is_empty() {
            render_state.queue.write_buffer(&self.uniform_buffer, 0, &uniform_bytes);
        }
        let draw_markers = view.mercator_metres_per_point() < 4.0;
        egui_wgpu::Callback::new_paint_callback(view.rect, MapCallback { pipelines: self.pipelines.clone(), bind_group: self.bind_group.clone(), draws, draw_markers, carto_theme })
    }
}

struct MapCallback {
    pipelines: Arc<Pipelines>,
    bind_group: wgpu::BindGroup,
    draws: Vec<TileDraw>,
    draw_markers: bool,
    carto_theme: bool,
}

impl egui_wgpu::CallbackTrait for MapCallback {
    fn paint(&self, _info: egui::PaintCallbackInfo, render_pass: &mut wgpu::RenderPass<'static>, _resources: &egui_wgpu::CallbackResources) {
        // per tile: thin areas filled, then thick ones marked in depth, then their bands clipped to the mark
        for draw in &self.draws {
            if let Some((buffer, vertex_count)) = &draw.buffers.fill {
                render_pass.set_bind_group(0, &self.bind_group, &[draw.uniform_offset]);
                render_pass.set_vertex_buffer(0, buffer.slice(..));
                let passes = if self.carto_theme { &[&self.pipelines.fill_depth_sorted][..] } else { &[&self.pipelines.fill, &self.pipelines.mark_interior, &self.pipelines.band][..] };
                for pipeline in passes {
                    render_pass.set_pipeline(pipeline);
                    render_pass.draw(0..*vertex_count, 0..1);
                }
            }
        }
        render_pass.set_pipeline(&self.pipelines.line);
        for draw in &self.draws {
            if let Some((buffer, instance_count)) = &draw.buffers.line {
                render_pass.set_bind_group(0, &self.bind_group, &[draw.uniform_offset]);
                render_pass.set_vertex_buffer(0, buffer.slice(..));
                render_pass.draw(0..6, 0..*instance_count);
            }
        }
        if self.draw_markers {
            render_pass.set_pipeline(&self.pipelines.marker);
            for draw in &self.draws {
                if let Some((buffer, instance_count)) = &draw.buffers.marker {
                    render_pass.set_bind_group(0, &self.bind_group, &[draw.uniform_offset]);
                    render_pass.set_vertex_buffer(0, buffer.slice(..));
                    render_pass.draw(0..6, 0..*instance_count);
                }
            }
        }
    }
}
