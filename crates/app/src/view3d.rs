//! 3D view of the buildings (Simple 3D Buildings, geometry from the b3d crate): rendered with wgpu into an
//! offscreen texture shown in the "3D View" panel. MSAA, sun shadows (PCF shadow map), feature edges, orbit
//! camera. Rendered on demand only: when the scene, the camera or the size changes.
//!
//! Mouse: drag to orbit, right or middle drag (or Shift+drag) to pan, wheel to zoom, click to select the
//! building in the 2D map, double-click to frame the selection.

use crate::app::App;
use crate::navigation::Navigation;
use crate::render3d::{self as r3, GpuMesh, RenderOptions, RenderTarget, Renderer3d, Viewpoint, cross, dot, look_at, normalize, perspective, subtract};
use b3d::{Scene, SceneBuilder};
use egui::{Rect, Sense, Ui, Vec2};
use osm::Primitive;

pub(crate) const FIELD_OF_VIEW: f32 = 40.0 * std::f32::consts::PI / 180.0;

/// Orbit camera; scene coordinates are local metres, x east, y north, z up.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Camera {
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) distance: f32,
    pub(crate) target: [f32; 3],
}

impl Default for Camera {
    fn default() -> Self {
        // from the south-east: the sun (south-west) lights the scene from the side, shadows stay visible
        Camera { yaw: 40f32.to_radians(), pitch: 32f32.to_radians(), distance: 120.0, target: [0.0; 3] }
    }
}

impl Camera {
    /// (right, up, forward) unit vectors; yaw 0 looks north from the south.
    pub(crate) fn basis(&self) -> [[f32; 3]; 3] {
        let (cos_pitch, sin_pitch) = (self.pitch.cos(), self.pitch.sin());
        let forward = [-cos_pitch * self.yaw.sin(), cos_pitch * self.yaw.cos(), -sin_pitch];
        let right = normalize(cross(forward, [0.0, 0.0, 1.0]));
        [right, cross(right, forward), forward]
    }

    /// Turns around the target as the scene is dragged by `drag` points.
    pub(crate) fn orbit(&mut self, drag: Vec2) {
        self.yaw -= drag.x * 0.008;
        self.pitch = (self.pitch + drag.y * 0.008).clamp(2f32.to_radians(), 89f32.to_radians());
    }

    /// Moves the scene by `drag` points, in a view `view_height` points high.
    pub(crate) fn pan(&mut self, drag: Vec2, view_height: f32) {
        let metres_per_point = 2.0 * self.distance * (FIELD_OF_VIEW / 2.0).tan() / view_height.max(1.0);
        let [right, up, _] = self.basis();
        for i in 0..3 {
            self.target[i] += (-drag.x * right[i] + drag.y * up[i]) * metres_per_point;
        }
        self.target[2] = self.target[2].max(0.0);
    }

    /// Wheel and trackpad: two fingers orbit, or pan with Shift; pinch and wheel zoom; a twist turns the scene
    /// with the fingers. `dragging`: the pointer is holding something, that two fingers must not move.
    pub(crate) fn navigate(&mut self, navigation: &Navigation, shift: bool, dragging: bool, view_height: f32, max_distance: f32) {
        if !dragging {
            if shift {
                self.pan(navigation.scroll, view_height);
            } else {
                self.orbit(navigation.scroll);
            }
            self.yaw += navigation.twist;
        }
        let notches = navigation.wheel_notches as f32 + navigation.scrolled_notches;
        if notches != 0.0 || navigation.pinch != 0.0 {
            self.distance = (self.distance * 1.15f32.powf(-notches) * 2f32.powf(-navigation.pinch)).clamp(2.0, max_distance);
        }
    }

    pub(crate) fn eye(&self) -> [f32; 3] {
        let forward = self.basis()[2];
        [self.target[0] - forward[0] * self.distance, self.target[1] - forward[1] * self.distance, self.target[2] - forward[2] * self.distance]
    }
}

/// What the scene was built from: rebuilt when any of it changes.
#[derive(PartialEq)]
struct SceneKey {
    layer: String,
    /// Bumped by every edit, so a moved node shows at once.
    data_version: u64,
    any_part_hides_outline: bool,
    selection: Vec<Primitive>,
    /// Mercator box the buildings were taken from (`area_to_build`).
    area: [f64; 4],
    preview: Option<(Vec<Primitive>, crate::building3d::Tags)>,
}

