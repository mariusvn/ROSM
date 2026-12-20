//! 2D map renderer on wgpu. Data is cut into square Mercator tiles; each tile owns its GPU buffers
//! (area triangles, line segments as instanced quads, node markers) with positions relative to the tile
//! origin, so f32 stays precise at any zoom. An edit only re-tessellates the tiles it touches.

use crate::style::{self, node_style, way_style};
use crate::view::View;
use ahash::{AHashMap, AHashSet};
use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;
use osm::{DataSet, Prim};
use rayon::prelude::*;
use std::sync::Arc;
use wgpu::util::DeviceExt;

pub const TILE: f64 = 1024.0;
type Key = (i32, i32);

fn key_of(p: [f64; 2]) -> Key {
    ((p[0] / TILE).floor() as i32, (p[1] / TILE).floor() as i32)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FillV {
    p: [f32; 2],
    /// Inward offset direction of a band vertex (zero on the outline and for fill triangles).
    m: [f32; 2],
    c: u32,
    /// Polygon area / perimeter in Mercator metres: how thick the area is.
    r: f32,
    /// 0 = full-fill triangle, 1 = band triangle.
    kind: f32,
    /// Depth of this area inside its tile: the band is clipped to the pixels its own interior marked.
    z: f32,
}

/// Depth ids (`depth_of`): each thick area marks its interior with its own id, the smallest area keeping
/// the pixel, and its band passes the depth test only where the stored id is its own. The stencil then lets
/// each pixel be banded once, so overlapping band pieces never blend twice.
const Z_STEP: f32 = 1.0 / (1 << 20) as f32;
/// Format of the depth/stencil buffer eframe is asked for (main.rs: depth 24, stencil 8).
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// Width of JOSM-style partial fill, in points: the band along the inside of an area's outline.
/// When the area is too thin on screen for the band, it is filled completely instead.
pub const BAND_PT: f32 = 22.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineI {
    a: [f32; 2],
    b: [f32; 2],
    c: u32,
    w: f32,
    dash: f32,
    d0: f32,
    gap: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MarkI {
    p: [f32; 2],
    c: u32,
    size: f32,
    shape: u32,
    max_mpp: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    off: [f32; 2],
    /// Physical pixels per Mercator metre.
    ppm: f32,
    /// Mercator metres per point (marker visibility).
    mpp: f32,
    half: [f32; 2],
    ppp: f32,
    alpha: f32,
    /// Partial-fill band width in physical pixels.
    band: f32,
    _pad: [f32; 3],
    /// Preview theme line widths at the current zoom, in points (rows of carto_style::WIDTHS).
    widths: [[f32; 4]; 16],
}

const USTRIDE: u64 = 512;

const SHADER: &str = r#"
struct U { off: vec2f, ppm: f32, mpp: f32, half: vec2f, ppp: f32, alpha: f32, band: f32, p0: f32, p1: f32, p2: f32, widths: array<vec4f, 16> };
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
        let k = i.wy / u.ppp + 3.0;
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
    let hw = 0.5 * wpt * u.ppp;
    let e = hw + 1.0;
    let corner = array<vec2f, 6>(vec2f(0.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
                                 vec2f(0.0, -1.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0))[vi];
    let along = mix(-e, len + e, corner.x);
    let across = corner.y * e;
    let s = pa + d * along + n * across;
    var o: LO;
    o.pos = clip(s); o.c = col(c); o.q = vec2f(along, across); o.len_hw = vec2f(len, hw);
    o.dash = vec2f(dash * u.ppp, d0 * u.ppm);
    o.gap = gap * u.ppp;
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
                   @location(2) size: f32, @location(3) shape: u32, @location(4) max_mpp: f32) -> MO {
    var o: MO;
    let corner = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
                                 vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0))[vi];
    let r = 0.5 * size * u.ppp;
    let e = r + 1.0;
    if (u.mpp > max_mpp) { o.pos = vec4f(2.0, 2.0, 2.0, 1.0); return o; }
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

pub struct Pipes {
    fill: wgpu::RenderPipeline,
    fill_z: wgpu::RenderPipeline,
    inside: wgpu::RenderPipeline,
    band: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    mark: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
}

impl Pipes {
    pub fn new(dev: &wgpu::Device, format: wgpu::TextureFormat, depth: wgpu::TextureFormat) -> Self {
        let module = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("map2d"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map2d"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<Uniform>() as u64),
                },
                count: None,
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("map2d"), bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        // premultiplied alpha
        let blend = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let ds = |compare, write| Some(wgpu::DepthStencilState {
            format: depth,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        });
        let once = wgpu::StencilFaceState { compare: wgpu::CompareFunction::Equal, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op: wgpu::StencilOperation::IncrementClamp };
        let band_ds = Some(wgpu::DepthStencilState {
            format: depth,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Equal),
            stencil: wgpu::StencilState { front: once, back: once, read_mask: 0xff, write_mask: 0xff },
            bias: Default::default(),
        });
        let plain = || ds(wgpu::CompareFunction::Always, false);
        let mkd = |vs: &str, fs: &str, attrs: &[wgpu::VertexAttribute], stride: usize, step: wgpu::VertexStepMode, depth: Option<wgpu::DepthStencilState>, colors: wgpu::ColorWrites| {
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode: step, attributes: attrs }],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: depth,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(blend), write_mask: colors })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let mk = |vs: &str, fs: &str, attrs: &[wgpu::VertexAttribute], stride: usize, step: wgpu::VertexStepMode| {
            mkd(vs, fs, attrs, stride, step, plain(), wgpu::ColorWrites::ALL)
        };
        let area_attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32, 5 => Float32];
        let fv = std::mem::size_of::<FillV>();
        let inside = mkd("vs_mark_inside", "fs_fill", &area_attrs, fv, wgpu::VertexStepMode::Vertex, ds(wgpu::CompareFunction::Less, true), wgpu::ColorWrites::empty());
        let band = mkd("vs_band", "fs_fill", &area_attrs, fv, wgpu::VertexStepMode::Vertex, band_ds, wgpu::ColorWrites::ALL);
        let fill = mk("vs_full", "fs_fill", &area_attrs, fv, wgpu::VertexStepMode::Vertex);
        // preview theme: whole fills, the nearest (higher style, then smaller area) kept whatever the tile order
        let fill_z = mkd("vs_full", "fs_fill", &area_attrs, fv, wgpu::VertexStepMode::Vertex, ds(wgpu::CompareFunction::Less, true), wgpu::ColorWrites::ALL);
        let line = mk(
            "vs_line",
            "fs_line",
            &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32, 5 => Float32, 6 => Float32],
            std::mem::size_of::<LineI>(),
            wgpu::VertexStepMode::Instance,
        );
        let mark = mk(
            "vs_mark",
            "fs_mark",
            &wgpu::vertex_attr_array![0 => Float32x2, 1 => Uint32, 2 => Float32, 3 => Uint32, 4 => Float32],
            std::mem::size_of::<MarkI>(),
            wgpu::VertexStepMode::Instance,
        );
        Pipes { fill, fill_z, inside, band, line, mark, bgl }
    }
}

