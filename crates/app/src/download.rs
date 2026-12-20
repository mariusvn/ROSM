//! "Télécharger depuis OSM" dialog, as in JOSM: a small map on OpenStreetMap tiles where the area is
//! drawn with the mouse (or typed as coordinates), with the API size limit checked as it is drawn.

use crate::app::App;
use crate::theme as t;
use crate::view::View;
use egui::{Color32, Key, PointerButton, Rect, Sense, Stroke, StrokeKind, Vec2};

pub struct DownloadDialog {
    view: View,
    /// Mercator [minx, miny, maxx, maxy].
    bbox: Option<[f64; 4]>,
    drag_from: Option<[f64; 2]>,
    coords_tab: bool,
    /// WGS84 [minlon, minlat, maxlon, maxlat] being typed in the coordinates tab.
    typed: [f64; 4],
    zoom_after: bool,
}

fn to_wgs(b: [f64; 4]) -> [f64; 4] {
    let ((s, w), (n, e)) = (osm::to_latlon([b[0], b[1]]), osm::to_latlon([b[2], b[3]]));
    [w, s, e, n]
}

fn to_merc(g: [f64; 4]) -> [f64; 4] {
    let (a, b) = (osm::to_merc(g[1], g[0]), osm::to_merc(g[3], g[2]));
    [a[0], a[1], b[0], b[1]]
}

fn deg2(g: [f64; 4]) -> f64 {
    (g[2] - g[0]) * (g[3] - g[1])
}

/// "43,5980" with a French comma.
fn fr(x: f64) -> String {
    format!("{x:.4}").replace('.', ",")
}

impl App {
    pub fn open_download(&mut self) {
        let vis = self.view.visible();
        let g = to_wgs(vis);
        let bbox = (deg2(g) <= api::MAX_AREA).then_some(vis);
        let mut view = self.view.clone();
        // the small map starts a little further out, so the area shows with some context around it
        view.step = (view.step - 2).max(0);
        self.dl = Some(DownloadDialog { view, bbox, drag_from: None, coords_tab: false, typed: g, zoom_after: true });
    }

    pub fn download_dialog(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dl, Head, Kind};
        let Some(mut d) = self.dl.take() else { return };
        let mut go: Option<bool> = None;
        let mut close = false;
        let title = format!("Télécharger depuis {}", self.net.server.name);
        let into = self.layer().map(|l| l.name.clone());
        let (_, x) = dl::modal(ctx, "download", 720.0, Head::new(&title).icon(crate::icons::icon!("download"), dl::ICON_BLUE), |ui| {
            let ok = dl::body(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                if dl::seg(ui, &mut d.coords_tab, ["Carte", "Coordonnées"]) && d.coords_tab {
                    if let Some(b) = d.bbox {
                        d.typed = to_wgs(b);
                    }
                }
                if d.coords_tab {
                    egui::Grid::new("dl_coords").num_columns(4).spacing([10.0, 6.0]).show(ui, |ui| {
                        let f = |ui: &mut egui::Ui, label: &str, v: &mut f64, lim: f64| {
                            dl::label(ui, label);
                            ui.add(egui::DragValue::new(v).speed(0.0005).range(-lim..=lim).max_decimals(7).min_decimals(4));
                        };
                        f(ui, "Latitude min.", &mut d.typed[1], 85.0);
                        f(ui, "Longitude min.", &mut d.typed[0], 180.0);
                        ui.end_row();
                        f(ui, "Latitude max.", &mut d.typed[3], 85.0);
                        f(ui, "Longitude max.", &mut d.typed[2], 180.0);
                        ui.end_row();
                    });
                    let g = d.typed;
                    d.bbox = (g[2] > g[0] && g[3] > g[1]).then(|| to_merc(g));
                } else {
                    map(ui, self, &mut d);
                }
                // area check, as the API will do it
                let ok = match d.bbox.map(to_wgs) {
                    None => {
                        dl::hint(ui, "Glissez sur la carte pour choisir la zone.");
                        false
                    }
                    Some(g) => {
                        let fits = deg2(g) <= api::MAX_AREA;
                        // real surface, easier to judge than square degrees
                        let b = d.bbox.unwrap();
                        let k = osm::merc_scale([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0]);
                        let km2 = (b[2] - b[0]) * (b[3] - b[1]) / (k * k) / 1e6;
                        let km2 = if km2 < 10.0 { format!("{km2:.2}") } else { format!("{km2:.0}") }.replace('.', ",");
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            ui.label(egui::RichText::new(format!("{} {} – {} {}", fr(g[1]), fr(g[0]), fr(g[3]), fr(g[2]))).monospace().color(t::MENU_TEXT));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (src, c, msg) = if fits {
                                    (crate::icons::icon!("check"), dl::OK, format!("{km2} km², taille acceptée par le serveur"))
                                } else {
                                    (crate::icons::icon!("error"), dl::ICON_RED, format!("{km2} km², trop grande pour le serveur (0,25 degré² au plus)"))
                                };
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                crate::icons::paint(ui, src, r.center(), 12.0, c);
                                ui.colored_label(c, msg);
                            });
                        });
                        fits
                    }
                };
                ui.checkbox(&mut d.zoom_after, "Recentrer la vue sur la zone téléchargée");
                ok
            });
            dl::footer(ui, |ui| {
                if dl::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if dl::button(ui, "Dans un nouveau calque", Kind::Plain, ok).clicked() {
                    go = Some(true);
                }
                if dl::button(ui, "Télécharger", Kind::Primary, ok).clicked() {
                    go = Some(into.is_none());
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    dl::hint(ui, into.as_ref().map_or("Dans un nouveau calque".to_string(), |n| format!("Fusion dans « {n} »")));
                });
            });
        });
        match (go, d.bbox) {
            (Some(new_layer), Some(b)) => {
                if d.zoom_after {
                    self.view.fit(b);
                }
                self.download_area(ctx, to_wgs(b), new_layer);
            }
            _ if close || x => {}
            _ => self.dl = Some(d),
        }
    }
}