#[derive(Default)]
pub struct View3d {
    builder: SceneBuilder,
    scene: Option<Scene>,
    scene_key: Option<SceneKey>,
    renderer: Option<Renderer3d>,
    gpu_mesh: GpuMesh,
    render_target: Option<RenderTarget>,
    /// Roof thumbnails: cache key, size, pictures.
    thumbnail_cache: Option<(u64, [u32; 2], Vec<RenderTarget>)>,
    camera: Camera,
    /// Camera and size of the last render.
    last_render: Option<(Camera, [u32; 2])>,
    mesh_uploaded: bool,
    camera_framed: bool,
    /// 2D view (centre, zoom step) the camera last followed.
    followed_map_view: Option<([f64; 2], f64)>,
    pub shadows_off: bool,
    pub edges_off: bool,
    pub ao_off: bool,
    /// The shown imagery drawn on the ground.
    pub ground_imagery: bool,
    /// What the ground texture was asked for: source, ground square (Mercator, 50 m steps), offset (cm).
    ground_key: Option<(String, [i64; 4], [i64; 2])>,
    /// Ground picture being assembled, with the local frame it is for.
    ground_pending: Option<(std::sync::mpsc::Receiver<Option<(Vec<u8>, [u32; 2], [f64; 4])>>, b3d::mesher::Local)>,
    build_millis: f32,
}

/// Area to build the scene for: the one already built while it holds the visible area, so panning only moves the
/// camera; else the visible area and half of it more on each side. After a zoom in, a built area more than four
/// times as wide as the view is given up: its far buildings would be drawn for nothing.
fn area_to_build(built: Option<[f64; 4]>, visible: [f64; 4]) -> [f64; 4] {
    let (width, height) = (visible[2] - visible[0], visible[3] - visible[1]);
    let still_good = |area: &[f64; 4]| area[0] <= visible[0] && area[1] <= visible[1] && area[2] >= visible[2] && area[3] >= visible[3] && area[2] - area[0] <= width * 4.0;
    built.filter(still_good).unwrap_or([visible[0] - width / 2.0, visible[1] - height / 2.0, visible[2] + width / 2.0, visible[3] + height / 2.0])
}

impl View3d {
    pub fn any_part_hides_outline(&self) -> bool {
        self.builder.any_part_hides_outline
    }

    fn rebuild(&mut self, app_layer: &crate::app::Layer, area: [f64; 4], preview: Option<(&[Primitive], &[(String, Option<String>)])>) -> bool {
        let area = area_to_build(self.scene_key.as_ref().map(|key| key.area), area);
        let key = SceneKey {
            layer: app_layer.uid.clone(),
            data_version: app_layer.dataset.version,
            any_part_hides_outline: self.builder.any_part_hides_outline,
            selection: app_layer.selection.clone(),
            area,
            preview: preview.map(|(prims, tags)| (prims.to_vec(), tags.to_vec())),
        };
        if self.scene_key.as_ref() == Some(&key) {
            return false;
        }
        let build_start = std::time::Instant::now();
        let scene = self.builder.build(&app_layer.uid, &app_layer.dataset, area, &app_layer.selection, preview);
        self.build_millis = build_start.elapsed().as_secs_f32() * 1000.0;
        self.scene = Some(scene);
        self.scene_key = Some(key);
        self.mesh_uploaded = false;
        true
    }

    /// Camera framing a box [minx, miny, minz, maxx, maxy, maxz], keeping the angles.
    fn fit(&mut self, bounds: [f32; 6]) {
        self.camera.target = [(bounds[0] + bounds[3]) / 2.0, (bounds[1] + bounds[4]) / 2.0, (bounds[2] + bounds[5]) / 4.0];
        let radius = ((bounds[3] - bounds[0]).powi(2) + (bounds[4] - bounds[1]).powi(2) + (bounds[5] - bounds[2]).powi(2)).sqrt() / 2.0;
        self.camera.distance = (radius / (FIELD_OF_VIEW / 2.0).sin() * 0.9).max(8.0);
    }