#[derive(Default)]
struct Tile {
    ways: Vec<u32>,
    nodes: Vec<u32>,
    /// Multipolygon relations with an area style (filled, outlines come from their member ways).
    rels: Vec<u32>,
    bbox: Option<[f64; 4]>,
    gpu: Option<TileGpu>,
}

#[derive(Clone)]
struct TileGpu {
    fill: Option<(wgpu::Buffer, u32)>,
    line: Option<(wgpu::Buffer, u32)>,
    mark: Option<(wgpu::Buffer, u32)>,
}

struct Cpu {
    fill: Vec<FillV>,
    line: Vec<LineI>,
    mark: Vec<MarkI>,
    bbox: Option<[f64; 4]>,
}

fn origin(k: Key) -> [f64; 2] {
    [k.0 as f64 * TILE, k.1 as f64 * TILE]
}

/// Full-fill triangles plus band pieces: an inward rectangle per edge and a wedge per vertex (fills the gap
/// at concave corners). The pieces overlap and cross thin parts freely: the depth test clips them to the
/// area's interior and draws each pixel once. `rings[0]` is the outline, the others are holes; `tris` index
/// the rings' points one after the other.
fn area_geometry(rings: &[Vec<[f64; 2]>], tris: &[u32], color: u32, salt: u64, prio: Option<i8>, pattern: bool, out: &mut Vec<FillV>) {
    if rings.first().is_none_or(|r| r.len() < 3) {
        return;
    }
    let signed = |pts: &[[f64; 2]]| {
        let n = pts.len();
        let (mut a2, mut per) = (0.0, 0.0);
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            a2 += p[0] * q[1] - q[0] * p[1];
            per += (q[0] - p[0]).hypot(q[1] - p[1]);
        }
        (a2 / 2.0, per)
    };
    let (mut area, mut per) = (0.0, 0.0);
    for (k, ring) in rings.iter().enumerate() {
        let (a, p) = signed(ring);
        area += if k == 0 { a.abs() } else { -a.abs() };
        per += p;
    }
    if per <= 0.0 {
        return;
    }
    let r = (area.max(0.0) / per) as f32;
    let z = match prio {
        Some(p) => carto_depth(p, area),
        None => depth_of(area, salt),
    };
    let f = |p: [f64; 2]| [p[0] as f32, p[1] as f32];
    let all: Vec<[f64; 2]> = rings.iter().flatten().copied().collect();
    let top = rings[0].iter().map(|p| p[1]).fold(f64::MIN, f64::max) as f32;
    out.extend(tris.iter().map(|&i| FillV { p: f(all[i as usize]), m: [top, 0.0], c: color, r, kind: if pattern { 2.0 } else { 0.0 }, z }));
    let v = |p: [f32; 2], m: [f32; 2]| FillV { p, m, c: color, r, kind: 1.0, z };
    for (k, pts) in rings.iter().enumerate() {
        let n = pts.len();
        if n < 3 {
            continue;
        }
        // inward unit normal of each edge: interior on the left of a counter-clockwise outline, outside a hole
        let a = signed(pts).0;
        let s = if (a > 0.0) == (k == 0) { 1.0 } else { -1.0 };
        let normals: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let (p, q) = (pts[i], pts[(i + 1) % n]);
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let l = dx.hypot(dy).max(1e-12);
                [(-dy / l * s) as f32, (dx / l * s) as f32]
            })
            .collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b, nm) = (f(pts[i]), f(pts[j]), normals[i]);
            out.extend([v(a, [0.0; 2]), v(b, [0.0; 2]), v(b, nm), v(a, [0.0; 2]), v(b, nm), v(a, nm)]);
            // wedge at vertex j between this edge's normal and the next one's
            let nn = normals[j];
            let (bx, by) = (nm[0] + nn[0], nm[1] + nn[1]);
            let bl = (bx * bx + by * by).sqrt();
            if bl > 1e-3 {
                let bis = [bx / bl, by / bl];
                out.extend([v(b, [0.0; 2]), v(b, nm), v(b, bis), v(b, [0.0; 2]), v(b, bis), v(b, nn)]);
            }
        }
    }
}

