//! Edit → Preferences: the settings, in one window with a section per subject, so that the menus only hold
//! actions. Changes apply at once (the language and the server at the next start); they are saved with the
//! other settings.

use crate::app::App;
use crate::dialog::{self, ButtonKind, DialogHeader};
use i18n::tr;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Section {
    #[default]
    General,
    Map,
    Connection,
    Imagery,
}

impl Section {
    const ALL: [Section; 4] = [Section::General, Section::Map, Section::Connection, Section::Imagery];

    fn title(self) -> &'static str {
        match self {
            Section::General => tr!("General"),
            Section::Map => tr!("Map"),
            Section::Connection => tr!("Connection"),
            Section::Imagery => tr!("Imagery"),
        }
    }
}

impl App {
    pub fn preferences_ui(&mut self, ctx: &egui::Context) {
        if !self.preferences_open {
            return;
        }
        let mut remote_control = self.remote_control_enabled;
        let mut close = false;
        let (_, close_clicked) = dialog::modal(ctx, "preferences", 640.0, DialogHeader::new(tr!("Preferences")).icon(crate::icons::icon!("preferences"), dialog::ICON_BLUE), |ui| {
            dialog::body(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // tall enough for the longest section, so the window keeps its size from one section to the next
                    // (a maximum too: the separator takes all the height there is, so the window would grow at every frame)
                    ui.set_height(230.0);
                    ui.vertical(|ui| {
                        ui.set_width(110.0);
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                            for section in Section::ALL {
                                ui.selectable_value(&mut self.preferences_section, section, section.title());
                            }
                        });
                    });
                    ui.separator();
                    egui::Grid::new(("preferences", self.preferences_section)).num_columns(2).min_col_width(120.0).spacing([12.0, 10.0]).show(ui, |ui| match self.preferences_section {
                        Section::General => {
                            dialog::label(ui, tr!("Language"));
                            ui.vertical(|ui| {
                                egui::ComboBox::from_id_salt("language").selected_text(self.language_at_next_start.native_name()).show_ui(ui, |ui| {
                                    for language in i18n::Language::ALL {
                                        ui.selectable_value(&mut self.language_at_next_start, language, language.native_name());
                                    }
                                });
                                if self.language_at_next_start != i18n::language() {
                                    dialog::hint(ui, tr!("Applied at the next start"));
                                }
                            });
                            ui.end_row();
                            dialog::label(ui, tr!("Start-up"));
                            ui.checkbox(&mut self.splash_at_start, tr!("Show the welcome card"));
                            ui.end_row();
                            dialog::label(ui, tr!("Keyboard shortcuts"));
                            ui.vertical(|ui| {
                                let keymap_path = self.keymap.path.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
                                dialog::hint(ui, tr!("Change them in {file} (one line per action: Orthogonalize = Q), then restart", file = keymap_path));
                            });
                            ui.end_row();
                        }
                        Section::Map => {
                            dialog::label(ui, tr!("Map style"));
                            let mut theme = crate::style::chosen_theme();
                            ui.vertical(|ui| {
                                ui.radio_value(&mut theme, crate::style::Theme::Josm, tr!("JOSM style (editing)"));
                                ui.radio_value(&mut theme, crate::style::Theme::Carto, tr!("OSM map style (preview)"));
                            });
                            if theme != crate::style::chosen_theme() {
                                crate::style::set_theme(theme);
                            }
                            ui.end_row();
                            ui.label("");
                            let mut wireframe = crate::style::wireframe();
                            if ui.checkbox(&mut wireframe, crate::keymap::Action::Wireframe.label()).changed() {
                                crate::style::set_wireframe(wireframe);
                            }
                            ui.end_row();
                        }
                        Section::Connection => {
                            dialog::label(ui, tr!("OSM server"));
                            ui.vertical(|ui| {
                                let mut use_test_server = self.server_at_next_start.starts_with("dev:");
                                ui.radio_value(&mut use_test_server, false, "openstreetmap.org");
                                ui.radio_value(&mut use_test_server, true, tr!("OSM test server (master.apis.dev.openstreetmap.org)"));
                                if use_test_server {
                                    let mut client_id = self.server_at_next_start.strip_prefix("dev:").unwrap_or_default().to_string();
                                    ui.add(egui::TextEdit::singleline(&mut client_id).hint_text(tr!("OAuth client id registered on the test server")).desired_width(260.0));
                                    self.server_at_next_start = format!("dev:{}", client_id.trim());
                                } else {
                                    self.server_at_next_start.clear();
                                }
                                if self.server_at_next_start != self.server_at_start {
                                    dialog::hint(ui, tr!("Applied at the next start"));
                                }
                            });
                            ui.end_row();
                            dialog::label(ui, tr!("Remote control"));
                            ui.vertical(|ui| {
                                ui.checkbox(&mut remote_control, tr!("Accept requests from the web browser"));
                                dialog::hint(ui, tr!("Port {port}, this computer only: the website's \"Edit with remote control\" opens the area here", port = crate::remote::PORT));
                            });
                            ui.end_row();
                        }
                        Section::Imagery => {
                            dialog::label(ui, tr!("Imagery"));
                            ui.vertical(|ui| {
                                let tile_cache = dirs::cache_dir().map(|directory| directory.join("rosm").join("tiles"));
                                if ui.button(tr!("Empty the tile cache")).on_hover_text(tile_cache.as_ref().map(|path| path.display().to_string()).unwrap_or_default()).clicked() {
                                    if let Some(path) = tile_cache {
                                        // a cache: everything in it can be downloaded again
                                        let _ = std::fs::remove_dir_all(path);
                                    }
                                    self.info(tr!("Tile cache emptied"));
                                }
                                if ui.button(tr!("Reload the imagery list")).on_hover_text(tr!("The editor-layer-index list, read again from the web")).clicked() {
                                    if let Some(path) = dirs::cache_dir().map(|directory| directory.join("rosm").join("imagery.geojson")) {
                                        let _ = std::fs::remove_file(path);
                                    }
                                    self.imagery_index = Default::default();
                                }
                            });
                            ui.end_row();
                        }
                    });
                });
            });
            dialog::footer(ui, |ui| {
                close = dialog::button(ui, tr!("Close"), ButtonKind::Primary, true).clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape));
            });
        });
        if remote_control != self.remote_control_enabled {
            self.set_remote_control(ctx, remote_control);
        }
        if close || close_clicked {
            self.preferences_open = false;
        }
    }
}
