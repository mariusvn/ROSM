//! OSM notes: the notes downloaded for an area shown as markers over the map, their thread in a window, and
//! writing a new one.

use crate::app::{App, Mode};
use crate::dialog::{self, ButtonKind, DialogHeader};
use crate::icons::{self, icon};
use crate::net::NetMessage;
use crate::view::View;
use egui::{Color32, PointerButton, Pos2, Rect, Stroke, Vec2};
use i18n::tr;

const MARKER_RADIUS: f32 = 9.0;
const OPEN_COLOUR: Color32 = Color32::from_rgb(0xe2, 0x4a, 0x33);
const CLOSED_COLOUR: Color32 = Color32::from_rgb(0x3f, 0x9d, 0x4f);

/// A note being added.
pub enum NewNote {
    /// The next click on the map places it.
    Placing,
    /// Placed there (Mercator metres); its text is being typed.
    Writing([f64; 2]),
}

pub struct Notes {
    pub notes: Vec<api::Note>,
    /// Where they come from: their numbers are other notes elsewhere.
    server: Option<osm::ServerMark>,
    pub visible: bool,
    /// Note whose thread is shown in a window.
    pub open: Option<i64>,
    /// Text typed for the open note or for the new one.
    text: String,
    pub new_note: Option<NewNote>,
}

impl Default for Notes {
    fn default() -> Self {
        Notes { notes: Vec::new(), server: None, visible: true, open: None, text: String::new(), new_note: None }
    }
}

fn position(note: &api::Note) -> [f64; 2] {
    osm::latlon_to_mercator(note.lat, note.lon)
}

impl Notes {
    /// The note whose marker is under `at`, the nearest when several are.
    fn under(&self, view: &View, at: Pos2) -> Option<i64> {
        self.notes
            .iter()
            .map(|note| (note.id, (view.to_screen(position(note)) - at).length()))
            .filter(|&(_, distance)| distance <= MARKER_RADIUS)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Takes a note read from the server, in place of the one held with the same id.
    fn store(&mut self, note: api::Note) {
        match self.notes.iter_mut().find(|held| held.id == note.id) {
            Some(held) => *held = note,
            None => self.notes.push(note),
        }
    }

    pub fn clear(&mut self) {
        *self = Notes::default();
    }
}

fn action_label(action: &str) -> &str {
    match action {
        "opened" => tr!("opened"),
        "commented" => tr!("commented"),
        "closed" => tr!("closed"),
        "reopened" => tr!("reopened"),
        other => other,
    }
}

/// Clicks on note markers and the click that places a new note. True when the pointer is theirs this frame:
/// the editing mode must not act on it.
pub fn map_input(app: &mut App, ui: &egui::Ui, response: &egui::Response) -> bool {
    if matches!(app.notes.new_note, Some(NewNote::Placing)) {
        if response.clicked_by(PointerButton::Primary) {
            let at = app.view.latlon_to_mercator(response.interact_pointer_pos().unwrap());
            app.notes.new_note = Some(NewNote::Writing(at));
        } else if response.clicked_by(PointerButton::Secondary) || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            app.notes.new_note = None;
        }
        return true;
    }
    // only where a click selects: a way being drawn or dragged goes over markers untouched,
    // and an area selection may end on one
    if !app.notes.visible || app.notes.new_note.is_some() || !matches!(app.mode, Mode::Select | Mode::Lasso) || response.dragged() || response.drag_stopped() {
        return false;
    }
    let Some(note_id) = response.hover_pos().and_then(|at| app.notes.under(&app.view, at)) else { return false };
    if response.clicked_by(PointerButton::Primary) {
        app.notes.open = Some(note_id);
        app.notes.text.clear();
    }
    true
}

/// What the status bar says of the note under the pointer: its number and its first text.
pub fn hover_text(app: &App, at: Pos2) -> Option<String> {
    let note = app.notes.under(&app.view, at).and_then(|id| app.notes.notes.iter().find(|note| note.id == id))?;
    let first_text = note.comments.first().map(|comment| comment.text.replace('\n', " ")).unwrap_or_default();
    Some(tr!("Note {id}: {text}", id = note.id, text = first_text))
}