/// Depth id of an area's interior mark and band: smaller areas are nearer and the mark keeps the nearest,
/// so an area inside another keeps its band whatever order tiles and areas are drawn in. A few bits of
/// the object's index set apart areas of about the same size.
fn depth_of(area: f64, salt: u64) -> f32 {
    let t = (area.max(1.0).log2() / 48.0).clamp(0.0, 1.0);
    let id = ((t * (1u32 << 17) as f64) as u32) * 4 + (salt % 4) as u32;
    0.25 + id as f32 * Z_STEP
}

/// Preview theme depth of a fill: a higher style z is nearer, then a smaller area.
fn carto_depth(z: i8, area: f64) -> f32 {
    let t = (area.max(1.0).log2() / 48.0).clamp(0.0, 1.0) as f32;
    0.75 - (z as f32 + 128.0) / 256.0 * 0.5 + t * (0.5 / 256.0) * 0.99
}

/// Bounding box of a relation's member ways.
pub fn rel_bbox(ds: &DataSet, r: u32) -> Option<[f64; 4]> {
    ds.rels[r as usize].members.iter().filter(|m| m.kind == osm::Kind::Way).filter_map(|m| match ds.by_id(osm::Kind::Way, m.id) { Some(Prim::Way(w)) => ds.way_bbox(w), _ => None }).reduce(osm::union)
}

