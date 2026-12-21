//! 3D renderer shared by the 3D view and the roof thumbnails: wgpu, offscreen.
//!
//! Passes: sun shadow map (PCF) → depth pre-pass → SSAO from that depth (interleaved kernel, depth-aware 4×4
//! blur, from the josm-3d-buildings PostFx) → main pass, MSAA 4×, lit with the shadow and the occlusion, highlights
//! rolled off → feature edges. No bloom: it adds glow, not shape.

use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;
use wgpu::util::DeviceExt;

pub const SHADOW_MAP_SIZE: u32 = 2048;
const MSAA_SAMPLES: u32 = 4;
// egui shows the texture's bytes as they are (gamma space, premultiplied): colours are written unconverted
const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const AO_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Towards the sun: south-west, 45° up.
pub const SUN: [f32; 3] = [-0.45, -0.55, 0.70];
pub const SKY: [f32; 3] = [0.80, 0.85, 0.90];
const SSAO_KERNEL_SIZE: usize = 24;

/// Mirrors the WGSL struct `U` field for field.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    mvp: Mat4,
    light: Mat4,
    proj: Mat4,
    inv_proj: Mat4,
    /// xyz towards the sun, w: shadow lookup offset along the normal
    sun: [f32; 4],
    eye: [f32; 4],
    sky: [f32; 4],
    /// fog start, fog end, shadows on, edge alpha
    fog: [f32; 4],
    /// width, height, radius (m), fade distance (m)
    ao: [f32; 4],
    /// occlusion on, ground textured, imagery on the tops
    flags: [f32; 4],
    /// Textured ground: min x, min y, width, height (local metres).
    ground: [f32; 4],
}

const UNIFORM_WGSL: &str = r#"
struct U { mvp: mat4x4f, light: mat4x4f, proj: mat4x4f, inv_proj: mat4x4f, sun: vec4f, eye: vec4f, sky: vec4f, fog: vec4f, ao: vec4f, flags: vec4f, ground: vec4f };
@group(0) @binding(0) var<uniform> u: U;
"#;

/// View-space position from the pre-pass depth; `dmap` is declared by the module that includes this.
const DEPTH_HELPERS_WGSL: &str = r#"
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

const MAIN_WGSL: &str = r#"
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_s: sampler_comparison;
@group(1) @binding(2) var ao_tex: texture_2d<f32>;
@group(2) @binding(0) var ground_tex: texture_2d<f32>;
@group(2) @binding(1) var ground_s: sampler;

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
    // the ground (just below 0) shows the imagery, darkened in the shadows only: it is already lit
    if (u.flags.y > 0.5 && i.w.z < -0.01) {
        let uv = (i.w.xy - u.ground.xy) / u.ground.zw;
        c = textureSampleLevel(ground_tex, ground_s, vec2f(uv.x, 1.0 - uv.y), 0.0).rgb * (0.55 + 0.45 * sh) * ao;
    }
    // with imagery on the tops, faces looking straight up show it too, seen from above as on the map
    if (u.flags.y > 0.5 && u.flags.z > 0.5 && i.w.z > -0.01 && normalize(i.n).z > 0.99) {
        let uv = (i.w.xy - u.ground.xy) / u.ground.zw;
        if (all(uv >= vec2f(0.0)) && all(uv <= vec2f(1.0))) {
            c = textureSampleLevel(ground_tex, ground_s, vec2f(uv.x, 1.0 - uv.y), 0.0).rgb * (0.55 + 0.45 * sh) * ao;
        }
    }
    let f = clamp((length(v) - u.fog.x) / (u.fog.y - u.fog.x), 0.0, 1.0);
    return vec4f(mix(c, u.sky.xyz, f * f), 1.0);
}

@vertex fn vs_shadow(@location(0) p: vec3f) -> @builtin(position) vec4f { return u.light * vec4f(p, 1.0); }
@vertex fn vs_pre(@location(0) p: vec3f) -> @builtin(position) vec4f { return u.mvp * vec4f(p, 1.0); }

