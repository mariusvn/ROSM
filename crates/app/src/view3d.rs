//! 3D view of the buildings (Simple 3D Buildings, geometry from the b3d crate): rendered with wgpu into an
//! offscreen texture shown in the "Vue 3D" panel. MSAA, sun shadows (PCF shadow map), feature edges, orbit
//! camera. Rendered on demand only: when the scene, the camera or the size changes.
//!
//! Mouse: drag to orbit, right or middle drag (or Shift+drag) to pan, wheel to zoom, click to select the
//! building in the 2D map, double-click to frame the selection.

use crate::app::App;
use crate::render3d::{self as r3, Geo, Gpu, Opts, Shot, Target, cross, dot, look_at, norm, perspective, sub};
use b3d::{Scene, SceneBuilder};
use egui::{Rect, Sense, Ui, Vec2};
use osm::Prim;

const FOV: f32 = 40.0 * std::f32::consts::PI / 180.0;

#[derive(Clone, Copy, PartialEq)]
struct Camera {
    yaw: f32,
    pitch: f32,
    dist: f32,
    target: [f32; 3],
}

impl Default for Camera {
    fn default() -> Self {
        // from the south-east: the sun (south-west) lights the scene from the side, shadows stay visible
        Camera { yaw: 40f32.to_radians(), pitch: 32f32.to_radians(), dist: 120.0, target: [0.0; 3] }
    }
}

impl Camera {
    /// (right, up, forward) unit vectors; yaw 0 looks north from the south.
    fn basis(&self) -> [[f32; 3]; 3] {
        let (cp, sp) = (self.pitch.cos(), self.pitch.sin());
        let f = [-cp * self.yaw.sin(), cp * self.yaw.cos(), -sp];
        let r = norm(cross(f, [0.0, 0.0, 1.0]));
        [r, cross(r, f), f]
    }

    fn eye(&self) -> [f32; 3] {
        let f = self.basis()[2];
        [self.target[0] - f[0] * self.dist, self.target[1] - f[1] * self.dist, self.target[2] - f[2] * self.dist]
    }
}

/// What the scene was built from: rebuilt when any of it changes.
#[derive(PartialEq)]
struct Key {
    layer: String,
    generation: u64,
    sel: Vec<Prim>,
    area: [i64; 4],
    preview: Option<(Vec<Prim>, crate::building3d::Tags)>,
}

#[derive(Default)]
pub struct View3d {
    builder: SceneBuilder,
    scene: Option<Scene>,
    key: Option<Key>,
    gpu: Option<Gpu>,
    geo: Geo,
    target: Option<Target>,
    /// Roof thumbnails: key, size, pictures.
    thumbs: Option<(u64, [u32; 2], Vec<Target>)>,
    cam: Camera,
    /// Camera and size of the last render.
    drawn: Option<(Camera, [u32; 2])>,
    uploaded: bool,
    framed: bool,
    /// 2D view (centre, zoom step) the camera last followed.
    follow: Option<([f64; 2], i32)>,
    pub shadows_off: bool,
    pub edges_off: bool,
    pub ao_off: bool,
    millis: f32,
}

impl View3d {
    fn rebuild(&mut self, app_layer: &crate::app::Layer, area: [f64; 4], preview: Option<(&[Prim], &[(String, Option<String>)])>) -> bool {
        let q = |x: f64| (x / 20.0).round() as i64;
        let key = Key {
            layer: app_layer.uid.clone(),
            generation: app_layer.ds.generation,
            sel: app_layer.sel.clone(),
            area: [q(area[0]), q(area[1]), q(area[2]), q(area[3])],
            preview: preview.map(|p| (p.0.to_vec(), p.1.to_vec())),
        };
        if self.key.as_ref() == Some(&key) {
            return false;
        }
        let t0 = std::time::Instant::now();
        let scene = self.builder.build(&app_layer.uid, &app_layer.ds, area, &app_layer.sel, preview);
        self.millis = t0.elapsed().as_secs_f32() * 1000.0;
        self.scene = Some(scene);
        self.key = Some(key);
        self.uploaded = false;
        true
    }