fn is_area_mp(ds: &DataSet, r: u32) -> bool {
    let rel = &ds.rels[r as usize];
    !rel.meta.deleted && ds.tag(Prim::Rel(r), "type") == Some("multipolygon") && style::multipolygon_fill(ds, &rel.tags).is_some()
}

fn tessellate(ds: &DataSet, k: Key, t: &Tile) -> Cpu {
    let o = origin(k);
    let rel = |p: [f64; 2]| [(p[0] - o[0]) as f32, (p[1] - o[1]) as f32];
    let mut c = Cpu { fill: Vec::new(), line: Vec::new(), mark: Vec::new(), bbox: None };
    // ways, and multipolygons (marked with the high bit), in draw order
    const REL: u32 = 1 << 31;
    let mut ways: Vec<(style::WayStyle, u32)> = t.ways.iter().map(|&w| (way_style(ds, &ds.ways[w as usize]), w)).collect();
    ways.extend(t.rels.iter().filter_map(|&r| style::multipolygon_fill(ds, &ds.rels[r as usize].tags).map(|st| (st, r | REL))));
    // same z: larger areas first, so smaller ones lie on top (as openstreetmap-carto orders by way_area)
    let size = |w: u32| -> f64 {
        let b = if w & REL != 0 { rel_bbox(ds, w & !REL) } else { ds.way_bbox(w) };
        b.map_or(0.0, |b| (b[2] - b[0]) * (b[3] - b[1]))
    };
    let mut keyed: Vec<(i8, f64, style::WayStyle, u32)> = ways.into_iter().map(|(st, w)| (st.z, if st.fill.is_some() { -size(w) } else { 0.0 }, st, w)).collect();
    keyed.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let ways: Vec<(style::WayStyle, u32)> = keyed.into_iter().map(|x| (x.2, x.3)).collect();
    let mut casings: Vec<(u32, f32, u32, f32)> = Vec::new();
    let carto = style::theme() == style::Theme::Carto;
    let prio = |st: &style::WayStyle| carto.then_some(st.z);
    let mut ear = earcut::Earcut::<f64>::new();
    let mut tris: Vec<u32> = Vec::new();
    for (st, w) in &ways {
        if w & REL != 0 {
            let r = w & !REL;
            if let Some(b) = rel_bbox(ds, r) {
                c.bbox = Some(c.bbox.map_or(b, |x| osm::union(x, b)));
            }
            let pts = |ring: &[u32]| -> Vec<[f64; 2]> { ring.iter().map(|&n| ds.nodes[n as usize].pos).map(|p| [p[0] - o[0], p[1] - o[1]]).collect() };
            let rings: Vec<(Vec<[f64; 2]>, bool)> = osm::mp_rings(ds, r).iter().map(|(ring, outer)| (pts(ring), *outer)).collect();
            for (outer, _) in rings.iter().filter(|x| x.1) {
                let mut group = vec![outer.clone()];
                group.extend(rings.iter().filter(|x| !x.1 && osm::point_in_ring(x.0[0], outer)).map(|x| x.0.clone()));
                let mut holes = Vec::new();
                let mut at = 0;
                for g in &group[..group.len() - 1] {
                    at += g.len() as u32;
                    holes.push(at);
                }
                ear.earcut(group.iter().flatten().copied(), &holes, &mut tris);
                area_geometry(&group, &tris, st.fill.unwrap(), r as u64, prio(st), st.pattern, &mut c.fill);
            }
            continue;
        }
        let way = &ds.ways[*w as usize];
        if let Some(b) = ds.way_bbox(*w) {
            c.bbox = Some(c.bbox.map_or(b, |x| osm::union(x, b)));
        }
        if let (Some(fill), true) = (st.fill, way.is_closed()) {
            let pts: Vec<[f64; 2]> = way.nodes[..way.nodes.len() - 1].iter().map(|&n| {
                let p = ds.nodes[n as usize].pos;
                [p[0] - o[0], p[1] - o[1]]
            }).collect();
            ear.earcut(pts.iter().copied(), &[] as &[u32], &mut tris);
            area_geometry(&[pts], &tris, fill, *w as u64, prio(st), st.pattern, &mut c.fill);
        }
        if st.casing != 0 {
            casings.push((*w, st.casing_width, st.casing, st.casing_dash));
        }
        if st.color >> 24 == 0 {
            continue;
        }
        let mut d = 0.0f64;
        for s in way.nodes.windows(2) {
            let (a, b) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
            c.line.push(LineI { a: rel(a), b: rel(b), c: st.color, w: st.width, dash: st.dash, d0: d as f32, gap: if st.gap > 0.0 { st.gap } else { st.dash } });
            d += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
    }
    // casings go under every line of the tile (inserted before them)
    let mut under: Vec<LineI> = Vec::new();
    for (w, width, color, dash) in casings {
        let mut d = 0.0f64;
        for s in ds.ways[w as usize].nodes.windows(2) {
            let (a, b) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
            under.push(LineI { a: rel(a), b: rel(b), c: color, w: width, dash, d0: d as f32, gap: dash / 2.0 });
            d += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
    }
    if !under.is_empty() {
        under.append(&mut c.line);
        c.line = under;
    }
    for &n in &t.nodes {
        let node = &ds.nodes[n as usize];
        let st = node_style(node, ds.node_use(n));
        c.bbox = Some(c.bbox.map_or([node.pos[0], node.pos[1], node.pos[0], node.pos[1]], |x| osm::union(x, [node.pos[0], node.pos[1], node.pos[0], node.pos[1]])));
        c.mark.push(MarkI { p: rel(node.pos), c: st.color, size: st.size, shape: st.shape as u32, max_mpp: st.max_mpp });
    }
    // tagged and junction nodes on top
    c.mark.sort_by(|a, b| a.max_mpp.total_cmp(&b.max_mpp));
    c
}

/// GPU cache of one data layer.
#[derive(Default)]
pub struct LayerGpu {
    tiles: AHashMap<Key, Tile>,
    of: AHashMap<Prim, Key>,
    /// Member way → multipolygons drawn from it, so editing the way redraws their fill.
    mp_of_way: AHashMap<i64, Vec<u32>>,
    /// `DataSet::generation` the tiles were built for; another value means rebuild everything.
    built: Option<(u64, style::Theme)>,
}

impl LayerGpu {
    fn place(&mut self, ds: &DataSet, p: Prim, dirty: &mut AHashSet<Key>) {
        if let Some(k) = self.of.remove(&p) {
            dirty.insert(k);
            if let Some(t) = self.tiles.get_mut(&k) {
                match p {
                    Prim::Node(n) => t.nodes.retain(|&x| x != n),
                    Prim::Way(w) => t.ways.retain(|&x| x != w),
                    Prim::Rel(r) => t.rels.retain(|&x| x != r),
                }
            }
        }
        if !ds.is_live(p) {
            return;
        }
        let k = match p {
            Prim::Node(n) => key_of(ds.nodes[n as usize].pos),
            Prim::Way(w) => match ds.way_bbox(w) {
                Some(b) => key_of([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0]),
                None => return,
            },
            Prim::Rel(r) if is_area_mp(ds, r) => match rel_bbox(ds, r) {
                Some(b) => {
                    for m in ds.rels[r as usize].members.iter().filter(|m| m.kind == osm::Kind::Way) {
                        let v = self.mp_of_way.entry(m.id).or_default();
                        if !v.contains(&r) {
                            v.push(r);
                        }
                    }
                    key_of([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0])
                }
                None => return,
            },
            Prim::Rel(_) => return,
        };
        let t = self.tiles.entry(k).or_default();
        match p {
            Prim::Node(n) => t.nodes.push(n),
            Prim::Way(w) => t.ways.push(w),
            Prim::Rel(r) => t.rels.push(r),
        }
        self.of.insert(p, k);
        dirty.insert(k);
    }

    /// Brings the GPU tiles up to date with the data set. Returns the number of tiles rebuilt.
    pub fn sync(&mut self, ds: &mut DataSet, dev: &wgpu::Device) -> usize {
        let mut dirty = AHashSet::new();
        if self.built != Some((ds.generation, style::theme())) {
            self.built = Some((ds.generation, style::theme()));
            ds.take_dirty();
            self.tiles.clear();
            self.of.clear();
            self.mp_of_way.clear();
            let prims: Vec<Prim> = ds.live_prims().collect();
            for p in prims {
                self.place(ds, p, &mut dirty);
            }
        } else {
            let changed = ds.take_dirty();
            if changed.is_empty() {
                return 0;
            }
            let mut rels: Vec<u32> = Vec::new();
            for p in changed {
                if let Prim::Way(w) = p {
                    rels.extend(self.mp_of_way.get(&ds.ways[w as usize].meta.id).into_iter().flatten());
                }
                self.place(ds, p, &mut dirty);
            }
            rels.sort_unstable();
            rels.dedup();
            for r in rels {
                self.place(ds, Prim::Rel(r), &mut dirty);
            }
        }
        let ds: &DataSet = ds;
        let keys: Vec<Key> = dirty.into_iter().filter(|k| self.tiles.contains_key(k)).collect();
        let tiles = &self.tiles;
        let cpus: Vec<(Key, Cpu)> = keys.par_iter().map(|&k| (k, tessellate(ds, k, &tiles[&k]))).collect();
        let n = cpus.len();
        for (k, c) in cpus {
            let t = self.tiles.get_mut(&k).unwrap();
            if t.ways.is_empty() && t.nodes.is_empty() && t.rels.is_empty() {
                self.tiles.remove(&k);
                continue;
            }
            let buf = |data: &[u8], n: usize| {
                (n > 0).then(|| (dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: data, usage: wgpu::BufferUsages::VERTEX }), n as u32))
            };
            t.bbox = c.bbox;
            t.gpu = Some(TileGpu {
                fill: buf(bytemuck::cast_slice(&c.fill), c.fill.len()),
                line: buf(bytemuck::cast_slice(&c.line), c.line.len()),
                mark: buf(bytemuck::cast_slice(&c.mark), c.mark.len()),
            });
        }
        n
    }
}

