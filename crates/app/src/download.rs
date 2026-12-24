//! "Download from OSM" dialog, as in JOSM: a small map (the server's own, else OpenStreetMap's) where the area is
//! drawn with the mouse (or typed as coordinates), with the API size limit checked as it is drawn.

use crate::app::App;
use crate::navigation::Navigation;
use crate::theme;
use crate::view::View;
use egui::{Color32, Key, PointerButton, Rect, Sense, Stroke, StrokeKind, Vec2};
use i18n::tr;

pub struct DownloadDialog {
    view: View,
    /// Mercator [minx, miny, maxx, maxy].
    bbox_mercator: Option<[f64; 4]>,
    /// Mercator point where the primary drag started.
    drag_start: Option<[f64; 2]>,
    coordinates_tab: bool,
    /// WGS84 [minlon, minlat, maxlon, maxlat] being typed in the coordinates tab.
    typed_bbox_wgs84: [f64; 4],
    zoom_after_download: bool,
    /// Name typed for a new bookmark.
    bookmark_name: String,
}

/// Bookmarks as saved: one per line, "name\tmin lon\tmin lat\tmax lon\tmax lat".
pub fn bookmarks_to_string(bookmarks: &[(String, [f64; 4])]) -> String {
    bookmarks.iter().map(|(name, b)| format!("{name}\t{}\t{}\t{}\t{}", b[0], b[1], b[2], b[3])).collect::<Vec<_>>().join("\n")
}

pub fn bookmarks_from_string(text: &str) -> Vec<(String, [f64; 4])> {
    text.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('\t').collect();
            let [name, min_lon, min_lat, max_lon, max_lat] = parts[..] else { return None };
            Some((name.to_string(), [min_lon.parse().ok()?, min_lat.parse().ok()?, max_lon.parse().ok()?, max_lat.parse().ok()?]))
        })
        .collect()
}

fn mercator_to_wgs84(bbox_mercator: [f64; 4]) -> [f64; 4] {
    let ((south, west), (north, east)) = (osm::mercator_to_latlon([bbox_mercator[0], bbox_mercator[1]]), osm::mercator_to_latlon([bbox_mercator[2], bbox_mercator[3]]));
    [west, south, east, north]
}

fn wgs84_to_mercator(bbox_wgs84: [f64; 4]) -> [f64; 4] {
    let (min_corner, max_corner) = (osm::latlon_to_mercator(bbox_wgs84[1], bbox_wgs84[0]), osm::latlon_to_mercator(bbox_wgs84[3], bbox_wgs84[2]));
    [min_corner[0], min_corner[1], max_corner[0], max_corner[1]]
}

fn area_square_degrees(bbox_wgs84: [f64; 4]) -> f64 {
    (bbox_wgs84[2] - bbox_wgs84[0]) * (bbox_wgs84[3] - bbox_wgs84[1])
}

impl App {
    pub fn open_download(&mut self) {
        if let Some(server_map) = self.server_map() {
            // it follows the edits: drawn again each time
            self.imagery.forget(&server_map.id);
        }
        let visible_bbox = self.view.visible();
        let visible_bbox_wgs84 = mercator_to_wgs84(visible_bbox);
        let bbox_mercator = (area_square_degrees(visible_bbox_wgs84) <= self.net.server.limits.area).then_some(visible_bbox);
        let mut view = self.view.clone();
        // the small map starts a little further out, so the area shows with some context around it
        view.zoom_step = (view.zoom_step - 2.0).max(0.0);
        self.download_dialog_state = Some(DownloadDialog { view, bbox_mercator, drag_start: None, coordinates_tab: false, typed_bbox_wgs84: visible_bbox_wgs84, zoom_after_download: true, bookmark_name: String::new() });
    }