    /// Pictures of meshes (same look as the view, transparent background), rendered again when `key` or the
    /// size changes; their egui textures, in order.
    pub fn thumbnails(&mut self, render_state: &egui_wgpu::RenderState, key: u64, size: [u32; 2], meshes: impl FnOnce() -> Vec<b3d::Mesh>) -> Vec<egui::TextureId> {
        if let Some((cached_key, cached_size, targets)) = &self.thumbnail_cache
            && *cached_key == key
            && *cached_size == size
        {
            return targets.iter().map(|target| target.texture_id).collect();
        }
        let device = &render_state.device;
        let renderer = self.renderer.get_or_insert_with(|| Renderer3d::new(device));
        let meshes = meshes();
        let mut reusable_ids: Vec<egui::TextureId> = self.thumbnail_cache.take().map(|cache| cache.2.into_iter().map(|target| target.texture_id).collect()).unwrap_or_default();
        let mut targets = Vec::new();
        for mesh in &meshes {
            let reused_id = if reusable_ids.is_empty() { None } else { Some(reusable_ids.remove(0)) };
            let target = RenderTarget::new(renderer, device, &mut render_state.renderer.write(), size, reused_id);
            if let Some(viewpoint) = thumbnail_viewpoint(mesh, size) {
                let options = RenderOptions { shadows: true, edges: true, ao: true, clear_color: [0.0; 4], imagery_on_tops: false };
                renderer.render(device, &render_state.queue, &target, &GpuMesh::new(device, mesh), &viewpoint, &options);
            }
            targets.push(target);
        }
        for unused_id in reusable_ids {
            render_state.renderer.write().free_texture(&unused_id);
        }
        let ids = targets.iter().map(|target| target.texture_id).collect();
        self.thumbnail_cache = Some((key, size, targets));
        ids
    }
}

/// Seen from the south-east like the view, orthographic, framed on the mesh.
fn thumbnail_viewpoint(mesh: &b3d::Mesh, size: [u32; 2]) -> Option<Viewpoint> {
    let bounds = mesh.bounds()?;
    let center = [(bounds[0] + bounds[3]) / 2.0, (bounds[1] + bounds[4]) / 2.0, (bounds[2] + bounds[5]) / 2.0];
    let camera = Camera { yaw: 40f32.to_radians(), pitch: 30f32.to_radians(), distance: 1.0, target: center };
    let [right, up, forward] = camera.basis();
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    let mut depth = 0f32;
    for vertex in mesh.tri.chunks_exact(b3d::TRI_STRIDE) {
        let offset = subtract([vertex[0], vertex[1], vertex[2]], center);
        (min_x, max_x) = (min_x.min(dot(offset, right)), max_x.max(dot(offset, right)));
        (min_y, max_y) = (min_y.min(dot(offset, up)), max_y.max(dot(offset, up)));
        depth = depth.max(dot(offset, forward).abs());
    }
    let aspect = size[0] as f32 / size[1].max(1) as f32;
    // 6 % margin, aspect kept
    let (mut half_width, mut half_height) = ((max_x - min_x) / 2.0 * 1.06, (max_y - min_y) / 2.0 * 1.06);
    if half_width / half_height > aspect { half_height = half_width / aspect } else { half_width = half_height * aspect }
    let (mid_x, mid_y) = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    let back = depth + 10.0;
    let eye = [center[0] - forward[0] * back, center[1] - forward[1] * back, center[2] - forward[2] * back];
    let radius = ((bounds[3] - bounds[0]).powi(2) + (bounds[4] - bounds[1]).powi(2) + (bounds[5] - bounds[2]).powi(2)).sqrt() / 2.0;
    Some(Viewpoint {
        view: look_at(eye, center, [0.0, 0.0, 1.0]),
        proj: r3::ortho(mid_x - half_width, mid_x + half_width, mid_y - half_height, mid_y + half_height, 0.1, back * 2.0 + 10.0),
        eye,
        focus: center,
        shadow_radius: radius + 2.0,
        fog: [1e9, 2e9],
        ao_radius: (radius * 0.08).clamp(0.6, 6.0),
        ao_fade: 1e9,
    })
}