struct LO { @builtin(position) pos: vec4f, @location(0) c: vec3f };
@vertex fn vs_line(@location(0) p: vec3f, @location(1) c: vec3f) -> LO { return LO(u.mvp * vec4f(p, 1.0), c); }
@fragment fn fs_line(i: LO) -> @location(0) vec4f { return vec4f(i.c * u.fog.w, u.fog.w); }
"#;

const SSAO_WGSL: &str = r#"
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

const BLUR_WGSL: &str = r#"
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

/// WGSL constants for the SSAO hemisphere samples, denser near the centre (fixed seed: the same picture every time).
fn ssao_kernel_wgsl() -> String {
    let mut seed = 7u64;
    let mut next_random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    let mut samples = Vec::new();
    for i in 0..SSAO_KERNEL_SIZE {
        let (x, y, z) = (next_random() * 2.0 - 1.0, next_random() * 2.0 - 1.0, next_random().max(0.05));
        let length = (x * x + y * y + z * z).sqrt();
        let progress = i as f64 / SSAO_KERNEL_SIZE as f64;
        let scale = 0.1 + 0.9 * progress * progress;
        samples.push(format!("vec3f({:.5}, {:.5}, {:.5})", x / length * scale, y / length * scale, z / length * scale));
    }
    format!("const KERNEL_N: i32 = {SSAO_KERNEL_SIZE};\nvar<private> K: array<vec3f, {SSAO_KERNEL_SIZE}> = array<vec3f, {SSAO_KERNEL_SIZE}>({});\n", samples.join(", "))
}

/// Pipelines and size-independent resources, shared by every render target.
pub struct Renderer3d {
    main_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    depth_prepass_pipeline: wgpu::RenderPipeline,
    edge_pipeline: wgpu::RenderPipeline,
    ssao_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    shadow_map: wgpu::TextureView,
    shadow_sampler: wgpu::Sampler,
    main_layout: wgpu::BindGroupLayout,
    ssao_layout: wgpu::BindGroupLayout,
    blur_layout: wgpu::BindGroupLayout,
    ground_layout: wgpu::BindGroupLayout,
    ground_bind_group: wgpu::BindGroup,
    /// Where the ground texture lies (min x, min y, width, height in local metres); None: plain ground.
    ground_rect: Option<[f32; 4]>,
}

/// Geometry on the GPU: triangles (9 floats per vertex) and edge lines (6 floats per vertex), with vertex counts.
#[derive(Default)]
pub struct GpuMesh {
    triangles: Option<(wgpu::Buffer, u32)>,
    edge_lines: Option<(wgpu::Buffer, u32)>,
}

impl GpuMesh {
    pub fn new(device: &wgpu::Device, mesh: &b3d::Mesh) -> GpuMesh {
        let vertex_buffer = |data: &[f32], label| (!data.is_empty()).then(|| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: bytemuck::cast_slice(data), usage: wgpu::BufferUsages::VERTEX }));
        GpuMesh {
            triangles: vertex_buffer(&mesh.tri, "3d tri").map(|buffer| (buffer, (mesh.tri.len() / b3d::TRI_STRIDE) as u32)),
            edge_lines: vertex_buffer(&mesh.line, "3d lines").map(|buffer| (buffer, (mesh.line.len() / b3d::LINE_STRIDE) as u32)),
        }
    }
}

/// An offscreen picture shown by egui, with its own working textures.
pub struct RenderTarget {
    pub size: [u32; 2],
    pub texture_id: egui::TextureId,
    msaa_color: wgpu::TextureView,
    msaa_depth: wgpu::TextureView,
    /// The single-sample picture egui displays.
    resolved_color: wgpu::TextureView,
    prepass_depth: wgpu::TextureView,
    ao_raw: wgpu::TextureView,
    ao_blurred: wgpu::TextureView,
    main_bind_group: wgpu::BindGroup,
    ssao_bind_group: wgpu::BindGroup,
    blur_bind_group: wgpu::BindGroup,
}

/// Where a picture is taken from and how it is lit.
pub struct Viewpoint {
    pub view: Mat4,
    pub proj: Mat4,
    pub eye: [f32; 3],
    /// Centre of the shadow map and its half size (m).
    pub focus: [f32; 3],
    pub shadow_radius: f32,
    /// Fog start and end distances (m).
    pub fog: [f32; 2],
    pub ao_radius: f32,
    /// Distance (m) beyond which the occlusion fades out.
    pub ao_fade: f32,
}