    /// Camera framing a box [minx, miny, minz, maxx, maxy, maxz], keeping the angles.
    fn fit(&mut self, b: [f32; 6]) {
        self.cam.target = [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0, (b[2] + b[5]) / 4.0];
        let r = ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2) + (b[5] - b[2]).powi(2)).sqrt() / 2.0;
        self.cam.dist = (r / (FOV / 2.0).sin() * 0.9).max(8.0);
    }

    /// Pictures of meshes (same look as the view, transparent background), rendered again when `key` or the
    /// size changes; their egui textures, in order.
    pub fn thumbnails(&mut self, rs: &egui_wgpu::RenderState, key: u64, size: [u32; 2], meshes: impl FnOnce() -> Vec<b3d::Mesh>) -> Vec<egui::TextureId> {
        if self.thumbs.as_ref().is_some_and(|t| t.0 == key && t.1 == size) {
            return self.thumbs.as_ref().unwrap().2.iter().map(|t| t.id).collect();
        }
        let dev = &rs.device;
        let g = self.gpu.get_or_insert_with(|| Gpu::new(dev));
        let meshes = meshes();
        let mut old: Vec<egui::TextureId> = self.thumbs.take().map(|t| t.2.into_iter().map(|t| t.id).collect()).unwrap_or_default();
        let mut out = Vec::new();
        for m in &meshes {
            let target = Target::new(g, dev, &mut rs.renderer.write(), size, if old.is_empty() { None } else { Some(old.remove(0)) });
            if let Some(shot) = thumb_shot(m, size) {
                g.render(dev, &rs.queue, &target, &Geo::new(dev, m), &shot, &Opts { shadows: true, edges: true, ao: true, clear: [0.0; 4] });
            }
            out.push(target);
        }
        for id in old {
            rs.renderer.write().free_texture(&id);
        }
        let ids = out.iter().map(|t| t.id).collect();
        self.thumbs = Some((key, size, out));
        ids
    }
}

/// Seen from the south-east like the view, orthographic, framed on the mesh.
fn thumb_shot(m: &b3d::Mesh, size: [u32; 2]) -> Option<Shot> {
    let b = m.bounds()?;
    let c = [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0, (b[2] + b[5]) / 2.0];
    let cam = Camera { yaw: 40f32.to_radians(), pitch: 30f32.to_radians(), dist: 1.0, target: c };
    let [r, up, f] = cam.basis();
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    let mut depth = 0f32;
    for v in m.tri.chunks_exact(b3d::TRI_STRIDE) {
        let p = sub([v[0], v[1], v[2]], c);
        (x0, x1, y0, y1) = (x0.min(dot(p, r)), x1.max(dot(p, r)), y0.min(dot(p, up)), y1.max(dot(p, up)));
        depth = depth.max(dot(p, f).abs());
    }
    let aspect = size[0] as f32 / size[1].max(1) as f32;
    // margin of 6 %, aspect kept
    let (mut hw, mut hh) = ((x1 - x0) / 2.0 * 1.06, (y1 - y0) / 2.0 * 1.06);
    if hw / hh > aspect { hh = hw / aspect } else { hw = hh * aspect }
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let back = depth + 10.0;
    let eye = [c[0] - f[0] * back, c[1] - f[1] * back, c[2] - f[2] * back];
    let radius = ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2) + (b[5] - b[2]).powi(2)).sqrt() / 2.0;
    Some(Shot {
        view: look_at(eye, c, [0.0, 0.0, 1.0]),
        proj: r3::ortho(cx - hw, cx + hw, cy - hh, cy + hh, 0.1, back * 2.0 + 10.0),
        eye,
        focus: c,
        shadow_r: radius + 2.0,
        fog: [1e9, 2e9],
        ao_radius: (radius * 0.08).clamp(0.6, 6.0),
        ao_fade: 1e9,
    })
}

/// Nearest triangle hit by the ray (Möller–Trumbore): (distance, triangle index).
fn ray_hit(tri: &[f32], o: [f32; 3], d: [f32; 3], count: usize) -> Option<(f32, usize)> {
    let mut best: Option<(f32, usize)> = None;
    for t in 0..count {
        let v = |k: usize| {
            let i = (t * 3 + k) * b3d::TRI_STRIDE;
            [tri[i], tri[i + 1], tri[i + 2]]
        };
        let (a, b, c) = (v(0), v(1), v(2));
        let (e1, e2) = (sub(b, a), sub(c, a));
        let p = cross(d, e2);
        let det = dot(e1, p);
        if det.abs() < 1e-9 {
            continue;
        }
        let inv = 1.0 / det;
        let s = sub(o, a);
        let uu = dot(s, p) * inv;
        if !(0.0..=1.0).contains(&uu) {
            continue;
        }
        let q = cross(s, e1);
        let vv = dot(d, q) * inv;
        if vv < 0.0 || uu + vv > 1.0 {
            continue;
        }
        let dist = dot(e2, q) * inv;
        if dist > 0.0 && best.is_none_or(|b| dist < b.0) {
            best = Some((dist, t));
        }
    }
    best
}

// ---------- panel ----------