    pub fn download_dialog(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader, ButtonKind};
        let Some(mut download) = self.download_dialog_state.take() else { return };
        let mut chosen_new_layer: Option<bool> = None;
        let mut close = false;
        let title = tr!("Download from {server}", server = self.net.server.name);
        let target_layer_name = self.download_target(false).map(|layer| layer.name.clone());
        let (_, close_clicked) = dialog::modal(ctx, "download", 720.0, DialogHeader::new(&title).icon(crate::icons::icon!("download"), dialog::ICON_BLUE), |ui| {
            let area_ok = dialog::body(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                if dialog::segmented_switch(ui, &mut download.coordinates_tab, [tr!("Map"), tr!("Coordinates")]) && download.coordinates_tab {
                    if let Some(bbox) = download.bbox_mercator {
                        download.typed_bbox_wgs84 = mercator_to_wgs84(bbox);
                    }
                }
                if download.coordinates_tab {
                    egui::Grid::new("dl_coords").num_columns(4).spacing([10.0, 6.0]).show(ui, |ui| {
                        let add_coordinate_field = |ui: &mut egui::Ui, label: &str, value: &mut f64, limit: f64| {
                            dialog::label(ui, label);
                            ui.add(egui::DragValue::new(value).speed(0.0005).range(-limit..=limit).max_decimals(7).min_decimals(4));
                        };
                        add_coordinate_field(ui, tr!("Min. latitude"), &mut download.typed_bbox_wgs84[1], 85.0);
                        add_coordinate_field(ui, tr!("Min. longitude"), &mut download.typed_bbox_wgs84[0], 180.0);
                        ui.end_row();
                        add_coordinate_field(ui, tr!("Max. latitude"), &mut download.typed_bbox_wgs84[3], 85.0);
                        add_coordinate_field(ui, tr!("Max. longitude"), &mut download.typed_bbox_wgs84[2], 180.0);
                        ui.end_row();
                    });
                    let typed = download.typed_bbox_wgs84;
                    download.bbox_mercator = (typed[2] > typed[0] && typed[3] > typed[1]).then(|| wgs84_to_mercator(typed));
                } else {
                    map(ui, self, &mut download);
                }
                // area check, as the API will do it
                let area_ok = match download.bbox_mercator {
                    None => {
                        dialog::hint(ui, tr!("Drag on the map to choose the area."));
                        false
                    }
                    Some(bbox_mercator) => {
                        let bbox_wgs84 = mercator_to_wgs84(bbox_mercator);
                        let fits = area_square_degrees(bbox_wgs84) <= self.net.server.limits.area;
                        // real surface, easier to judge than square degrees
                        let mercator_scale = osm::mercator_scale_factor([(bbox_mercator[0] + bbox_mercator[2]) / 2.0, (bbox_mercator[1] + bbox_mercator[3]) / 2.0]);
                        let area_km2 = (bbox_mercator[2] - bbox_mercator[0]) * (bbox_mercator[3] - bbox_mercator[1]) / (mercator_scale * mercator_scale) / 1e6;
                        let area_text = i18n::format_decimal(area_km2, if area_km2 < 10.0 { 2 } else { 0 });
                        let coordinate = |value: f64| i18n::format_decimal(value, 4);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            let corners = format!("{} {} – {} {}", coordinate(bbox_wgs84[1]), coordinate(bbox_wgs84[0]), coordinate(bbox_wgs84[3]), coordinate(bbox_wgs84[2]));
                            ui.label(egui::RichText::new(corners).monospace().color(theme::MENU_TEXT));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let (status_icon, status_color, status_text) = if fits {
                                    (crate::icons::icon!("check"), dialog::OK, tr!("{area} km², size accepted by the server", area = area_text))
                                } else {
                                    (
                                        crate::icons::icon!("error"),
                                        dialog::ICON_RED,
                                        tr!("{area} km², too large for the server ({max} square degrees at most)", area = area_text, max = i18n::format_decimal(self.net.server.limits.area, 2)),
                                    )
                                };
                                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                crate::icons::paint(ui, status_icon, icon_rect.center(), 12.0, status_color);
                                ui.colored_label(status_color, status_text);
                            });
                        });
                        fits
                    }
                };
                // bookmarks: named areas to download again (JOSM's download bookmarks)
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let mut picked = None;
                    let mut removed = None;
                    egui::ComboBox::from_id_salt("download_bookmarks").selected_text(tr!("Bookmarks")).width(180.0).show_ui(ui, |ui| {
                        if self.download_bookmarks.is_empty() {
                            ui.weak(tr!("No bookmark yet"));
                        }
                        for (i, (name, bbox)) in self.download_bookmarks.iter().enumerate() {
                            let response = ui.button(name);
                            if response.clicked() {
                                picked = Some(*bbox);
                            }
                            response.context_menu(|ui| {
                                if ui.button(tr!("Delete bookmark")).clicked() {
                                    removed = Some(i);
                                    ui.close();
                                }
                            });
                        }
                    });
                    if let Some(bbox_wgs84) = picked {
                        let bbox_mercator = wgs84_to_mercator(bbox_wgs84);
                        download.bbox_mercator = Some(bbox_mercator);
                        download.typed_bbox_wgs84 = bbox_wgs84;
                        download.view.fit(bbox_mercator);
                    }
                    if let Some(i) = removed {
                        self.download_bookmarks.remove(i);
                    }
                    ui.add(egui::TextEdit::singleline(&mut download.bookmark_name).hint_text(tr!("bookmark name")).desired_width(150.0));
                    let can_add = download.bbox_mercator.is_some() && !download.bookmark_name.trim().is_empty();
                    if ui.add_enabled(can_add, egui::Button::new(tr!("Save the area"))).clicked() {
                        let name = std::mem::take(&mut download.bookmark_name).trim().to_string();
                        self.download_bookmarks.retain(|(existing, _)| *existing != name);
                        self.download_bookmarks.push((name, mercator_to_wgs84(download.bbox_mercator.unwrap())));
                    }
                });
                ui.checkbox(&mut download.zoom_after_download, tr!("Zoom to the downloaded area"));
                area_ok
            });
            dialog::footer(ui, |ui| {
                if dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if dialog::button(ui, tr!("Into a new layer"), ButtonKind::Plain, area_ok).clicked() {
                    chosen_new_layer = Some(true);
                }
                if dialog::button(ui, tr!("Download"), ButtonKind::Primary, area_ok).clicked() {
                    chosen_new_layer = Some(target_layer_name.is_none());
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let target_text = target_layer_name.as_ref().map_or(tr!("Into a new layer").to_string(), |name| tr!("Merging into “{layer}”", layer = name));
                    dialog::hint(ui, target_text);
                });
            });
        });
        match (chosen_new_layer, download.bbox_mercator) {
            (Some(new_layer), Some(bbox_mercator)) => {
                // the area proposed at first is the view itself: fitting it would zoom out for the margin
                // (within 1 m: the Coordinates tab converts it to degrees and back)
                let is_the_view = bbox_mercator.iter().zip(self.view.visible()).all(|(side, visible_side)| (side - visible_side).abs() < 1.0);
                if download.zoom_after_download && !is_the_view {
                    self.view.fit(bbox_mercator);
                }
                self.download_area(ctx, mercator_to_wgs84(bbox_mercator), new_layer);
            }
            _ if close || close_clicked => {}
            _ => self.download_dialog_state = Some(download),
        }
    }
}