/// CPU side of a full layer build (for `--bench`): (tiles, line segments).
pub fn bench_tessellate(ds: &mut DataSet) -> (usize, usize) {
    let mut lg = LayerGpu::default();
    let mut dirty = AHashSet::new();
    ds.take_dirty();
    let prims: Vec<Prim> = ds.live_prims().collect();
    for p in prims {
        lg.place(ds, p, &mut dirty);
    }
    let ds: &DataSet = ds;
    let keys: Vec<Key> = dirty.into_iter().collect();
    let segs: usize = keys.par_iter().map(|k| tessellate(ds, *k, &lg.tiles[k]).line.len()).sum();
    (keys.len(), segs)
}

struct Draw {
    uoff: u32,
    gpu: TileGpu,
}

/// Renderer shared by all layers: pipelines plus the per-frame uniform ring.
pub struct Map2d {
    pipes: Arc<Pipes>,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    cap: u64,
}

impl Map2d {
    pub fn new(rs: &egui_wgpu::RenderState) -> Self {
        let pipes = Arc::new(Pipes::new(&rs.device, rs.target_format, DEPTH));
        let (ubuf, bind) = Self::alloc(&rs.device, &pipes, 256);
        Map2d { pipes, ubuf, bind, cap: 256 }
    }

    fn alloc(dev: &wgpu::Device, pipes: &Pipes, cap: u64) -> (wgpu::Buffer, wgpu::BindGroup) {
        let ubuf = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("map2d uniforms"),
            size: cap * USTRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipes.bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &ubuf,
                    offset: 0,
                    size: wgpu::BufferSize::new(std::mem::size_of::<Uniform>() as u64),
                }),
            }],
        });
        (ubuf, bind)
    }

    /// Builds this frame's paint callback for the visible tiles of `layers` (drawn in order, with an alpha each).
    pub fn frame(&mut self, rs: &egui_wgpu::RenderState, view: &View, layers: &[(&LayerGpu, f32)]) -> egui::PaintCallback {
        let vis = view.visible();
        let ppm = (view.ppp as f64 / view.mpp()) as f32;
        // preview theme widths for this zoom (between two whole levels: halfway between their widths)
        let mut widths = [[0f32; 4]; 16];
        let zf = view.step as f32 / crate::view::STEPS_PER_LEVEL as f32;
        let (z0, t) = (zf.floor().clamp(0.0, 20.0) as usize, zf.fract());
        for (i, row) in crate::carto_style::WIDTHS.iter().enumerate().take(64) {
            widths[i / 4][i % 4] = row[z0] * (1.0 - t) + row[(z0 + 1).min(20)] * t;
        }
        let mut us: Vec<u8> = Vec::new();
        let mut draws = Vec::new();
        for (lg, alpha) in layers {
            for (k, t) in &lg.tiles {
                let (Some(b), Some(g)) = (t.bbox, &t.gpu) else { continue };
                if b[2] < vis[0] || b[0] > vis[2] || b[3] < vis[1] || b[1] > vis[3] {
                    continue;
                }
                let o = origin(*k);
                let u = Uniform {
                    off: [(o[0] - view.center[0]) as f32, (o[1] - view.center[1]) as f32],
                    ppm,
                    mpp: view.mpp() as f32,
                    half: [view.rect.width() * view.ppp / 2.0, view.rect.height() * view.ppp / 2.0],
                    ppp: view.ppp,
                    alpha: *alpha,
                    // the preview theme fills every area completely
                    band: if style::theme() == style::Theme::Carto { 1e30 } else { BAND_PT * view.ppp },
                    _pad: [0.0; 3],
                    widths,
                };
                let uoff = us.len() as u32;
                us.extend_from_slice(bytemuck::bytes_of(&u));
                us.resize(us.len() + USTRIDE as usize - std::mem::size_of::<Uniform>(), 0);
                draws.push(Draw { uoff, gpu: g.clone() });
            }
        }
        let need = (draws.len() as u64).max(1);
        if need > self.cap {
            self.cap = need.next_power_of_two();
            (self.ubuf, self.bind) = Self::alloc(&rs.device, &self.pipes, self.cap);
        }
        if !us.is_empty() {
            rs.queue.write_buffer(&self.ubuf, 0, &us);
        }
        let marks = view.mpp() < 4.0;
        egui_wgpu::Callback::new_paint_callback(view.rect, MapCallback { pipes: self.pipes.clone(), bind: self.bind.clone(), draws, marks, carto: style::theme() == style::Theme::Carto })
    }
}