pub fn panel(app: &mut App, ui: &mut Ui, height: f32) {
    // everything is drawn inside this one rect: a widget added below it would make a window that sizes the view
    // from its own height grow without end
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height.max(120.0)), Sense::click_and_drag());
    let note = |ui: &Ui, text: &str| {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(12.0), crate::theme::WEAK);
    };
    let Some(rs) = app.render_state.clone() else { return note(ui, "Vue 3D indisponible (pas de rendu wgpu)") };
    let Some(li) = app.active else {
        return note(ui, "Aucun calque");
    };
    // the buildings of the 2D view, plus the selection's
    let area = app.view.visible();
    let preview = app.editor3d.live(ui.ctx().cumulative_frame_nr());
    let v = &mut app.view3d;
    if v.rebuild(&app.layers[li], area, preview) && !v.framed {
        if let Some(b) = v.scene.as_ref().and_then(|s| s.bounds) {
            v.fit(b);
            v.framed = true;
        }
    }
    // the camera follows the 2D map when it moves
    let now = (app.view.center, app.view.step);
    if v.follow != Some(now) {
        if v.follow.is_some() {
            if let Some(local) = v.builder.local {
                let c = local.of(app.view.center);
                v.cam.target = [c[0] as f32, c[1] as f32, v.cam.target[2]];
            }
        }
        v.follow = Some(now);
    }
    // input
    let (drag, shift) = (resp.drag_delta(), ui.input(|i| i.modifiers.shift));
    if resp.dragged_by(egui::PointerButton::Primary) && !shift {
        v.cam.yaw -= drag.x * 0.008;
        v.cam.pitch = (v.cam.pitch + drag.y * 0.008).clamp(2f32.to_radians(), 89f32.to_radians());
    } else if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) || (resp.dragged() && shift) {
        let k = 2.0 * v.cam.dist * (FOV / 2.0).tan() / rect.height().max(1.0);
        let b = v.cam.basis();
        for i in 0..3 {
            v.cam.target[i] += (-drag.x * b[0][i] + drag.y * b[1][i]) * k;
        }
        v.cam.target[2] = v.cam.target[2].max(0.0);
    }
    if resp.hovered() {
        let wheel: f32 = ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, unit, .. } = e { if *unit == egui::MouseWheelUnit::Point { delta.y / 50.0 } else { delta.y } } else { 0.0 }).sum());
        if wheel != 0.0 {
            v.cam.dist = (v.cam.dist * 1.15f32.powf(-wheel)).clamp(2.0, 50_000.0);
        }
    }
    if resp.double_clicked() {
        if let Some(b) = v.scene.as_ref().and_then(|s| s.focus.or(s.bounds)) {
            v.fit(b);
        }
    } else if resp.clicked() {
        if let (Some(p), Some(scene)) = (resp.interact_pointer_pos(), v.scene.as_ref()) {
            let (nx, ny) = ((p.x - rect.center().x) / (rect.width() / 2.0), (rect.center().y - p.y) / (rect.height() / 2.0));
            let b = v.cam.basis();
            let (th, aspect) = ((FOV / 2.0).tan(), rect.width() / rect.height().max(1.0));
            let d = norm([0, 1, 2].map(|i| b[2][i] + b[0][i] * nx * th * aspect + b[1][i] * ny * th));
            let buildings = scene.start.last().copied().unwrap_or(0) as usize;
            let hit = ray_hit(&scene.mesh.tri, v.cam.eye(), d, buildings).and_then(|(_, t)| scene.owner_of(t as u32));
            let l = &mut app.layers[li];
            match hit {
                Some(p) => l.sel = vec![p],
                None => l.sel.clear(),
            }
        }
    }
    let v = &mut app.view3d;
    let ppp = ui.ctx().pixels_per_point();
    let size = [(rect.width() * ppp).round().max(1.0) as u32, (rect.height() * ppp).round().max(1.0) as u32];
    let dev = &rs.device;
    let g = v.gpu.get_or_insert_with(|| Gpu::new(dev));
    if v.target.as_ref().is_none_or(|t| t.size != size) {
        let old = v.target.as_ref().map(|t| t.id);
        v.target = Some(Target::new(g, dev, &mut rs.renderer.write(), size, old));
        v.drawn = None;
    }
    if !v.uploaded {
        if let Some(s) = &v.scene {
            v.geo = Geo::new(dev, &s.mesh);
        }
        v.uploaded = true;
        v.drawn = None;
    }
    if v.drawn != Some((v.cam, size)) {
        if let Some(t) = &v.target {
            let b = v.scene.as_ref().and_then(|s| s.bounds).unwrap_or([-50.0, -50.0, 0.0, 50.0, 50.0, 10.0]);
            let scene_r = ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2)).sqrt() / 2.0 + 50.0;
            let cam = v.cam;
            let eye = cam.eye();
            let aspect = size[0] as f32 / size[1].max(1) as f32;
            let (near, far) = ((cam.dist * 0.02).max(0.3), cam.dist * 4.0 + scene_r * 4.0);
            let fog_start = cam.dist * 2.5;
            let shot = Shot {
                view: look_at(eye, cam.target, [0.0, 0.0, 1.0]),
                proj: perspective(FOV, aspect, near, far),
                eye,
                // shadow map centred on what is looked at, covering the view around it
                focus: cam.target,
                shadow_r: scene_r.min(cam.dist * 1.6) + 10.0,
                fog: [fog_start, fog_start + scene_r * 3.0 + 300.0],
                ao_radius: (cam.dist * 0.02).clamp(0.6, 12.0),
                ao_fade: cam.dist * 1.5,
            };
            let sky = r3::SKY.map(|c| c as f64);
            g.render(dev, &rs.queue, t, &v.geo, &shot, &Opts { shadows: !v.shadows_off, edges: !v.edges_off, ao: !v.ao_off, clear: [sky[0], sky[1], sky[2], 1.0] });
        }
        v.drawn = Some((v.cam, size));
    }
    if let Some(t) = &v.target {
        ui.painter().image(t.id, rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
    // status line over the view
    if let Some(s) = &v.scene {
        let mut note = format!("{} bâtiments, {} parties · {:.0} ms", s.buildings, s.parts, v.millis);
        if s.capped {
            note.push_str(&format!(" · limité à {}", b3d::MAX_PRIMITIVES));
        }
        let font = egui::FontId::proportional(11.0);
        let pos = rect.left_bottom() + Vec2::new(6.0, -6.0);
        let g = ui.painter().layout_no_wrap(note, font, egui::Color32::from_rgb(40, 44, 50));
        ui.painter().rect_filled(Rect::from_min_size(pos - Vec2::new(3.0, g.size().y + 2.0), g.size() + Vec2::new(6.0, 4.0)), 3.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 170));
        ui.painter().galley(pos - Vec2::new(0.0, g.size().y), g, egui::Color32::BLACK);
    }
    resp.on_hover_text("Glisser : tourner · clic droit ou Maj+glisser : déplacer · molette : zoom · clic : sélectionner · double-clic : cadrer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_projection() {
        let (sun, sr) = (norm(r3::SUN), 100.0f32);
        let target = [0.0f32, 0.0, 0.0];
        let l_eye = [sun[0] * sr * 2.0, sun[1] * sr * 2.0, sun[2] * sr * 2.0];
        let light = r3::mul(&r3::ortho(-sr, sr, -sr, sr, 0.1, sr * 4.0), &look_at(l_eye, target, [0.0, 0.0, 1.0]));
        let proj = |p: [f32; 3]| -> [f32; 3] {
            let c: Vec<f32> = (0..4).map(|r| (0..3).map(|k| light[k][r] * p[k]).sum::<f32>() + light[3][r]).collect();
            [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
        };
        let ground = [10.0, 10.0, 0.0];
        let roof = [10.0 + sun[0] * 20.0, 10.0 + sun[1] * 20.0, sun[2] * 20.0];
        let (g, r) = (proj(ground), proj(roof));
        eprintln!("ground {g:?} roof {r:?}");
        assert!((g[0] - r[0]).abs() < 1e-4 && (g[1] - r[1]).abs() < 1e-4);
        assert!(r[2] < g[2] && g[2] < 1.0 && r[2] > 0.0);
    }

    #[test]
    fn projection_maps_target_to_centre() {
        let cam = Camera::default();
        let m = r3::mul(&perspective(FOV, 1.5, 1.0, 1000.0), &look_at(cam.eye(), cam.target, [0.0, 0.0, 1.0]));
        let p = [cam.target[0], cam.target[1], cam.target[2], 1.0];
        let clip: Vec<f32> = (0..4).map(|r| (0..4).map(|k| m[k][r] * p[k]).sum()).collect();
        assert!((clip[0] / clip[3]).abs() < 1e-4 && (clip[1] / clip[3]).abs() < 1e-4);
        let z = clip[2] / clip[3];
        assert!(z > 0.0 && z < 1.0, "{z}");
        // a triangle in front of the eye is hit, along the view direction
        let tri = [-1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(ray_hit(&tri, [0.0, 0.0, 10.0], [0.0, 0.0, -1.0], 1).map(|h| h.1), Some(0));
    }
}
