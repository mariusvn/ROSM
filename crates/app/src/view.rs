//! Map view: centre in Mercator metres and a stepped zoom like JOSM (one wheel notch = one step).

use egui::{Pos2, Rect};

/// Mercator metres per point at zoom step 0 (one 256-pt tile covers the world).
const BASE: f64 = 2.0 * std::f64::consts::PI * osm::R / 256.0;
/// Two steps per tile level: each step is ×√2, even steps are tile levels (sharp imagery).
pub const STEPS_PER_LEVEL: i32 = 2;
pub const MAX_STEP: i32 = 24 * STEPS_PER_LEVEL;

#[derive(Clone)]
pub struct View {
    pub center: [f64; 2],
    pub step: i32,
    pub rect: Rect,
    pub ppp: f32,
}

impl Default for View {
    fn default() -> Self {
        View { center: osm::to_merc(46.5, 2.5), step: 6 * STEPS_PER_LEVEL, rect: Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0)), ppp: 1.0 }
    }
}

impl View {
    /// Mercator metres per point.
    pub fn mpp(&self) -> f64 {
        BASE * 2f64.powf(-(self.step as f64) / STEPS_PER_LEVEL as f64)
    }

    pub fn to_screen(&self, p: [f64; 2]) -> Pos2 {
        let m = self.mpp();
        let c = self.rect.center();
        Pos2::new(c.x + ((p[0] - self.center[0]) / m) as f32, c.y - ((p[1] - self.center[1]) / m) as f32)
    }

    pub fn to_merc(&self, s: Pos2) -> [f64; 2] {
        let m = self.mpp();
        let c = self.rect.center();
        [self.center[0] + (s.x - c.x) as f64 * m, self.center[1] - (s.y - c.y) as f64 * m]
    }

    /// Zooms by `steps`, keeping the point under `anchor` fixed.
    pub fn zoom_at(&mut self, steps: i32, anchor: Pos2) {
        let before = self.to_merc(anchor);
        self.step = (self.step + steps).clamp(0, MAX_STEP);
        let after = self.to_merc(anchor);
        self.center[0] += before[0] - after[0];
        self.center[1] += before[1] - after[1];
    }

    pub fn pan_points(&mut self, d: egui::Vec2) {
        let m = self.mpp();
        self.center[0] -= d.x as f64 * m;
        self.center[1] += d.y as f64 * m;
    }

    /// Largest zoom step that shows the whole box.
    pub fn fit(&mut self, b: [f64; 4]) {
        self.center = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
        let (w, h) = ((b[2] - b[0]).max(1.0), (b[3] - b[1]).max(1.0));
        let need = (w / self.rect.width() as f64).max(h / self.rect.height() as f64) * 1.1;
        self.step = ((BASE / need).log2() * STEPS_PER_LEVEL as f64).floor().clamp(0.0, 40.0) as i32;
    }

    /// Visible Mercator box [minx, miny, maxx, maxy].
    pub fn visible(&self) -> [f64; 4] {
        let a = self.to_merc(self.rect.left_bottom());
        let b = self.to_merc(self.rect.right_top());
        [a[0], a[1], b[0], b[1]]
    }

    /// Real-world metres per point at the view centre.
    pub fn metres_per_point(&self) -> f64 {
        self.mpp() / osm::merc_scale(self.center)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_anchor() {
        let mut v = View::default();
        v.step = 30;
        let a = Pos2::new(123.0, 77.0);
        let m = v.to_merc(a);
        v.zoom_at(3, a);
        let s = v.to_screen(m);
        assert!((s - a).length() < 1e-3);
    }
}