struct MapCallback {
    pipes: Arc<Pipes>,
    bind: wgpu::BindGroup,
    draws: Vec<Draw>,
    marks: bool,
    carto: bool,
}

impl egui_wgpu::CallbackTrait for MapCallback {
    fn paint(&self, _info: egui::PaintCallbackInfo, rp: &mut wgpu::RenderPass<'static>, _res: &egui_wgpu::CallbackResources) {
        // per tile: thin areas filled, then thick ones marked in depth, then their bands clipped to the mark
        for d in &self.draws {
            if let Some((b, n)) = &d.gpu.fill {
                rp.set_bind_group(0, &self.bind, &[d.uoff]);
                rp.set_vertex_buffer(0, b.slice(..));
                let passes = if self.carto { &[&self.pipes.fill_z][..] } else { &[&self.pipes.fill, &self.pipes.inside, &self.pipes.band][..] };
                for p in passes {
                    rp.set_pipeline(p);
                    rp.draw(0..*n, 0..1);
                }
            }
        }
        rp.set_pipeline(&self.pipes.line);
        for d in &self.draws {
            if let Some((b, n)) = &d.gpu.line {
                rp.set_bind_group(0, &self.bind, &[d.uoff]);
                rp.set_vertex_buffer(0, b.slice(..));
                rp.draw(0..6, 0..*n);
            }
        }
        if self.marks {
            rp.set_pipeline(&self.pipes.mark);
            for d in &self.draws {
                if let Some((b, n)) = &d.gpu.mark {
                    rp.set_bind_group(0, &self.bind, &[d.uoff]);
                    rp.set_vertex_buffer(0, b.slice(..));
                    rp.draw(0..6, 0..*n);
                }
            }
        }
    }
}