/// The small map: the server's tiles or OpenStreetMap's, areas already downloaded in the active layer, the chosen area.
fn map(ui: &mut egui::Ui, app: &mut App, download: &mut DownloadDialog) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 300.0), Sense::click_and_drag());
    download.view.rect = rect;
    download.view.pixels_per_point = ui.ctx().pixels_per_point();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::MAP_BG);
    let background = app.server_map().or_else(|| app.imagery.sources.iter().find(|source| source.id == "osm").cloned());
    if let Some(background) = &background {
        app.imagery.draw_source(ui.ctx(), &painter, &download.view, background, 1.0);
    }
    let to_screen_rect = |view: &View, bbox_mercator: [f64; 4]| Rect::from_two_pos(view.to_screen([bbox_mercator[0], bbox_mercator[1]]), view.to_screen([bbox_mercator[2], bbox_mercator[3]]));
    if let Some(layer) = app.layer() {
        for downloaded_bbox in &layer.dataset.bounds {
            painter.rect(to_screen_rect(&download.view, *downloaded_bbox), 0.0, Color32::from_rgba_unmultiplied(90, 90, 90, 60), Stroke::new(1.0_f32, theme::WEAK), StrokeKind::Middle);
        }
    }
    // navigation: secondary or middle drag and two fingers pan, wheel and pinch zoom around the pointer
    if response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle) {
        download.view.pan_points(response.drag_delta());
    }
    if let Some(pointer) = response.hover_pos() {
        Navigation::read(ui).apply_to(&mut download.view, pointer, download.drag_start.is_some());
    }
    // primary drag draws the area
    if response.drag_started_by(PointerButton::Primary) {
        download.drag_start = response.interact_pointer_pos().map(|pointer| download.view.latlon_to_mercator(pointer));
    }
    if let (Some(start), Some(pointer), true) = (download.drag_start, response.interact_pointer_pos(), response.dragged_by(PointerButton::Primary)) {
        let end = download.view.latlon_to_mercator(pointer);
        download.bbox_mercator = Some([start[0].min(end[0]), start[1].min(end[1]), start[0].max(end[0]), start[1].max(end[1])]);
    }
    if response.drag_stopped() {
        download.drag_start = None;
    }
    if let Some(bbox_mercator) = download.bbox_mercator {
        let fits = area_square_degrees(mercator_to_wgs84(bbox_mercator)) <= app.net.server.limits.area;
        let area_color = if fits { theme::ACCENT } else { theme::ERROR };
        painter.rect(to_screen_rect(&download.view, bbox_mercator), 0.0, area_color.gamma_multiply(0.18), Stroke::new(1.5_f32, area_color), StrokeKind::Middle);
    }
    // zoom buttons, top right, and the mouse help, bottom left
    let zoom_box = Rect::from_min_size(rect.right_top() + Vec2::new(-32.0, 6.0), Vec2::new(26.0, 50.0));
    painter.rect(zoom_box, 3.0, crate::dialog::BG, Stroke::new(1.0_f32, theme::GROUP_SEP), StrokeKind::Inside);
    for (i, (icon, zoom_step)) in [(crate::icons::icon!("zoom-in"), 1), (crate::icons::icon!("zoom-out"), -1)].into_iter().enumerate() {
        let button_rect = Rect::from_min_size(zoom_box.min + Vec2::new(2.0, 2.0 + 24.0 * i as f32), Vec2::splat(22.0));
        let tooltip = if zoom_step > 0 { tr!("Zoom In") } else { tr!("Zoom Out") };
        if crate::icons::button_at(ui, button_rect, ui.id().with(("dl_zoom", i)), icon, tooltip, true, false).clicked() {
            download.view.zoom_at(zoom_step, rect.center());
        }
    }
    let mouse_help = if cfg!(target_os = "macos") {
        tr!("Drag: choose the area. Two fingers: move. Pinch or wheel: zoom.")
    } else {
        tr!("Drag: choose the area. Right-drag: move. Wheel: zoom.")
    };
    let help_galley = painter.layout_no_wrap(mouse_help.into(), egui::FontId::proportional(11.0), theme::STATUS_TEXT);
    let help_rect = Rect::from_min_size(rect.left_bottom() + Vec2::new(8.0, -6.0 - help_galley.size().y - 4.0), help_galley.size() + Vec2::new(12.0, 4.0));
    painter.rect_filled(help_rect, 2.0, Color32::from_rgba_unmultiplied(19, 21, 24, 217));
    painter.galley(help_rect.min + Vec2::new(6.0, 2.0), help_galley, theme::STATUS_TEXT);
    painter.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, crate::dialog::BOX_LINE), StrokeKind::Inside);
    painter.text(rect.right_bottom() - Vec2::new(6.0, 4.0), egui::Align2::RIGHT_BOTTOM, background.map(|source| source.attribution).unwrap_or_default(), egui::FontId::proportional(10.0), theme::WEAK);
    if response.hovered() && download.drag_start.is_none() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
}

