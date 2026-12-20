//! 3D renderer shared by the 3D view and the roof thumbnails: wgpu, offscreen.
//!
//! Passes: sun shadow map (PCF) → depth pre-pass → SSAO from that depth (interleaved kernel, depth-aware 4×4
//! blur, from the josm-3d-buildings PostFx) → main pass, MSAA 4×, lit with the shadow and the occlusion, highlights
//! rolled off → feature edges. No bloom: it adds glow, not shape.

use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;
use wgpu::util::DeviceExt;

pub const SHADOW_SIZE: u32 = 2048;
const MSAA: u32 = 4;
// egui shows the texture's bytes as they are (gamma space, premultiplied): colours are written unconverted
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const AO: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Towards the sun: south-west, 45° up.
pub const SUN: [f32; 3] = [-0.45, -0.55, 0.70];
pub const SKY: [f32; 3] = [0.80, 0.85, 0.90];
const KERNEL: usize = 24;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    mvp: M4,
    light: M4,
    proj: M4,
    inv_proj: M4,
    /// xyz towards the sun, w: shadow lookup offset along the normal
    sun: [f32; 4],
    eye: [f32; 4],
    sky: [f32; 4],
    /// fog start, fog end, shadows on, edge alpha
    fog: [f32; 4],
    /// width, height, radius (m), fade distance (m)
    ao: [f32; 4],
    /// occlusion on
    flags: [f32; 4],
}

const COMMON: &str = r#"
struct U { mvp: mat4x4f, light: mat4x4f, proj: mat4x4f, inv_proj: mat4x4f, sun: vec4f, eye: vec4f, sky: vec4f, fog: vec4f, ao: vec4f, flags: vec4f };
@group(0) @binding(0) var<uniform> u: U;
"#;

/// View-space position from the pre-pass depth; `dmap` is declared by the module.
const DEPTH_FNS: &str = r#"
fn depth_at(t: vec2f) -> f32 {
    let s = vec2i(clamp(t * u.ao.xy, vec2f(0.0), u.ao.xy - 1.0));
    return textureLoad(dmap, s, 0);
}
fn view_pos(t: vec2f) -> vec3f {
    let p = u.inv_proj * vec4f(t.x * 2.0 - 1.0, 1.0 - t.y * 2.0, depth_at(t), 1.0);
    return p.xyz / p.w;
}
@vertex fn vs_quad(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const MAIN: &str = r#"
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_s: sampler_comparison;
@group(1) @binding(2) var ao_tex: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4f, @location(0) w: vec3f, @location(1) n: vec3f, @location(2) c: vec3f, @location(3) l: vec4f };

@vertex fn vs_main(@location(0) p: vec3f, @location(1) n: vec3f, @location(2) c: vec3f) -> VO {
    var o: VO;
    // shadow lookup pushed out along the normal by about a shadow texel: no self-shadowing stripes
    o.pos = u.mvp * vec4f(p, 1.0); o.w = p; o.n = n; o.c = c; o.l = u.light * vec4f(p + n * u.sun.w, 1.0);
    return o;
}

fn shadow(l: vec4f, ndl: f32) -> f32 {
    let q = l.xyz / l.w;
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || q.z > 1.0) { return 1.0; }
    let bias = 0.0004 + 0.0012 * (1.0 - ndl);
    let t = 1.0 / vec2f(textureDimensions(shadow_map));
    var s = 0.0;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            s += textureSampleCompareLevel(shadow_map, shadow_s, uv + vec2f(f32(x), f32(y)) * t * 1.2, q.z - bias);
        }
    }
    return s / 9.0;
}