pub struct RenderOptions {
    pub shadows: bool,
    pub edges: bool,
    pub ao: bool,
    pub clear_color: [f64; 4],
    /// The ground imagery also on faces looking straight up (flat roofs), projected from above.
    pub imagery_on_tops: bool,
}

impl Renderer3d {
    pub fn new(device: &wgpu::Device) -> Renderer3d {
        let shader_module = |label, source: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let main_module = shader_module("3d main", format!("{UNIFORM_WGSL}{MAIN_WGSL}"));
        let ssao_module = shader_module("3d ssao", format!("{UNIFORM_WGSL}{}{SSAO_WGSL}{DEPTH_HELPERS_WGSL}", ssao_kernel_wgsl()));
        let blur_module = shader_module("3d blur", format!("{UNIFORM_WGSL}{BLUR_WGSL}{DEPTH_HELPERS_WGSL}"));
        let layout_entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let depth_texture = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let float_texture = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("3d u"),
            entries: &[layout_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })],
        });
        let main_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("3d main"),
            entries: &[layout_entry(0, fragment, depth_texture), layout_entry(1, fragment, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)), layout_entry(2, fragment, float_texture)],
        });
        let ssao_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("3d ssao"), entries: &[layout_entry(0, fragment, depth_texture)] });
        let filterable_texture = wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false };
        let ground_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("3d ground"),
            entries: &[layout_entry(0, fragment, filterable_texture), layout_entry(1, fragment, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))],
        });
        let ground_bind_group = ground_bind_group(device, &ground_layout, &ground_texture(device, None));
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("3d blur"), entries: &[layout_entry(0, fragment, float_texture), layout_entry(1, fragment, depth_texture)] });
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("3d u"), size: std::mem::size_of::<Uniform>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &uniform_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform_buffer.as_entire_binding() }] });
        let shadow_map = texture(device, "3d shadow", [SHADOW_MAP_SIZE; 2], DEPTH_FORMAT, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
        let pipeline_layout = |groups: &[&wgpu::BindGroupLayout]| {
            let bind_group_layouts: Vec<Option<&wgpu::BindGroupLayout>> = groups.iter().map(|group| Some(*group)).collect();
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &bind_group_layouts, immediate_size: 0 })
        };
        let main_pipeline_layout = pipeline_layout(&[&uniform_layout, &main_layout, &ground_layout]);
        let uniform_only_layout = pipeline_layout(&[&uniform_layout]);
        let ssao_pipeline_layout = pipeline_layout(&[&uniform_layout, &ssao_layout]);
        let blur_pipeline_layout = pipeline_layout(&[&uniform_layout, &blur_layout]);
        let triangle_attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];
        let line_attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        let triangle_buffers = [wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex, attributes: &triangle_attributes }];
        let line_buffers = [wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &line_attributes }];
        let depth_state = |write: bool, compare, bias: wgpu::DepthBiasState| Some(wgpu::DepthStencilState { format: DEPTH_FORMAT, depth_write_enabled: Some(write), depth_compare: Some(compare), stencil: Default::default(), bias });
        let multisampled = wgpu::MultisampleState { count: MSAA_SAMPLES, mask: !0, alpha_to_coverage_enabled: false };
        let single_sample = wgpu::MultisampleState::default();
        // pushed back a little so the edges drawn after them win the depth test
        let faces_behind_edges = wgpu::DepthBiasState { constant: 2, slope_scale: 1.5, clamp: 0.0 };
        let pipeline = |label, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, vertex_entry, buffers: &[wgpu::VertexBufferLayout], topology: wgpu::PrimitiveTopology, depth_stencil, multisample, fragment: Option<(&str, wgpu::ColorTargetState)>| {
            let targets = fragment.as_ref().map(|fragment| [Some(fragment.1.clone())]);
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module, entry_point: Some(vertex_entry), compilation_options: Default::default(), buffers },
                primitive: wgpu::PrimitiveState { topology, ..Default::default() },
                depth_stencil,
                multisample,
                fragment: fragment.as_ref().map(|fragment| wgpu::FragmentState { module, entry_point: Some(fragment.0), compilation_options: Default::default(), targets: targets.as_ref().unwrap() }),
                multiview_mask: None,
                cache: None,
            })
        };
        let triangle_list = wgpu::PrimitiveTopology::TriangleList;
        let main_pipeline = pipeline("3d main", &main_pipeline_layout, &main_module, "vs_main", &triangle_buffers, triangle_list, depth_state(true, wgpu::CompareFunction::Less, faces_behind_edges), multisampled, Some(("fs_main", COLOR_FORMAT.into())));
        let shadow_pipeline = pipeline("3d shadow", &uniform_only_layout, &main_module, "vs_shadow", &triangle_buffers, triangle_list, depth_state(true, wgpu::CompareFunction::Less, wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 }), single_sample, None);
        let depth_prepass_pipeline = pipeline("3d pre", &uniform_only_layout, &main_module, "vs_pre", &triangle_buffers, triangle_list, depth_state(true, wgpu::CompareFunction::Less, Default::default()), single_sample, None);
        let premultiplied_blend = wgpu::ColorTargetState { format: COLOR_FORMAT, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL };
        let edge_pipeline = pipeline("3d lines", &uniform_only_layout, &main_module, "vs_line", &line_buffers, wgpu::PrimitiveTopology::LineList, depth_state(false, wgpu::CompareFunction::LessEqual, Default::default()), multisampled, Some(("fs_line", premultiplied_blend)));
        let ssao_pipeline = pipeline("3d ssao", &ssao_pipeline_layout, &ssao_module, "vs_quad", &[], triangle_list, None, single_sample, Some(("fs_ssao", AO_FORMAT.into())));
        let blur_pipeline = pipeline("3d blur", &blur_pipeline_layout, &blur_module, "vs_quad", &[], triangle_list, None, single_sample, Some(("fs_blur", AO_FORMAT.into())));
        Renderer3d {
            main_pipeline,
            shadow_pipeline,
            depth_prepass_pipeline,
            edge_pipeline,
            ssao_pipeline,
            blur_pipeline,
            uniform_buffer,
            uniform_bind_group,
            shadow_map,
            shadow_sampler,
            main_layout,
            ssao_layout,
            blur_layout,
            ground_layout,
            ground_bind_group,
            ground_rect: None,
        }
    }

    /// Imagery on the ground: RGBA pixels, their size, and where they lie (min x, min y, width, height in local
    /// metres); None: the plain ground colour.
    pub fn set_ground(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, ground: Option<(&[u8], [u32; 2], [f32; 4])>) {
        let view = ground_texture(device, ground.map(|(pixels, size, _)| (queue, pixels, size)));
        self.ground_bind_group = ground_bind_group(device, &self.ground_layout, &view);
        self.ground_rect = ground.map(|(.., rect)| rect);
    }

    pub fn render(&self, device: &wgpu::Device, queue: &wgpu::Queue, target: &RenderTarget, mesh: &GpuMesh, viewpoint: &Viewpoint, options: &RenderOptions) {
        let sun = normalize(SUN);
        let shadow_radius = viewpoint.shadow_radius;
        let focus = viewpoint.focus;
        let light_eye = [focus[0] + sun[0] * shadow_radius * 2.0, focus[1] + sun[1] * shadow_radius * 2.0, focus[2] + sun[2] * shadow_radius * 2.0];
        let light = mat_mul(&ortho(-shadow_radius, shadow_radius, -shadow_radius, shadow_radius, 0.1, shadow_radius * 4.0), &look_at(light_eye, focus, [0.0, 0.0, 1.0]));
        let uniform = Uniform {
            mvp: mat_mul(&viewpoint.proj, &viewpoint.view),
            light,
            proj: viewpoint.proj,
            inv_proj: invert(&viewpoint.proj),
            sun: [sun[0], sun[1], sun[2], 2.0 * shadow_radius / SHADOW_MAP_SIZE as f32 * 1.5],
            eye: [viewpoint.eye[0], viewpoint.eye[1], viewpoint.eye[2], 0.0],
            sky: [SKY[0], SKY[1], SKY[2], 0.0],
            fog: [viewpoint.fog[0], viewpoint.fog[1], options.shadows as u8 as f32, 0.55],
            ao: [target.size[0] as f32, target.size[1] as f32, viewpoint.ao_radius, viewpoint.ao_fade],
            flags: [options.ao as u8 as f32, self.ground_rect.is_some() as u8 as f32, options.imagery_on_tops as u8 as f32, 0.0],
            ground: self.ground_rect.unwrap_or([0.0, 0.0, 1.0, 1.0]),
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniform));
        let mut encoder = device.create_command_encoder(&Default::default());
        let depth_pass = |encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, depth_pipeline: &wgpu::RenderPipeline, draw: bool| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3d depth"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (Some((buffer, vertex_count)), true) = (&mesh.triangles, draw) {
                pass.set_pipeline(depth_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*vertex_count, 0..1);
            }
        };
        depth_pass(&mut encoder, &self.shadow_map, &self.shadow_pipeline, options.shadows);
        if options.ao {
            depth_pass(&mut encoder, &target.prepass_depth, &self.depth_prepass_pipeline, true);
            for (view, ao_pipeline, bind_group) in [(&target.ao_raw, &self.ssao_pipeline, &target.ssao_bind_group), (&target.ao_blurred, &self.blur_pipeline, &target.blur_bind_group)] {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d ao"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(ao_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        {
            let clear = options.clear_color;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3d main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.msaa_color,
                    depth_slice: None,
                    resolve_target: Some(&target.resolved_color),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: clear[0], g: clear[1], b: clear[2], a: clear[3] }), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &target.msaa_depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some((buffer, vertex_count)) = &mesh.triangles {
                pass.set_pipeline(&self.main_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_bind_group(1, &target.main_bind_group, &[]);
                pass.set_bind_group(2, &self.ground_bind_group, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*vertex_count, 0..1);
            }
            if let (Some((buffer, vertex_count)), true) = (&mesh.edge_lines, options.edges) {
                pass.set_pipeline(&self.edge_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*vertex_count, 0..1);
            }
        }
        queue.submit([encoder.finish()]);
    }
}