pub fn draw(app: &App, painter: &egui::Painter) {
    if !app.notes.visible {
        return;
    }
    let clip = painter.clip_rect().expand(MARKER_RADIUS);
    let marker = |at: Pos2, open: bool, selected: bool| {
        painter.circle(at, MARKER_RADIUS, if open { OPEN_COLOUR } else { CLOSED_COLOUR }, Stroke::new(if selected { 2.5_f32 } else { 1.0 }, Color32::WHITE));
        icons::paint_with(painter, if open { icon!("note") } else { icon!("note-closed") }, Rect::from_center_size(at, Vec2::splat(11.0)), Color32::WHITE);
    };
    for note in &app.notes.notes {
        let at = app.view.to_screen(position(note));
        if clip.contains(at) {
            marker(at, note.open, app.notes.open == Some(note.id));
        }
    }
    if let Some(NewNote::Writing(new_position)) = app.notes.new_note {
        marker(app.view.to_screen(new_position), true, true);
    }
}

impl App {
    /// Downloads the notes of the visible area (JOSM's "Download notes").
    pub fn download_notes(&mut self, ctx: &egui::Context) {
        let visible = self.view.visible();
        let ((south, west), (north, east)) = (osm::mercator_to_latlon([visible[0], visible[1]]), osm::mercator_to_latlon([visible[2], visible[3]]));
        let (server, token) = (self.net.server.clone(), self.net.token.clone());
        self.net.spawn(ctx, tr!("Downloading notes…"), move || match api::notes(&server, token.as_deref(), [west, south, east, north]) {
            Ok(notes) => NetMessage::Notes(notes, server.mark()),
            Err(e) => NetMessage::Failed(tr!("Notes: {error}", error = format!("{e:#}"))),
        });
    }

    pub fn notes_received(&mut self, received: Vec<api::Note>, server: osm::ServerMark) {
        if self.notes.server.as_ref().is_some_and(|previous| *previous != server) {
            self.notes.clear();
        }
        self.notes.server = Some(server);
        self.info(tr!("Notes: {count} in this area", count = received.len()));
        for note in received {
            self.notes.store(note);
        }
        self.notes.visible = true;
    }

    /// The server's answer to a note created or changed here.
    pub fn note_sent(&mut self, note: api::Note) {
        self.info(tr!("Note {id} sent", id = note.id));
        self.notes.open = Some(note.id);
        self.notes.new_note = None;
        self.notes.text.clear();
        self.notes.store(note);
    }

    /// The next click on the map places a new note.
    pub fn start_new_note(&mut self) {
        if self.net.token.is_none() {
            return self.error(tr!("Log in to {server} first", server = self.net.server.name));
        }
        self.notes.open = None;
        self.notes.text.clear();
        self.notes.visible = true;
        self.notes.new_note = Some(NewNote::Placing);
        self.set_mode(Mode::Select);
        self.info(tr!("Click the map where the note goes; right-click to cancel"));
    }

    fn send_note(&mut self, ctx: &egui::Context, send: impl FnOnce(&api::Server, &str) -> anyhow::Result<api::Note> + Send + 'static) {
        let Some(token) = self.net.token.clone() else { return self.error(tr!("Log in to {server} first", server = self.net.server.name)) };
        if self.net.automated && !self.net.server.is_local() {
            return self.error(tr!("Upload blocked: an automated run (--script, --screenshot) only uploads to a local server"));
        }
        let server = self.net.server.expecting(self.notes.server.as_ref());
        self.net.spawn(ctx, tr!("Sending the note…"), move || match send(&server, &token) {
            Ok(note) => NetMessage::Note(note),
            Err(e) => NetMessage::Failed(tr!("Notes: {error}", error = format!("{e:#}"))),
        });
    }

    /// The thread of the open note and the form of a new one, while shown.
    pub fn notes_ui(&mut self, ctx: &egui::Context) {
        self.note_thread_ui(ctx);
        self.new_note_ui(ctx);
    }