/// Nearest of the first `triangle_count` triangles hit by the ray (Möller–Trumbore): (distance, triangle index).
pub(crate) fn ray_hit(triangles: &[f32], origin: [f32; 3], direction: [f32; 3], triangle_count: usize) -> Option<(f32, usize)> {
    let mut nearest: Option<(f32, usize)> = None;
    for triangle in 0..triangle_count {
        let corner = |k: usize| {
            let i = (triangle * 3 + k) * b3d::TRI_STRIDE;
            [triangles[i], triangles[i + 1], triangles[i + 2]]
        };
        let (a, b, c) = (corner(0), corner(1), corner(2));
        let (edge1, edge2) = (subtract(b, a), subtract(c, a));
        let p = cross(direction, edge2);
        let determinant = dot(edge1, p);
        if determinant.abs() < 1e-9 {
            continue;
        }
        let inverse_determinant = 1.0 / determinant;
        let from_a = subtract(origin, a);
        let u = dot(from_a, p) * inverse_determinant;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = cross(from_a, edge1);
        let v = dot(direction, q) * inverse_determinant;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let distance = dot(edge2, q) * inverse_determinant;
        if distance > 0.0 && nearest.is_none_or(|best| distance < best.0) {
            nearest = Some((distance, triangle));
        }
    }
    nearest
}

// ---------- panel ----------