/// The ground texture: the given pixels (raw values, as the vertex colours), or one grey pixel.
fn ground_texture(device: &wgpu::Device, pixels: Option<(&wgpu::Queue, &[u8], [u32; 2])>) -> wgpu::TextureView {
    let size = pixels.map_or([1, 1], |(_, _, size)| size);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("3d ground"),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    if let Some((queue, pixels, size)) = pixels {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            pixels,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * size[0]), rows_per_image: Some(size[1]) },
            wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        );
    }
    texture.create_view(&Default::default())
}

fn ground_bind_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, view: &wgpu::TextureView) -> wgpu::BindGroup {
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("3d ground"),
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) }],
    })
}

fn texture(device: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat, sample_count: u32, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl RenderTarget {
    /// `reused_texture_id`: an egui texture id to point at the new picture instead of registering a new one.
    pub fn new(renderer: &Renderer3d, device: &wgpu::Device, egui_renderer: &mut egui_wgpu::Renderer, size: [u32; 2], reused_texture_id: Option<egui::TextureId>) -> RenderTarget {
        use wgpu::TextureUsages as Usage;
        let msaa_color = texture(device, "3d color", size, COLOR_FORMAT, MSAA_SAMPLES, Usage::RENDER_ATTACHMENT);
        let msaa_depth = texture(device, "3d depth", size, DEPTH_FORMAT, MSAA_SAMPLES, Usage::RENDER_ATTACHMENT);
        let resolved_color = texture(device, "3d resolve", size, COLOR_FORMAT, 1, Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING);
        let prepass_depth = texture(device, "3d depth1", size, DEPTH_FORMAT, 1, Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING);
        let ao_raw = texture(device, "3d ao raw", size, AO_FORMAT, 1, Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING);
        let ao_blurred = texture(device, "3d ao", size, AO_FORMAT, 1, Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING);
        let bind_group = |layout, resources: &[wgpu::BindingResource]| {
            let entries: Vec<wgpu::BindGroupEntry> = resources.iter().enumerate().map(|(i, resource)| wgpu::BindGroupEntry { binding: i as u32, resource: resource.clone() }).collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
        };
        use wgpu::BindingResource::{Sampler, TextureView};
        let main_bind_group = bind_group(&renderer.main_layout, &[TextureView(&renderer.shadow_map), Sampler(&renderer.shadow_sampler), TextureView(&ao_blurred)]);
        let ssao_bind_group = bind_group(&renderer.ssao_layout, &[TextureView(&prepass_depth)]);
        let blur_bind_group = bind_group(&renderer.blur_layout, &[TextureView(&ao_raw), TextureView(&prepass_depth)]);
        let texture_id = match reused_texture_id {
            Some(id) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(device, &resolved_color, wgpu::FilterMode::Linear, id);
                id
            }
            None => egui_renderer.register_native_texture(device, &resolved_color, wgpu::FilterMode::Linear),
        };
        RenderTarget { size, texture_id, msaa_color, msaa_depth, resolved_color, prepass_depth, ao_raw, ao_blurred, main_bind_group, ssao_bind_group, blur_bind_group }
    }
}