/// The small map: OpenStreetMap tiles, areas already downloaded in the active layer, the chosen area.
fn map(ui: &mut egui::Ui, app: &mut App, d: &mut DownloadDialog) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 300.0), Sense::click_and_drag());
    d.view.rect = rect;
    d.view.ppp = ui.ctx().pixels_per_point();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, t::MAP_BG);
    if let Some(osm) = app.imagery.sources.iter().position(|s| s.id == "osm") {
        app.imagery.draw(ui.ctx(), &painter, &d.view, osm, 1.0);
    }
    let screen = |v: &View, b: [f64; 4]| Rect::from_two_pos(v.to_screen([b[0], b[1]]), v.to_screen([b[2], b[3]]));
    if let Some(l) = app.layer() {
        for b in &l.ds.bounds {
            painter.rect(screen(&d.view, *b), 0.0, Color32::from_rgba_unmultiplied(90, 90, 90, 60), Stroke::new(1.0_f32, t::WEAK), StrokeKind::Middle);
        }
    }
    // navigation: secondary or middle drag pans, wheel zooms around the pointer
    if resp.dragged_by(PointerButton::Secondary) || resp.dragged_by(PointerButton::Middle) {
        d.view.pan_points(resp.drag_delta());
    }
    if let Some(at) = resp.hover_pos() {
        let steps: i32 = ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y.signum() as i32 } else { 0 }).sum());
        if steps != 0 {
            d.view.zoom_at(steps, at);
        }
    }
    // primary drag draws the area
    if resp.drag_started_by(PointerButton::Primary) {
        d.drag_from = resp.interact_pointer_pos().map(|p| d.view.to_merc(p));
    }
    if let (Some(a), Some(p), true) = (d.drag_from, resp.interact_pointer_pos(), resp.dragged_by(PointerButton::Primary)) {
        let b = d.view.to_merc(p);
        d.bbox = Some([a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])]);
    }
    if resp.drag_stopped() {
        d.drag_from = None;
    }
    if let Some(b) = d.bbox {
        let fits = deg2(to_wgs(b)) <= api::MAX_AREA;
        let c = if fits { t::ACCENT } else { t::ERROR };
        painter.rect(screen(&d.view, b), 0.0, c.gamma_multiply(0.18), Stroke::new(1.5_f32, c), StrokeKind::Middle);
    }
    // zoom buttons, top right, and the mouse help, bottom left
    let zb = Rect::from_min_size(rect.right_top() + Vec2::new(-32.0, 6.0), Vec2::new(26.0, 50.0));
    painter.rect(zb, 3.0, crate::dialog::BG, Stroke::new(1.0_f32, t::GROUP_SEP), StrokeKind::Inside);
    for (i, (src, step)) in [(crate::icons::icon!("zoom-in"), 1), (crate::icons::icon!("zoom-out"), -1)].into_iter().enumerate() {
        let r = Rect::from_min_size(zb.min + Vec2::new(2.0, 2.0 + 24.0 * i as f32), Vec2::splat(22.0));
        if crate::icons::button_at(ui, r, ui.id().with(("dl_zoom", i)), src, if step > 0 { "Zoom avant" } else { "Zoom arrière" }, true, false).clicked() {
            d.view.zoom_at(step, rect.center());
        }
    }
    let help = "Glisser : choisir la zone. Clic droit glissé : déplacer. Molette : zoom.";
    let g = painter.layout_no_wrap(help.into(), egui::FontId::proportional(11.0), t::STATUS_TEXT);
    let hr = Rect::from_min_size(rect.left_bottom() + Vec2::new(8.0, -6.0 - g.size().y - 4.0), g.size() + Vec2::new(12.0, 4.0));
    painter.rect_filled(hr, 2.0, Color32::from_rgba_unmultiplied(19, 21, 24, 217));
    painter.galley(hr.min + Vec2::new(6.0, 2.0), g, t::STATUS_TEXT);
    painter.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, crate::dialog::BOX_LINE), StrokeKind::Inside);
    painter.text(rect.right_bottom() - Vec2::new(6.0, 4.0), egui::Align2::RIGHT_BOTTOM, "© contributeurs OpenStreetMap", egui::FontId::proportional(10.0), t::WEAK);
    if resp.hovered() && d.drag_from.is_none() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
}