// lighting in sRGB values, as the plugin does
@fragment fn fs_main(i: VO) -> @location(0) vec4f {
    var n = normalize(i.n);
    let v = u.eye.xyz - i.w;
    if (dot(n, v) < 0.0) { n = -n; }
    let ndl = max(dot(n, u.sun.xyz), 0.0);
    var sh = 1.0;
    if (u.fog.z > 0.5 && ndl > 0.0) { sh = shadow(i.l, ndl); }
    let hemi = 0.5 + 0.5 * n.z;
    var ao = 1.0;
    if (u.flags.x > 0.5) { ao = textureLoad(ao_tex, vec2i(i.pos.xy), 0).r; }
    var c = i.c * (0.42 + 0.22 * hemi + 0.55 * ndl * sh) * ao;
    // soft highlight roll-off: light walls in full sun keep their texture instead of clipping to white
    let k = 0.8 + 0.2 * (1.0 - exp(-(c - 0.8) / 0.2));
    c = mix(c, k, step(vec3f(0.8), c));
    let f = clamp((length(v) - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0);
    return vec4f(mix(c, u.sky.xyz, f * f), 1.0);
}

@vertex fn vs_shadow(@location(0) p: vec3f) -> @builtin(position) vec4f { return u.light * vec4f(p, 1.0); }
@vertex fn vs_pre(@location(0) p: vec3f) -> @builtin(position) vec4f { return u.mvp * vec4f(p, 1.0); }

struct LO { @builtin(position) pos: vec4f, @location(0) c: vec3f };
@vertex fn vs_line(@location(0) p: vec3f, @location(1) c: vec3f) -> LO { return LO(u.mvp * vec4f(p, 1.0), c); }
@fragment fn fs_line(i: LO) -> @location(0) vec4f { return vec4f(i.c * u.fog.w, u.fog.w); }
"#;

const SSAO: &str = r#"
@group(1) @binding(0) var dmap: texture_depth_2d;

@fragment fn fs_ssao(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let t = pos.xy / u.ao.xy;
    if (depth_at(t) >= 1.0) { return vec4f(1.0); }
    let P = view_pos(t);
    let dx = vec2f(1.0 / u.ao.x, 0.0);
    let dy = vec2f(0.0, 1.0 / u.ao.y);
    let r = view_pos(t + dx) - P;
    let l = P - view_pos(t - dx);
    let a = view_pos(t - dy) - P;
    let b = P - view_pos(t + dy);
    // the flatter neighbour on each side: no false normals across silhouettes
    var N = normalize(cross(select(l, r, abs(r.z) < abs(l.z)), select(b, a, abs(a.z) < abs(b.z))));
    if (dot(N, -P) < 0.0) { N = -N; }
    // 4×4 interleaved rotations: the aligned 4×4 blur averages all 16, so the pattern cancels out exactly
    let q = vec2i(pos.xy) & vec2i(3);
    var idx = q.x * 4 + q.y;
    idx = (idx * 7 + (idx >> 2u) * 3) & 15;
    let an = (f32(idx) + 0.5) * 0.39269908;
    let rv = vec3f(cos(an), sin(an), 0.0);
    let T = normalize(rv - N * dot(rv, N));
    let B = cross(N, T);
    let radius = u.ao.z;
    let bias = 0.04 * radius + 0.004 * abs(P.z);
    var occ = 0.0;
    for (var i = 0; i < KERNEL_N; i++) {
        let k = K[i];
        let s = P + (T * k.x + B * k.y + N * k.z) * radius;
        let o = u.proj * vec4f(s, 1.0);
        let st = vec2f(o.x / o.w * 0.5 + 0.5, 0.5 - o.y / o.w * 0.5);
        if (st.x < 0.0 || st.x > 1.0 || st.y < 0.0 || st.y > 1.0) { continue; }
        let sz = view_pos(st).z;
        let range = smoothstep(0.0, 1.0, radius / max(1e-4, abs(P.z - sz)));
        occ += select(0.0, 1.0, sz >= s.z + bias) * range;
    }
    let ao = mix(1.0 - occ / f32(KERNEL_N), 1.0, smoothstep(u.ao.w, u.ao.w * 2.0, -P.z));
    return vec4f(ao);
}
"#;

const BLUR: &str = r#"
@group(1) @binding(0) var ao_raw: texture_2d<f32>;
@group(1) @binding(1) var dmap: texture_depth_2d;

// 4×4 window: any 4×4 window holds all 16 rotations, so the pattern cancels out; weighted by depth so it does not bleed across silhouettes
@fragment fn fs_blur(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let t0 = pos.xy / u.ao.xy;
    let z0 = view_pos(t0).z;
    let base = vec2i(pos.xy) - vec2i(2);
    var s = 0.0;
    var w = 0.0;
    for (var x = 0; x < 4; x++) {
        for (var y = 0; y < 4; y++) {
            let p = clamp(base + vec2i(x, y), vec2i(0), vec2i(u.ao.xy) - 1);
            let z = view_pos((vec2f(p) + 0.5) / u.ao.xy).z;
            let k = exp(-abs(z - z0) / (0.03 * abs(z0) + 0.05));
            s += textureLoad(ao_raw, p, 0).r * k;
            w += k;
        }
    }
    return vec4f(s / max(w, 1e-4));
}
"#;

/// Hemisphere samples, denser near the centre (fixed seed: the same picture every time).
fn kernel() -> String {
    let mut seed = 7u64;
    let mut rnd = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    let mut v = Vec::new();
    for i in 0..KERNEL {
        let (x, y, z) = (rnd() * 2.0 - 1.0, rnd() * 2.0 - 1.0, rnd().max(0.05));
        let l = (x * x + y * y + z * z).sqrt();
        let s = i as f64 / KERNEL as f64;
        let s = 0.1 + 0.9 * s * s;
        v.push(format!("vec3f({:.5}, {:.5}, {:.5})", x / l * s, y / l * s, z / l * s));
    }
    format!("const KERNEL_N: i32 = {KERNEL};\nvar<private> K: array<vec3f, {KERNEL}> = array<vec3f, {KERNEL}>({});\n", v.join(", "))
}

pub struct Gpu {
    main: wgpu::RenderPipeline,
    shadow_pipe: wgpu::RenderPipeline,
    pre: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    ssao: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    ubind: wgpu::BindGroup,
    shadow: wgpu::TextureView,
    cmp: wgpu::Sampler,
    main_bgl: wgpu::BindGroupLayout,
    ssao_bgl: wgpu::BindGroupLayout,
    blur_bgl: wgpu::BindGroupLayout,
}

/// Geometry on the GPU: triangles (9 floats per vertex) and edge lines (6 floats per vertex).
#[derive(Default)]
pub struct Geo {
    tri: Option<(wgpu::Buffer, u32)>,
    lines: Option<(wgpu::Buffer, u32)>,
}

impl Geo {
    pub fn new(dev: &wgpu::Device, m: &b3d::Mesh) -> Geo {
        let buf = |data: &[f32], label| (!data.is_empty()).then(|| dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: bytemuck::cast_slice(data), usage: wgpu::BufferUsages::VERTEX }));
        Geo {
            tri: buf(&m.tri, "3d tri").map(|b| (b, (m.tri.len() / b3d::TRI_STRIDE) as u32)),
            lines: buf(&m.line, "3d lines").map(|b| (b, (m.line.len() / b3d::LINE_STRIDE) as u32)),
        }
    }
}