// ---------- maths (column-major, depth 0..1) ----------

pub type Mat4 = [[f32; 4]; 4];

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn normalize(a: [f32; 3]) -> [f32; 3] {
    let length = dot(a, a).sqrt().max(1e-9);
    [a[0] / length, a[1] / length, a[2] / length]
}
pub fn subtract(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut product = [[0.0; 4]; 4];
    for column in 0..4 {
        for row in 0..4 {
            product[column][row] = (0..4).map(|k| a[k][row] * b[column][k]).sum();
        }
    }
    product
}
pub fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> Mat4 {
    let forward = normalize(subtract(target, eye));
    let side = normalize(cross(forward, up));
    let true_up = cross(side, forward);
    [
        [side[0], true_up[0], -forward[0], 0.0],
        [side[1], true_up[1], -forward[1], 0.0],
        [side[2], true_up[2], -forward[2], 0.0],
        [-dot(side, eye), -dot(true_up, eye), dot(forward, eye), 1.0],
    ]
}
pub fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let focal = 1.0 / (fovy / 2.0).tan();
    [[focal / aspect, 0.0, 0.0, 0.0], [0.0, focal, 0.0, 0.0], [0.0, 0.0, far / (near - far), -1.0], [0.0, 0.0, near * far / (near - far), 0.0]]
}
pub fn ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
    [
        [2.0 / (right - left), 0.0, 0.0, 0.0],
        [0.0, 2.0 / (top - bottom), 0.0, 0.0],
        [0.0, 0.0, 1.0 / (near - far), 0.0],
        [-(right + left) / (right - left), -(top + bottom) / (top - bottom), near / (near - far), 1.0],
    ]
}
/// General 4×4 inverse (cofactors), in f64 for the far planes of perspective matrices.
pub fn invert(m: &Mat4) -> Mat4 {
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
    let mut inverse = [[0f32; 4]; 4];
    for i in 0..16 {
        inverse[i / 4][i % 4] = (inv[i] / det) as f32;
    }
    inverse
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_undoes_projection() {
        for projection in [perspective(0.7, 1.6, 0.5, 900.0), ortho(-3.0, 5.0, -2.0, 4.0, 0.1, 60.0)] {
            let identity = mat_mul(&invert(&projection), &projection);
            for column in 0..4 {
                for row in 0..4 {
                    assert!((identity[column][row] - (column == row) as u8 as f32).abs() < 1e-3, "{identity:?}");
                }
            }
        }
        assert_eq!(ssao_kernel_wgsl().matches("vec3f(").count(), SSAO_KERNEL_SIZE);
    }

    #[test]
    fn shaders_compile() {
        use egui_wgpu::wgpu::naga;
        for source in [format!("{UNIFORM_WGSL}{MAIN_WGSL}"), format!("{UNIFORM_WGSL}{}{SSAO_WGSL}{DEPTH_HELPERS_WGSL}", ssao_kernel_wgsl()), format!("{UNIFORM_WGSL}{BLUR_WGSL}{DEPTH_HELPERS_WGSL}")] {
            let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty()).validate(&module).unwrap();
        }
    }
}
