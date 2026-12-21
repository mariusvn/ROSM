//! Edit → Preferences: the settings that were spread over menus, in one window. Changes apply at once
//! (the language at the next start); they are saved with the other settings.

use crate::app::App;
use crate::dialog::{self, ButtonKind, DialogHeader};
use i18n::tr;

impl App {
    pub fn preferences_ui(&mut self, ctx: &egui::Context) {
        if !self.preferences_open {
            return;
        }
        let mut remote_control = self.remote_control_enabled;
        let mut close = false;
        let (_, close_clicked) = dialog::modal(ctx, "preferences", 440.0, DialogHeader::new(tr!("Preferences")).icon(crate::icons::icon!("preferences"), dialog::ICON_BLUE), |ui| {
            dialog::body(ui, |ui| {
                egui::Grid::new("preferences").num_columns(2).min_col_width(140.0).spacing([12.0, 10.0]).show(ui, |ui| {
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
                    dialog::label(ui, tr!("Start-up"));
                    ui.checkbox(&mut self.splash_at_start, tr!("Show the welcome card"));
                    ui.end_row();
                    dialog::label(ui, tr!("Remote control"));
                    ui.vertical(|ui| {
                        ui.checkbox(&mut remote_control, tr!("Accept requests from the web browser"));
                        dialog::hint(ui, tr!("Port {port}, this computer only: the website's \"Edit with remote control\" opens the area here", port = crate::remote::PORT));
                    });
                    ui.end_row();
                    dialog::label(ui, tr!("Keyboard shortcuts"));
                    ui.vertical(|ui| {
                        let keymap_path = self.keymap.path.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
                        dialog::hint(ui, tr!("Change them in {file} (one line per action: Orthogonalize = Q), then restart", file = keymap_path));
                    });
                    ui.end_row();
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