/// An offscreen picture shown by egui, with its own working textures.
pub struct Target {
    pub size: [u32; 2],
    pub id: egui::TextureId,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolve: wgpu::TextureView,
    depth1: wgpu::TextureView,
    ao_raw: wgpu::TextureView,
    ao: wgpu::TextureView,
    main_bind: wgpu::BindGroup,
    ssao_bind: wgpu::BindGroup,
    blur_bind: wgpu::BindGroup,
}

/// How a picture is looked at.
pub struct Shot {
    pub view: M4,
    pub proj: M4,
    pub eye: [f32; 3],
    /// Centre of the shadow map and its half size (m).
    pub focus: [f32; 3],
    pub shadow_r: f32,
    pub fog: [f32; 2],
    pub ao_radius: f32,
    pub ao_fade: f32,
}

pub struct Opts {
    pub shadows: bool,
    pub edges: bool,
    pub ao: bool,
    pub clear: [f64; 4],
}

impl Gpu {
    pub fn new(dev: &wgpu::Device) -> Gpu {
        let module = |label, src: String| dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(src.into()) });
        let main_mod = module("3d main", format!("{COMMON}{MAIN}"));
        let ssao_mod = module("3d ssao", format!("{COMMON}{}{SSAO}{DEPTH_FNS}", kernel()));
        let blur_mod = module("3d blur", format!("{COMMON}{BLUR}{DEPTH_FNS}"));
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let depth_tex = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let float_tex = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let frag = wgpu::ShaderStages::FRAGMENT;
        let ubgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("3d u"),
            entries: &[entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })],
        });
        let main_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("3d main"),
            entries: &[entry(0, frag, depth_tex), entry(1, frag, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)), entry(2, frag, float_tex)],
        });
        let ssao_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("3d ssao"), entries: &[entry(0, frag, depth_tex)] });
        let blur_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("3d blur"), entries: &[entry(0, frag, float_tex), entry(1, frag, depth_tex)] });
        let ubuf = dev.create_buffer(&wgpu::BufferDescriptor { label: Some("3d u"), size: std::mem::size_of::<Uniform>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ubind = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &ubgl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }] });
        let shadow = texture(dev, "3d shadow", [SHADOW_SIZE; 2], DEPTH, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let cmp = dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
        let layout = |groups: &[&wgpu::BindGroupLayout]| {
            let g: Vec<Option<&wgpu::BindGroupLayout>> = groups.iter().map(|g| Some(*g)).collect();
            dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &g, immediate_size: 0 })
        };
        let (main_l, u_l, ssao_l, blur_l) = (layout(&[&ubgl, &main_bgl]), layout(&[&ubgl]), layout(&[&ubgl, &ssao_bgl]), layout(&[&ubgl, &blur_bgl]));
        let tri_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];
        let line_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        let tri_buf = [wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex, attributes: &tri_attrs }];
        let line_buf = [wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &line_attrs }];
        let depth_state = |write: bool, compare, bias: wgpu::DepthBiasState| Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: Some(write), depth_compare: Some(compare), stencil: Default::default(), bias });
        let msaa = wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false };
        let one = wgpu::MultisampleState::default();
        // pushed back a little so the edges drawn after them win the depth test
        let push = wgpu::DepthBiasState { constant: 2, slope_scale: 1.5, clamp: 0.0 };
        let pipe = |label, layout: &wgpu::PipelineLayout, m: &wgpu::ShaderModule, vs, buffers: &[wgpu::VertexBufferLayout], prim: wgpu::PrimitiveTopology, ds, ms, fs: Option<(&str, wgpu::ColorTargetState)>| {
            let targets = fs.as_ref().map(|f| [Some(f.1.clone())]);
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: m, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                primitive: wgpu::PrimitiveState { topology: prim, ..Default::default() },
                depth_stencil: ds,
                multisample: ms,
                fragment: fs.as_ref().map(|f| wgpu::FragmentState { module: m, entry_point: Some(f.0), compilation_options: Default::default(), targets: targets.as_ref().unwrap() }),
                multiview_mask: None,
                cache: None,
            })
        };
        let tris = wgpu::PrimitiveTopology::TriangleList;
        let main = pipe("3d main", &main_l, &main_mod, "vs_main", &tri_buf, tris, depth_state(true, wgpu::CompareFunction::Less, push), msaa, Some(("fs_main", COLOR.into())));
        let shadow_pipe = pipe("3d shadow", &u_l, &main_mod, "vs_shadow", &tri_buf, tris, depth_state(true, wgpu::CompareFunction::Less, wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 }), one, None);
        let pre = pipe("3d pre", &u_l, &main_mod, "vs_pre", &tri_buf, tris, depth_state(true, wgpu::CompareFunction::Less, Default::default()), one, None);
        let blend = wgpu::ColorTargetState { format: COLOR, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL };
        let line = pipe("3d lines", &u_l, &main_mod, "vs_line", &line_buf, wgpu::PrimitiveTopology::LineList, depth_state(false, wgpu::CompareFunction::LessEqual, Default::default()), msaa, Some(("fs_line", blend)));
        let ssao = pipe("3d ssao", &ssao_l, &ssao_mod, "vs_quad", &[], tris, None, one, Some(("fs_ssao", AO.into())));
        let blur = pipe("3d blur", &blur_l, &blur_mod, "vs_quad", &[], tris, None, one, Some(("fs_blur", AO.into())));
        Gpu { main, shadow_pipe, pre, line, ssao, blur, ubuf, ubind, shadow, cmp, main_bgl, ssao_bgl, blur_bgl }
    }

    pub fn render(&self, dev: &wgpu::Device, queue: &wgpu::Queue, t: &Target, geo: &Geo, s: &Shot, o: &Opts) {
        let sun = norm(SUN);
        let sr = s.shadow_r;
        let f = s.focus;
        let l_eye = [f[0] + sun[0] * sr * 2.0, f[1] + sun[1] * sr * 2.0, f[2] + sun[2] * sr * 2.0];
        let light = mul(&ortho(-sr, sr, -sr, sr, 0.1, sr * 4.0), &look_at(l_eye, f, [0.0, 0.0, 1.0]));
        let u = Uniform {
            mvp: mul(&s.proj, &s.view),
            light,
            proj: s.proj,
            inv_proj: invert(&s.proj),
            sun: [sun[0], sun[1], sun[2], 2.0 * sr / SHADOW_SIZE as f32 * 1.5],
            eye: [s.eye[0], s.eye[1], s.eye[2], 0.0],
            sky: [SKY[0], SKY[1], SKY[2], 0.0],
            fog: [s.fog[0], s.fog[1], o.shadows as u8 as f32, 0.55],
            ao: [t.size[0] as f32, t.size[1] as f32, s.ao_radius, s.ao_fade],
            flags: [o.ao as u8 as f32, 0.0, 0.0, 0.0],
        };
        queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let mut enc = dev.create_command_encoder(&Default::default());
        let depth_pass = |enc: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, draw: bool| {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3d depth"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (Some((b, n)), true) = (&geo.tri, draw) {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &self.ubind, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..*n, 0..1);
            }
        };
        depth_pass(&mut enc, &self.shadow, &self.shadow_pipe, o.shadows);
        if o.ao {
            depth_pass(&mut enc, &t.depth1, &self.pre, true);
            for (view, pipe, bind) in [(&t.ao_raw, &self.ssao, &t.ssao_bind), (&t.ao, &self.blur, &t.blur_bind)] {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d ao"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &self.ubind, &[]);
                pass.set_bind_group(1, bind, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        {
            let c = o.clear;
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3d main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.color,
                    depth_slice: None,
                    resolve_target: Some(&t.resolve),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: c[0], g: c[1], b: c[2], a: c[3] }), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &t.depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some((b, n)) = &geo.tri {
                pass.set_pipeline(&self.main);
                pass.set_bind_group(0, &self.ubind, &[]);
                pass.set_bind_group(1, &t.main_bind, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..*n, 0..1);
            }
            if let (Some((b, n)), true) = (&geo.lines, o.edges) {
                pass.set_pipeline(&self.line);
                pass.set_bind_group(0, &self.ubind, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..*n, 0..1);
            }
        }
        queue.submit([enc.finish()]);
    }
}