pub fn panel(app: &mut App, ui: &mut Ui, height: f32) {
    // everything is drawn inside this one rect: a widget added below it would make a window that sizes the view
    // from its own height grow without end
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height.max(120.0)), Sense::click_and_drag());
    let centered_note = |ui: &Ui, text: &str| {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(12.0), crate::theme::WEAK);
    };
    let Some(render_state) = app.render_state.clone() else { return centered_note(ui, i18n::tr!("3D view unavailable (no wgpu renderer)")) };
    let Some(layer_index) = app.active else {
        return centered_note(ui, i18n::tr!("No layer"));
    };
    // the buildings in and around the 2D view, plus the selection's
    let area = app.view.visible();
    let preview = app.editor3d.live(ui.ctx().cumulative_frame_nr());
    let view3d = &mut app.view3d;
    if view3d.rebuild(&app.layers[layer_index], area, preview) && !view3d.camera_framed {
        if let Some(bounds) = view3d.scene.as_ref().and_then(|scene| scene.bounds) {
            view3d.fit(bounds);
            view3d.camera_framed = true;
        }
    }
    // the camera follows the 2D map when it moves
    let map_view = (app.view.center, app.view.zoom_step);
    if view3d.followed_map_view != Some(map_view) {
        if view3d.followed_map_view.is_some() {
            if let Some(local) = view3d.builder.local {
                let map_center = local.of(app.view.center);
                view3d.camera.target = [map_center[0] as f32, map_center[1] as f32, view3d.camera.target[2]];
            }
        }
        view3d.followed_map_view = Some(map_view);
    }
    // input
    let (drag, shift) = (response.drag_delta(), ui.input(|input| input.modifiers.shift));
    if response.dragged_by(egui::PointerButton::Primary) && !shift {
        view3d.camera.orbit(drag);
    } else if response.dragged_by(egui::PointerButton::Secondary) || response.dragged_by(egui::PointerButton::Middle) || (response.dragged() && shift) {
        view3d.camera.pan(drag, rect.height());
    }
    let mut double_tap = false;
    if response.hovered() {
        let navigation = Navigation::read(ui);
        view3d.camera.navigate(&navigation, shift, response.dragged(), rect.height(), 50_000.0);
        double_tap = navigation.double_tap;
    }
    if response.double_clicked() || double_tap {
        if let Some(bounds) = view3d.scene.as_ref().and_then(|scene| scene.focus.or(scene.bounds)) {
            view3d.fit(bounds);
        }
    } else if response.clicked() {
        if let (Some(pointer), Some(scene)) = (response.interact_pointer_pos(), view3d.scene.as_ref()) {
            // pointer in normalized device coordinates, y up
            let (ndc_x, ndc_y) = ((pointer.x - rect.center().x) / (rect.width() / 2.0), (rect.center().y - pointer.y) / (rect.height() / 2.0));
            let [right, up, forward] = view3d.camera.basis();
            let (half_fov_tan, aspect) = ((FIELD_OF_VIEW / 2.0).tan(), rect.width() / rect.height().max(1.0));
            let ray_direction = normalize([0, 1, 2].map(|i| forward[i] + right[i] * ndc_x * half_fov_tan * aspect + up[i] * ndc_y * half_fov_tan));
            // triangles past the last building's range belong to no building
            let building_triangles = scene.start.last().copied().unwrap_or(0) as usize;
            let hit = ray_hit(&scene.mesh.tri, view3d.camera.eye(), ray_direction, building_triangles).and_then(|(_, triangle)| scene.owner_of(triangle as u32));
            let layer = &mut app.layers[layer_index];
            match hit {
                Some(prim) => layer.selection = vec![prim],
                None => layer.selection.clear(),
            }
        }
    }
    let view3d = &mut app.view3d;
    let pixels_per_point = ui.ctx().pixels_per_point();
    let size = [(rect.width() * pixels_per_point).round().max(1.0) as u32, (rect.height() * pixels_per_point).round().max(1.0) as u32];
    let device = &render_state.device;
    let renderer = view3d.renderer.get_or_insert_with(|| Renderer3d::new(device));
    if view3d.render_target.as_ref().is_none_or(|target| target.size != size) {
        let reused_id = view3d.render_target.as_ref().map(|target| target.texture_id);
        view3d.render_target = Some(RenderTarget::new(renderer, device, &mut render_state.renderer.write(), size, reused_id));
        view3d.last_render = None;
    }
    // imagery on the ground: asked again when the ground square, the source or its offset change
    let ground_source = app.imagery.active_source().map(|source| (source.id.clone(), app.imagery.offset(&source.id)));
    match (view3d.ground_imagery, view3d.builder.local, ground_source) {
        (true, Some(local), Some((source_id, offset))) => {
            let square = b3d::ground_square(view3d.scene.as_ref().and_then(|scene| scene.bounds));
            let (south_west, north_east) = (local.merc([square[0], square[1]]), local.merc([square[2], square[3]]));
            let bbox = [south_west[0], south_west[1], north_east[0], north_east[1]];
            let key = (source_id, bbox.map(|value| (value / 50.0).round() as i64), offset.map(|metres| (metres * 100.0).round() as i64));
            if view3d.ground_key.as_ref() != Some(&key) {
                view3d.ground_key = Some(key);
                view3d.ground_pending = app.imagery.compose_area(bbox, 2048).map(|receiver| (receiver, local));
            }
        }
        _ if view3d.ground_key.is_some() => {
            (view3d.ground_key, view3d.ground_pending) = (None, None);
            renderer.set_ground(device, &render_state.queue, None);
            view3d.last_render = None;
        }
        _ => {}
    }
    if let Some((receiver, local)) = &view3d.ground_pending {
        match receiver.try_recv() {
            Ok(picture) => {
                if let Some((pixels, picture_size, covered)) = picture {
                    let (min, max) = (local.of([covered[0], covered[1]]), local.of([covered[2], covered[3]]));
                    let rect = [min[0] as f32, min[1] as f32, (max[0] - min[0]) as f32, (max[1] - min[1]) as f32];
                    renderer.set_ground(device, &render_state.queue, Some((&pixels, picture_size, rect)));
                }
                view3d.ground_pending = None;
                view3d.last_render = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => view3d.ground_pending = None,
        }
    }
    if !view3d.mesh_uploaded {
        if let Some(scene) = &view3d.scene {
            view3d.gpu_mesh = GpuMesh::new(device, &scene.mesh);
        }
        view3d.mesh_uploaded = true;
        view3d.last_render = None;
    }
    if view3d.last_render != Some((view3d.camera, size)) {
        if let Some(target) = &view3d.render_target {
            let bounds = view3d.scene.as_ref().and_then(|scene| scene.bounds).unwrap_or([-50.0, -50.0, 0.0, 50.0, 50.0, 10.0]);
            let scene_radius = ((bounds[3] - bounds[0]).powi(2) + (bounds[4] - bounds[1]).powi(2)).sqrt() / 2.0 + 50.0;
            let camera = view3d.camera;
            let eye = camera.eye();
            let aspect = size[0] as f32 / size[1].max(1) as f32;
            let (near, far) = ((camera.distance * 0.02).max(0.3), camera.distance * 4.0 + scene_radius * 4.0);
            let fog_start = camera.distance * 2.5;
            let viewpoint = Viewpoint {
                view: look_at(eye, camera.target, [0.0, 0.0, 1.0]),
                proj: perspective(FIELD_OF_VIEW, aspect, near, far),
                eye,
                // shadow map centred on what is looked at, covering the view around it
                focus: camera.target,
                shadow_radius: scene_radius.min(camera.distance * 1.6) + 10.0,
                fog: [fog_start, fog_start + scene_radius * 3.0 + 300.0],
                ao_radius: (camera.distance * 0.02).clamp(0.6, 12.0),
                ao_fade: camera.distance * 1.5,
            };
            let sky = r3::SKY.map(|channel| channel as f64);
            let options = RenderOptions { shadows: !view3d.shadows_off, edges: !view3d.edges_off, ao: !view3d.ao_off, clear_color: [sky[0], sky[1], sky[2], 1.0], imagery_on_tops: false };
            renderer.render(device, &render_state.queue, target, &view3d.gpu_mesh, &viewpoint, &options);
        }
        view3d.last_render = Some((view3d.camera, size));
    }
    if let Some(target) = &view3d.render_target {
        ui.painter().image(target.texture_id, rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
    // status line over the view
    if let Some(scene) = &view3d.scene {
        let mut status = i18n::tr!(
            "{buildings} buildings, {parts} parts · {millis} ms",
            buildings = scene.buildings,
            parts = scene.parts,
            millis = format!("{:.0}", view3d.build_millis)
        );
        if scene.capped {
            status.push_str(" · ");
            status.push_str(&i18n::tr!("capped at {count}", count = b3d::MAX_PRIMITIVES));
        }
        let font = egui::FontId::proportional(11.0);
        let position = rect.left_bottom() + Vec2::new(6.0, -6.0);
        let galley = ui.painter().layout_no_wrap(status, font, egui::Color32::from_rgb(40, 44, 50));
        ui.painter().rect_filled(Rect::from_min_size(position - Vec2::new(3.0, galley.size().y + 2.0), galley.size() + Vec2::new(6.0, 4.0)), 3.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 170));
        ui.painter().galley(position - Vec2::new(0.0, galley.size().y), galley, egui::Color32::BLACK);
    }
    // two-state icon buttons over the view, their text on hover; drawn with ui.interact, so they take no room
    // in the panel and the view keeps its one rect (see the top of `panel`)
    let button_size = 24.0;
    let bar = Rect::from_min_size(rect.left_top() + Vec2::new(6.0, 6.0), Vec2::new(button_size * 4.0 + 10.0, button_size + 4.0));
    ui.painter().rect_filled(bar, 4.0, egui::Color32::from_rgba_unmultiplied(30, 32, 36, 210));
    let button_rect = |index: f32| Rect::from_min_size(bar.left_top() + Vec2::new(2.0 + index * (button_size + 2.0), 2.0), Vec2::splat(button_size));
    let outlines_tooltip = format!("{}\n{}", i18n::tr!("Hide outlines with any part"), i18n::tr!("Normally an outline is hidden only when its parts cover it entirely"));
    if crate::icons::button_at(ui, button_rect(0.0), ui.id().with("hide_outlines"), crate::icons::icon!("hide-outlines"), &outlines_tooltip, true, view3d.builder.any_part_hides_outline).clicked() {
        view3d.builder.any_part_hides_outline = !view3d.builder.any_part_hides_outline;
    }
    if crate::icons::button_at(ui, button_rect(1.0), ui.id().with("hide_edges"), crate::icons::icon!("hide-edges"), i18n::tr!("Hide edges"), true, view3d.edges_off).clicked() {
        view3d.edges_off = !view3d.edges_off;
        // the scene and the camera did not change: render again for the new look
        view3d.last_render = None;
        ui.ctx().request_repaint();
    }
    if crate::icons::button_at(ui, button_rect(2.0), ui.id().with("hide_shadows"), crate::icons::icon!("hide-shadows"), i18n::tr!("Hide shadows"), true, view3d.shadows_off).clicked() {
        view3d.shadows_off = !view3d.shadows_off;
        view3d.last_render = None;
        ui.ctx().request_repaint();
    }
    let ground_tooltip = format!("{}\n{}", i18n::tr!("Imagery on the ground"), i18n::tr!("The background shown on the map, under the buildings"));
    if crate::icons::button_at(ui, button_rect(3.0), ui.id().with("ground_imagery"), crate::icons::icon!("imagery"), &ground_tooltip, true, view3d.ground_imagery).clicked() {
        view3d.ground_imagery = !view3d.ground_imagery;
        ui.ctx().request_repaint();
    }
    response.on_hover_text(if cfg!(target_os = "macos") {
        i18n::tr!("Drag or two fingers: rotate · with Shift: pan · pinch or wheel: zoom · click: select · double-click: frame")
    } else {
        i18n::tr!("Drag: rotate · right button or Shift+drag: pan · wheel: zoom · click: select · double-click: frame")
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_follows_the_fingers() {
        let camera = Camera { yaw: 0.0, pitch: 45f32.to_radians(), distance: 100.0, target: [0.0; 3] };
        // where a point of the scene shows: rightwards and upwards of the target
        let shown_at = |camera: &Camera, point: [f32; 3]| {
            let [right, up, _] = camera.basis();
            let from_target = subtract(point, camera.target);
            [dot(from_target, right), dot(from_target, up)]
        };
        let navigate = |navigation: Navigation, shift| {
            let mut moved = camera;
            moved.navigate(&navigation, shift, false, 500.0, 1000.0);
            moved
        };
        let (near, north) = ([0.0, -10.0, 0.0], [0.0, 10.0, 0.0]);
        // fingers to the right: the near side goes right, or the whole scene with Shift
        let to_the_right = Navigation { scroll: Vec2::new(20.0, 0.0), ..Default::default() };
        assert!(shown_at(&navigate(to_the_right, false), near)[0] > 0.1);
        assert!(shown_at(&navigate(to_the_right, true), [0.0; 3])[0] > 0.1);
        // a clockwise twist sends the north to the right
        assert!(shown_at(&navigate(Navigation { twist: 0.3, ..Default::default() }, false), north)[0] > 0.1);
        assert_eq!(navigate(Navigation { pinch: 1.0, ..Default::default() }, false).distance, 50.0);
    }

    #[test]
    fn small_pans_keep_the_built_area() {
        let built = area_to_build(None, [0.0, 0.0, 100.0, 60.0]);
        assert_eq!(built, [-50.0, -30.0, 150.0, 90.0]);
        assert_eq!(area_to_build(Some(built), [40.0, 20.0, 140.0, 80.0]), built);
        assert_eq!(area_to_build(Some(built), [60.0, 0.0, 160.0, 60.0]), [10.0, -30.0, 210.0, 90.0]);
        // zoomed in: only what is around the view
        assert_eq!(area_to_build(Some(built), [0.0, 0.0, 20.0, 12.0]), [-10.0, -6.0, 30.0, 18.0]);
    }

    #[test]
    fn light_projection() {
        let (sun, shadow_radius) = (normalize(r3::SUN), 100.0f32);
        let target = [0.0f32, 0.0, 0.0];
        let light_eye = [sun[0] * shadow_radius * 2.0, sun[1] * shadow_radius * 2.0, sun[2] * shadow_radius * 2.0];
        let light = r3::mat_mul(&r3::ortho(-shadow_radius, shadow_radius, -shadow_radius, shadow_radius, 0.1, shadow_radius * 4.0), &look_at(light_eye, target, [0.0, 0.0, 1.0]));
        let project = |point: [f32; 3]| -> [f32; 3] {
            let clip: Vec<f32> = (0..4).map(|row| (0..3).map(|k| light[k][row] * point[k]).sum::<f32>() + light[3][row]).collect();
            [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]]
        };
        let ground = [10.0, 10.0, 0.0];
        let roof = [10.0 + sun[0] * 20.0, 10.0 + sun[1] * 20.0, sun[2] * 20.0];
        let (ground_ndc, roof_ndc) = (project(ground), project(roof));
        eprintln!("ground {ground_ndc:?} roof {roof_ndc:?}");
        assert!((ground_ndc[0] - roof_ndc[0]).abs() < 1e-4 && (ground_ndc[1] - roof_ndc[1]).abs() < 1e-4);
        assert!(roof_ndc[2] < ground_ndc[2] && ground_ndc[2] < 1.0 && roof_ndc[2] > 0.0);
    }

    #[test]
    fn projection_maps_target_to_centre() {
        let camera = Camera::default();
        let view_projection = r3::mat_mul(&perspective(FIELD_OF_VIEW, 1.5, 1.0, 1000.0), &look_at(camera.eye(), camera.target, [0.0, 0.0, 1.0]));
        let target = [camera.target[0], camera.target[1], camera.target[2], 1.0];
        let clip: Vec<f32> = (0..4).map(|row| (0..4).map(|k| view_projection[k][row] * target[k]).sum()).collect();
        assert!((clip[0] / clip[3]).abs() < 1e-4 && (clip[1] / clip[3]).abs() < 1e-4);
        let depth = clip[2] / clip[3];
        assert!(depth > 0.0 && depth < 1.0, "{depth}");
        // a triangle in front of the eye is hit, along the view direction
        let triangle = [-1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(ray_hit(&triangle, [0.0, 0.0, 10.0], [0.0, 0.0, -1.0], 1).map(|hit| hit.1), Some(0));
    }
}