    fn note_thread_ui(&mut self, ctx: &egui::Context) {
        let Some(note) = self.notes.open.and_then(|id| self.notes.notes.iter().find(|note| note.id == id)).cloned() else { return };
        let title = if note.open { tr!("Note {id}", id = note.id) } else { tr!("Note {id} (closed)", id = note.id) };
        let web_url = format!("{}/note/{}", self.net.server.web, note.id);
        let busy = self.net.busy.is_some();
        let (mut open, mut wanted_action) = (true, None);
        let header = DialogHeader::new(&title).icon(if note.open { icon!("note") } else { icon!("note-closed") }, dialog::ICON_BLUE);
        dialog::window(ctx, "note", 460.0, header, &mut open, |ui| {
            dialog::body(ui, |ui| {
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for comment in &note.comments {
                        let author = if comment.user.is_empty() { tr!("anonymous") } else { comment.user.as_str() };
                        dialog::hint(ui, format!("{author} · {} · {}", action_label(&comment.action), comment.date));
                        if !comment.text.is_empty() {
                            ui.label(&comment.text);
                        }
                        ui.add_space(4.0);
                    }
                });
                ui.add(egui::TextEdit::multiline(&mut self.notes.text).desired_rows(3).desired_width(f32::INFINITY).hint_text(tr!("Comment")));
                ui.hyperlink_to(tr!("Open on the website"), web_url);
            });
            dialog::footer(ui, |ui| {
                let has_text = !self.notes.text.trim().is_empty();
                if !note.open {
                    if dialog::button(ui, tr!("Reopen note"), ButtonKind::Plain, !busy).clicked() {
                        wanted_action = Some(api::NoteAction::Reopen);
                    }
                    return;
                }
                if dialog::button(ui, tr!("Add comment"), ButtonKind::Primary, has_text && !busy).clicked() {
                    wanted_action = Some(api::NoteAction::Comment);
                }
                if dialog::button(ui, if has_text { tr!("Comment and close") } else { tr!("Close note") }, ButtonKind::Plain, !busy).clicked() {
                    wanted_action = Some(api::NoteAction::Close);
                }
            });
        });
        if let Some(action) = wanted_action {
            let (id, text) = (note.id, self.notes.text.trim().to_string());
            self.send_note(ctx, move |server, token| api::change_note(server, token, id, action, &text));
        }
        if !open {
            self.notes.open = None;
            self.notes.text.clear();
        }
    }

    fn new_note_ui(&mut self, ctx: &egui::Context) {
        let Some(NewNote::Writing(new_position)) = self.notes.new_note else { return };
        let busy = self.net.busy.is_some();
        let (mut open, mut create) = (true, false);
        dialog::window(ctx, "new_note", 420.0, DialogHeader::new(tr!("New note")).icon(icon!("note"), dialog::ICON_BLUE), &mut open, |ui| {
            dialog::body(ui, |ui| {
                dialog::hint(ui, tr!("Say what is wrong or missing here. Notes are public: no personal information."));
                ui.add(egui::TextEdit::multiline(&mut self.notes.text).desired_rows(4).desired_width(f32::INFINITY));
            });
            dialog::footer(ui, |ui| {
                create = dialog::button(ui, tr!("Create note"), ButtonKind::Primary, !self.notes.text.trim().is_empty() && !busy).clicked();
            });
        });
        if create {
            let ((latitude, longitude), text) = (osm::mercator_to_latlon(new_position), self.notes.text.trim().to_string());
            self.send_note(ctx, move |server, token| api::create_note(server, token, latitude, longitude, &text));
        }
        if !open {
            self.notes.new_note = None;
            self.notes.text.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_read_again_replaces_the_one_held() {
        let note = |id: i64, open: bool| api::Note { id, lat: 43.0 + id as f64, lon: 3.0, open, comments: Vec::new() };
        let mut notes = Notes::default();
        notes.store(note(1, true));
        notes.store(note(2, true));
        notes.store(note(1, false));
        assert_eq!(notes.notes.iter().map(|note| (note.id, note.open)).collect::<Vec<_>>(), [(1, false), (2, true)]);
        // the marker is found under the pointer, and not 20 points away
        let view = View::default();
        let marker = view.to_screen(position(&notes.notes[0]));
        assert_eq!(notes.under(&view, marker + egui::vec2(3.0, 0.0)), Some(1));
        assert_eq!(notes.under(&view, marker + egui::vec2(20.0, 0.0)), None);
    }
}