fn texture(dev: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    dev.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

impl Target {
    /// `old`: the egui texture id to reuse.
    pub fn new(g: &Gpu, dev: &wgpu::Device, renderer: &mut egui_wgpu::Renderer, size: [u32; 2], old: Option<egui::TextureId>) -> Target {
        use wgpu::TextureUsages as T;
        let color = texture(dev, "3d color", size, COLOR, MSAA, T::RENDER_ATTACHMENT);
        let depth = texture(dev, "3d depth", size, DEPTH, MSAA, T::RENDER_ATTACHMENT);
        let resolve = texture(dev, "3d resolve", size, COLOR, 1, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING);
        let depth1 = texture(dev, "3d depth1", size, DEPTH, 1, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING);
        let ao_raw = texture(dev, "3d ao raw", size, AO, 1, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING);
        let ao = texture(dev, "3d ao", size, AO, 1, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING);
        let bind = |layout, views: &[wgpu::BindingResource]| {
            let entries: Vec<wgpu::BindGroupEntry> = views.iter().enumerate().map(|(i, r)| wgpu::BindGroupEntry { binding: i as u32, resource: r.clone() }).collect();
            dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
        };
        use wgpu::BindingResource::{Sampler, TextureView as V};
        let main_bind = bind(&g.main_bgl, &[V(&g.shadow), Sampler(&g.cmp), V(&ao)]);
        let ssao_bind = bind(&g.ssao_bgl, &[V(&depth1)]);
        let blur_bind = bind(&g.blur_bgl, &[V(&ao_raw), V(&depth1)]);
        let id = match old {
            Some(id) => {
                renderer.update_egui_texture_from_wgpu_texture(dev, &resolve, wgpu::FilterMode::Linear, id);
                id
            }
            None => renderer.register_native_texture(dev, &resolve, wgpu::FilterMode::Linear),
        };
        Target { size, id, color, depth, resolve, depth1, ao_raw, ao, main_bind, ssao_bind, blur_bind }
    }
}

// ---------- maths (column-major, depth 0..1) ----------

pub type M4 = [[f32; 4]; 4];

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 {
        for row in 0..4 {
            r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
        }
    }
    r
}
pub fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> M4 {
    let f = norm(sub(target, eye));
    let s = norm(cross(f, up));
    let u = cross(s, f);
    [[s[0], u[0], -f[0], 0.0], [s[1], u[1], -f[1], 0.0], [s[2], u[2], -f[2], 0.0], [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0]]
}
pub fn perspective(fovy: f32, aspect: f32, n: f32, f: f32) -> M4 {
    let t = 1.0 / (fovy / 2.0).tan();
    [[t / aspect, 0.0, 0.0, 0.0], [0.0, t, 0.0, 0.0], [0.0, 0.0, f / (n - f), -1.0], [0.0, 0.0, n * f / (n - f), 0.0]]
}
pub fn ortho(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> M4 {
    [[2.0 / (r - l), 0.0, 0.0, 0.0], [0.0, 2.0 / (t - b), 0.0, 0.0], [0.0, 0.0, 1.0 / (n - f), 0.0], [-(r + l) / (r - l), -(t + b) / (t - b), n / (n - f), 1.0]]
}
/// General 4×4 inverse (cofactors), in f64 for the far planes of perspective matrices.
pub fn invert(m: &M4) -> M4 {
    let a: Vec<f64> = (0..16).map(|i| m[i / 4][i % 4] as f64).collect();
    let mut inv = [0f64; 16];
    inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
    inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
    inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
    inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
    inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
    inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
    inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
    inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
    inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
    inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
    inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
    inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
    inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
    inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
    inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
    inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
    let det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
    let mut r = [[0f32; 4]; 4];
    for i in 0..16 {
        r[i / 4][i % 4] = (inv[i] / det) as f32;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_undoes_projection() {
        for p in [perspective(0.7, 1.6, 0.5, 900.0), ortho(-3.0, 5.0, -2.0, 4.0, 0.1, 60.0)] {
            let m = mul(&invert(&p), &p);
            for c in 0..4 {
                for r in 0..4 {
                    assert!((m[c][r] - (c == r) as u8 as f32).abs() < 1e-3, "{m:?}");
                }
            }
        }
        assert_eq!(kernel().matches("vec3f(").count(), KERNEL);
    }
}