/// "Download Object" dialog (JOSM's Ctrl+Shift+O): ids typed as `w123, n4, r5` or pasted as website links.
#[derive(Default)]
pub struct DownloadObjectDialog {
    ids_text: String,
    relation_members: bool,
    /// The field got the keyboard when the dialog opened.
    focused: bool,
}

impl App {
    pub fn open_download_object(&mut self) {
        self.download_object_state = Some(DownloadObjectDialog { relation_members: true, ..Default::default() });
    }

    pub fn download_object_dialog(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, ButtonKind, DialogHeader};
        let Some(mut state) = self.download_object_state.take() else { return };
        let parsed: Vec<Option<(osm::Kind, i64)>> =
            state.ids_text.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|token| !token.is_empty()).map(crate::remote::parse_object).collect();
        let unreadable = parsed.contains(&None);
        let objects: Vec<(osm::Kind, i64)> = parsed.into_iter().flatten().collect();
        let has_layer = self.download_target(false).is_some();
        let mut chosen_new_layer: Option<bool> = None;
        let mut close = false;
        let (_, close_clicked) = dialog::modal(ctx, "download_object", 460.0, DialogHeader::new(tr!("Download Object")).icon(crate::icons::icon!("download"), dialog::ICON_BLUE), |ui| {
            dialog::body(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                dialog::label(ui, tr!("Object IDs"));
                let field = ui.add(egui::TextEdit::singleline(&mut state.ids_text).hint_text("w123, n456, r789").desired_width(f32::INFINITY));
                if !std::mem::replace(&mut state.focused, true) {
                    field.request_focus();
                }
                if unreadable {
                    dialog::mark_invalid(ui, &field);
                    dialog::error_line(ui, tr!("Write each object as n123, w123 or r123, or paste its link"));
                } else {
                    dialog::hint(ui, tr!("Separate several objects with commas or spaces. Ways come with their nodes."));
                }
                ui.checkbox(&mut state.relation_members, tr!("Download relation members"));
            });
            dialog::footer(ui, |ui| {
                let ready = !objects.is_empty() && !unreadable;
                if dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if dialog::button(ui, tr!("Into a new layer"), ButtonKind::Plain, ready).clicked() {
                    chosen_new_layer = Some(true);
                }
                if dialog::button(ui, tr!("Download"), ButtonKind::Primary, ready).clicked() || (ready && ui.input(|i| i.key_pressed(Key::Enter))) {
                    chosen_new_layer = Some(!has_layer);
                }
            });
        });
        match chosen_new_layer {
            Some(new_layer) => {
                self.load_objects(ctx, objects.clone(), new_layer, state.relation_members);
                self.remote.pending_select = objects;
                self.remote.zoom_to_selection = true;
            }
            None if close || close_clicked => {}
            None => self.download_object_state = Some(state),
        }
    }
}
