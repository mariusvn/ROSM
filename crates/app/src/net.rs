//! OSM account and server round trips from the UI: login, download, upload, conflicts.
//! Network work runs on threads; results come back as messages read each frame.

use crate::app::App;
use api::Server;
use egui::{Color32, Key, RichText};
use i18n::tr;
use osm::DataSet;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

pub enum NetMessage {
    LoggedIn { token: String, user: String },
    User(String),
    Failed(String),
    UploadFailed(String),
    Downloaded { target_layer_uid: Option<String>, data: DataSet },
    Uploaded { layer_uid: String, uploaded: api::Uploaded },
    Conflict { layer_uid: String, conflict: api::Conflict, server_data: Option<DataSet> },
    Unknown { layer_uid: String, unknown: api::Unknown },
}

impl NetMessage {
    /// Only the upload's own reply unlocks the UI: a download failing meanwhile must not allow a second upload.
    fn ends_upload(&self) -> bool {
        matches!(self, NetMessage::UploadFailed(_) | NetMessage::Uploaded { .. } | NetMessage::Conflict { .. } | NetMessage::Unknown { .. })
    }
}

pub struct UploadForm {
    comment: String,
    source: String,
    /// What "Obtain source automatically" fills in: the source a remote control request gave, else the imagery
    /// shown while editing.
    automatic_source: String,
    hashtags: String,
    /// The user confirmed the changeset with an unknown outcome left nothing on the server.
    unknown_changeset_checked: bool,
    /// Validation of what is sent, run when the form opens.
    issues: Vec<osm::validate::Issue>,
    /// Computed when the form opens: the form is modal, so the layer cannot change while it is shown.
    counts: osm::Counts,
    problems: Vec<String>,
    change_lines: Vec<String>,
    upload_despite_errors: bool,
    /// The comment got the keyboard when the form opened (only then: the other fields must stay reachable).
    comment_focused: bool,
    show_object_list: bool,
    /// The changes compared with the server's current data (osm::review), run when the form opens.
    review: Review,
    /// The user read the review's warnings.
    review_accepted: bool,
}

enum Review {
    /// The server's current state of the changed objects is being fetched.
    Fetching(Receiver<Result<DataSet, String>>),
    /// Warnings, or why the check could not be made.
    Done(Result<Vec<String>, String>),
}

pub struct ConflictState {
    layer_uid: String,
    conflict: api::Conflict,
    server_data: Option<DataSet>,
}

pub struct Net {
    pub server: Server,
    pub token: Option<String>,
    pub user: Option<String>,
    /// What the network is doing now (status bar), if anything.
    pub busy: Option<String>,
    uploading: bool,
    message_sender: Sender<NetMessage>,
    message_receiver: Receiver<NetMessage>,
    cancel_login: Arc<AtomicBool>,
    upload_form: Option<UploadForm>,
    pub(crate) last_comment: String,
    /// Offered in the next upload form (remote control `changeset_hashtags`, `changeset_source`).
    pub(crate) suggested_hashtags: String,
    pub(crate) suggested_source: String,
    /// "Obtain source automatically" in the upload form (JOSM's), remembered.
    pub auto_source: bool,
    conflict: Option<ConflictState>,
    /// Automated runs (script, screenshot) may only upload to a server on this machine.
    automated: bool,
}

impl Net {
    /// Server from ROSM_SERVER (a local test server URL, or "dev:<client id>"), production otherwise.
    pub fn new(automated: bool) -> Net {
        let server = match std::env::var("ROSM_SERVER") {
            Ok(setting) if setting.starts_with("dev:") => Server::dev(&setting[4..]),
            Ok(setting) if !setting.is_empty() => Server::local(&setting),
            _ => Server::production(),
        };
        // ROSM_TOKEN only for local test servers: a real token stays in the system keychain
        let token = std::env::var("ROSM_TOKEN").ok().filter(|_| server.is_local()).or_else(|| api::token::load(&server));
        let (message_sender, message_receiver) = channel();
        let net = Net {
            server,
            token,
            user: None,
            busy: None,
            uploading: false,
            message_sender,
            message_receiver,
            cancel_login: Arc::default(),
            upload_form: None,
            last_comment: String::new(),
            suggested_hashtags: String::new(),
            suggested_source: String::new(),
            auto_source: true,
            conflict: None,
            automated,
        };
        if let Some(stored_token) = net.token.clone() {
            let (sender, server) = (net.message_sender.clone(), net.server.clone());
            std::thread::spawn(move || {
                // the stored token may have been revoked on the website
                let _ = sender.send(match api::user_name(&server, &stored_token) {
                    Ok(user_name) => NetMessage::User(user_name),
                    Err(e) => NetMessage::Failed(tr!("OSM account: {error}", error = format!("{e:#}"))),
                });
            });
        }
        net
    }

    fn spawn(&mut self, ctx: &egui::Context, busy_text: &str, job: impl FnOnce() -> NetMessage + Send + 'static) {
        self.busy = Some(busy_text.to_string());
        let (sender, ctx) = (self.message_sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = sender.send(job());
            ctx.request_repaint();
        });
    }

    pub fn login(&mut self, ctx: &egui::Context) {
        if self.automated && !self.server.is_local() {
            // checks never open the user's browser on a real server
            let _ = self.message_sender.send(NetMessage::Failed(tr!("Login blocked: automated run (--script, --screenshot) on a real server").into()));
            return;
        }
        self.cancel_login.store(false, std::sync::atomic::Ordering::Relaxed);
        let (server, cancel_login) = (self.server.clone(), self.cancel_login.clone());
        self.spawn(ctx, tr!("Connecting to OSM: authorize rosm in the browser…"), move || {
            let open_browser = |url: &str| {
                if server.is_local() {
                    // test server: play the browser (follow the redirect to our callback)
                    let url = url.to_string();
                    std::thread::spawn(move || {
                        let _ = ureq::get(&url).call();
                    });
                } else if let Err(e) = webbrowser::open(url) {
                    eprintln!("browser: {e}; open {url}");
                }
            };
            match api::login(&server, open_browser, &cancel_login).and_then(|token| Ok((api::user_name(&server, &token)?, token))) {
                Ok((user, token)) => NetMessage::LoggedIn { token, user },
                Err(e) => NetMessage::Failed(tr!("Login: {error}", error = format!("{e:#}"))),
            }
        });
    }

    /// A dialog that must stop editing (shortcuts included) is open.
    pub fn modal_open(&self) -> bool {
        self.uploading || self.upload_form.is_some() || self.conflict.is_some()
    }

    pub fn logout(&mut self) {
        api::token::forget(&self.server);
        self.token = None;
        self.user = None;
    }
}

impl App {
    /// Reads finished network jobs.
    pub fn net_receive(&mut self) {
        while let Ok(message) = self.net.message_receiver.try_recv() {
            if message.ends_upload() {
                self.net.uploading = false;
            }
            // the upload dialog shows `busy`: other jobs finishing must not blank it
            if !self.net.uploading {
                self.net.busy = None;
            }
            match message {
                NetMessage::LoggedIn { token, user } => {
                    if !self.net.server.is_local() {
                        if let Err(e) = api::token::save(&self.net.server, &token) {
                            self.error(tr!("{error} (logged in for this session only)", error = format!("{e:#}")));
                        }
                    }
                    self.info(tr!("Logged in to {server} as {user}", server = self.net.server.name, user = user));
                    self.net.token = Some(token);
                    self.net.user = Some(user);
                }
                NetMessage::User(user_name) => self.net.user = Some(user_name),
                NetMessage::Failed(error_text) | NetMessage::UploadFailed(error_text) => self.error(error_text),
                NetMessage::Downloaded { target_layer_uid, data } => {
                    let object_count = data.nodes.len() + data.ways.len() + data.relations.len();
                    match target_layer_uid.and_then(|uid| self.layers.iter_mut().find(|layer| layer.uid == uid)) {
                        Some(layer) => {
                            let was_saved = !layer.unsaved();
                            let merge = layer.dataset.merge(&data, None);
                            // like JOSM: server data is not an edit, a saved layer stays saved
                            if was_saved {
                                layer.saved = layer.dataset.version;
                            }
                            let kept_text = if merge.kept_mine > 0 { tr!(", {count} locally modified objects kept", count = merge.kept_mine) } else { String::new() };
                            self.info(tr!("Downloaded: {added} new, {updated} updated{kept}", added = merge.added, updated = merge.updated, kept = kept_text));
                        }
                        None => {
                            let layer_number = self.layers.len() + 1;
                            self.add_layer(tr!("OSM Data {number}", number = layer_number), data, None, None);
                            self.info(tr!("Downloaded: {count} objects", count = object_count));
                        }
                    }
                }
                NetMessage::Uploaded { layer_uid, uploaded } => {
                    if let Some(layer) = self.layers.iter_mut().find(|layer| layer.uid == layer_uid) {
                        layer.dataset.pending_changeset = None;
                        match layer.dataset.apply_diff(&uploaded.diff) {
                            Ok(()) => {
                                // the next changeset names only the imagery used from now on
                                layer.imagery_used.clear();
                                layer.imagery_checked_version = layer.dataset.version;
                                // the server has it all: nothing left to lose by closing (editing is blocked while uploading)
                                layer.saved = layer.dataset.version;
                                // autosave this frame: a crash must not leave pre-upload data to send again
                                self.last_autosave = f64::NEG_INFINITY;
                                self.info(tr!("Uploaded: {count} objects, changeset {changeset}", count = uploaded.diff.len(), changeset = uploaded.changeset));
                            }
                            Err(e) => self.error(tr!(
                                "Uploaded (changeset {changeset}), but the server's reply could not be applied: {error}. Download the area again before continuing.",
                                changeset = uploaded.changeset,
                                error = e
                            )),
                        }
                    }
                }
                NetMessage::Unknown { layer_uid, unknown } => {
                    if let Some(layer) = self.layers.iter_mut().find(|layer| layer.uid == layer_uid) {
                        layer.dataset.pending_changeset = Some(unknown.changeset);
                        // makes the layer unsaved: the block reaches the file (save, autosave) and survives a restart
                        layer.dataset.version += 1;
                    }
                    self.error(tr!(
                        "Upload outcome unknown: {error}. Check {url} before uploading again (otherwise objects may be duplicated).",
                        error = unknown,
                        url = format!("{}/changeset/{}", self.net.server.web, unknown.changeset)
                    ));
                }
                NetMessage::Conflict { layer_uid, conflict, server_data } => {
                    self.net.conflict = Some(ConflictState { layer_uid, conflict, server_data });
                }
            }
        }
    }

    /// Downloads the visible area, into the active layer or a new one.
    pub fn download(&mut self, ctx: &egui::Context, new_layer: bool) {
        let visible = self.view.visible();
        let ((south, west), (north, east)) = (osm::mercator_to_latlon([visible[0], visible[1]]), osm::mercator_to_latlon([visible[2], visible[3]]));
        self.download_area(ctx, [west, south, east, north], new_layer);
    }

    /// Downloads `bbox_wgs84` ([minlon, minlat, maxlon, maxlat]) into the active layer or a new one.
    pub fn download_area(&mut self, ctx: &egui::Context, bbox_wgs84: [f64; 4], new_layer: bool) {
        let area_square_degrees = (bbox_wgs84[2] - bbox_wgs84[0]) * (bbox_wgs84[3] - bbox_wgs84[1]);
        if area_square_degrees > api::MAX_AREA {
            return self.error(tr!(
                "Area too large for the API ({area} square degrees, max {max}): zoom in before downloading",
                area = i18n::format_decimal(area_square_degrees, 2),
                max = i18n::format_decimal(api::MAX_AREA, 2)
            ));
        }
        let target_layer_uid = if new_layer { None } else { self.layer().map(|layer| layer.uid.clone()) };
        let (server, token) = (self.net.server.clone(), self.net.token.clone());
        self.net.spawn(ctx, tr!("Downloading…"), move || match api::download(&server, token.as_deref(), bbox_wgs84) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid, data },
            Err(e) => NetMessage::Failed(tr!("Download: {error}", error = format!("{e:#}"))),
        });
    }

    /// Downloads objects by id (remote control `load_object`, Download Object), into the active layer or a new one.
    pub fn load_objects(&mut self, ctx: &egui::Context, objects: Vec<(osm::Kind, i64)>, new_layer: bool, relation_members: bool) {
        let target_layer_uid = if new_layer { None } else { self.layer().map(|layer| layer.uid.clone()) };
        self.load_objects_into(ctx, objects, target_layer_uid, relation_members);
    }

    /// Downloads objects by id into the layer `target_layer_uid` (None: a new layer).
    pub fn load_objects_into(&mut self, ctx: &egui::Context, objects: Vec<(osm::Kind, i64)>, target_layer_uid: Option<String>, relation_members: bool) {
        let (server, token) = (self.net.server.clone(), self.net.token.clone());
        self.net.spawn(ctx, tr!("Downloading…"), move || match api::fetch_objects(&server, token.as_deref(), &objects, relation_members) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid, data },
            Err(e) => NetMessage::Failed(tr!("Download: {error}", error = format!("{e:#}"))),
        });
    }

    /// Downloads the members of the selected relations into the active layer (JOSM's "Download members").
    pub fn download_members(&mut self, ctx: &egui::Context) {
        let Some(layer) = self.layer() else { return };
        let relations: Vec<(osm::Kind, i64)> =
            layer.selection.iter().filter(|prim| matches!(prim, osm::Primitive::Relation(_))).map(|&prim| (osm::Kind::Relation, layer.dataset.meta(prim).id)).filter(|&(_, id)| id > 0).collect();
        if relations.is_empty() {
            return self.info(tr!("Select a relation already on the server first"));
        }
        self.load_objects(ctx, relations, false, true);
    }

    /// Opens an .osm file from the web as a new layer (remote control `import`).
    pub fn import_url(&mut self, ctx: &egui::Context, url: String) {
        self.net.spawn(ctx, tr!("Downloading…"), move || match api::fetch_url(&url) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid: None, data },
            Err(e) => NetMessage::Failed(tr!("Import: {error}", error = format!("{e:#}"))),
        });
    }

    pub fn open_upload(&mut self, ctx: &egui::Context) {
        if self.net.modal_open() {
            return;
        }
        let Some(layer) = self.layer() else { return self.error(tr!("No layer to upload")) };
        if layer.dataset.changes().total() == 0 {
            return self.info(tr!("Nothing to upload in this layer"));
        }
        if self.net.token.is_none() {
            self.info(tr!("Log in to OSM first"));
            return self.net.login(ctx);
        }
        let issues = osm::validate::validate(&layer.dataset, Some(&osm::validate::changed_scope(&layer.dataset)));
        let objects_to_check = osm::review::objects_to_check(&layer.dataset);
        let review = if objects_to_check.is_empty() {
            Review::Done(Ok(Vec::new()))
        } else {
            let (sender, receiver) = channel();
            let (server, token, ctx) = (self.net.server.clone(), self.net.token.clone(), ctx.clone());
            std::thread::spawn(move || {
                let _ = sender.send(api::fetch_for_review(&server, token.as_deref(), &objects_to_check).map_err(|e| format!("{e:#}")));
                ctx.request_repaint();
            });
            Review::Fetching(receiver)
        };
        self.net.upload_form = Some(UploadForm {
            comment: self.net.last_comment.clone(),
            source: self.net.suggested_source.clone(),
            automatic_source: if self.net.suggested_source.is_empty() { layer.imagery_used.join("; ") } else { self.net.suggested_source.clone() },
            hashtags: self.net.suggested_hashtags.clone(),
            unknown_changeset_checked: false,
            issues,
            counts: layer.dataset.changes(),
            problems: layer.dataset.upload_problems(),
            change_lines: layer.dataset.change_list(),
            upload_despite_errors: false,
            comment_focused: false,
            show_object_list: false,
            review,
            review_accepted: false,
        });
    }

    fn start_upload(&mut self, ctx: &egui::Context, form: &UploadForm) {
        if self.net.automated && !self.net.server.is_local() {
            return self.error(tr!("Upload blocked: an automated run (--script, --screenshot) only uploads to a local server"));
        }
        let (Some(layer), Some(token)) = (self.layer(), self.net.token.clone()) else { return };
        let prepared = match api::Prepared::new(&layer.dataset) {
            Ok(prepared) => prepared,
            Err(e) => return self.error(tr!("Upload: {error}", error = format!("{e:#}"))),
        };
        let layer_uid = layer.uid.clone();
        let mut changeset_tags = vec![("comment".to_string(), form.comment.trim().to_string()), ("created_by".to_string(), format!("rosm {}", api::VERSION))];
        let source = if self.net.auto_source { &form.automatic_source } else { &form.source };
        if !source.trim().is_empty() {
            changeset_tags.push(("source".into(), source.trim().into()));
        }
        if !form.hashtags.trim().is_empty() {
            changeset_tags.push(("hashtags".into(), form.hashtags.trim().into()));
        }
        self.net.last_comment = form.comment.clone();
        self.net.uploading = true;
        let server = self.net.server.clone();
        let busy_text = tr!("Uploading {count} changes to {server}…", count = prepared.count, server = server.name);
        self.net.spawn(ctx, &busy_text, move || match api::upload(&server, &token, &prepared, &changeset_tags) {
            Ok(uploaded) => NetMessage::Uploaded { layer_uid, uploaded },
            Err(e) => match (e.downcast_ref::<api::Conflict>(), e.downcast_ref::<api::Unknown>()) {
                (Some(conflict), _) => NetMessage::Conflict { layer_uid, conflict: conflict.clone(), server_data: api::fetch(&server, Some(&token), conflict.kind, conflict.id, false).ok() },
                (_, Some(unknown)) => NetMessage::Unknown { layer_uid, unknown: unknown.clone() },
                _ => NetMessage::UploadFailed(tr!("Upload: {error}", error = format!("{e:#}"))),
            },
        });
    }

    /// Upload form, blocking "uploading" dialog and conflict dialog.
    pub fn net_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader, ButtonKind};
        use crate::icons::icon;
        if let Some(mut form) = self.net.upload_form.take() {
            let unknown_changeset = self.layer().and_then(|layer| layer.dataset.pending_changeset);
            if let Review::Fetching(receiver) = &form.review {
                if let Ok(fetched) = receiver.try_recv() {
                    let local = self.layer().map(|layer| &layer.dataset);
                    form.review = Review::Done(fetched.map(|server_data| local.map(|local| osm::review::review(local, &server_data)).unwrap_or_default()));
                }
            }
            let mut save_osc = false;
            let mut show_results = false;
            let mut keep_open = true;
            let mut send = false;
            let title = tr!("Upload to {server}", server = self.net.server.name);
            let (_, close_clicked) = dialog::modal(ctx, "upload", 460.0, DialogHeader::new(&title).icon(icon!("upload"), dialog::ICON_BLUE), |ui| {
                dialog::body(ui, |ui| {
                    change_counts(
                        ui,
                        &[
                            (form.counts.create, tr!("to create"), Color32::from_rgb(0x6f, 0xbf, 0x73)),
                            (form.counts.modify, tr!("to modify"), Color32::from_rgb(0x6a, 0xa3, 0xe6)),
                            (form.counts.delete, tr!("to delete"), Color32::from_rgb(0xe5, 0x73, 0x6b)),
                        ],
                    );
                    ui.horizontal(|ui| {
                        let chevron = if form.show_object_list { icon!("chevron-down") } else { icon!("chevron-right") };
                        let toggle = ui.add(
                            egui::Button::image_and_text(
                                egui::Image::new(chevron).fit_to_exact_size(egui::vec2(10.0, 10.0)).tint(crate::theme::WEAK),
                                RichText::new(tr!("Object details")).color(dialog::LABEL),
                            )
                            .frame(false),
                        );
                        if toggle.clicked() {
                            form.show_object_list = !form.show_object_list;
                        }
                        dialog::hint(ui, tr!("{count} lines", count = form.change_lines.len()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| save_osc = ui.link(tr!("Save .osc…")).clicked());
                    });
                    if form.show_object_list {
                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for line in form.change_lines.iter().take(1000) {
                                ui.monospace(line);
                            }
                        });
                    }
                    if !form.problems.is_empty() {
                        dialog::alert(ui, true, tr!("Cannot upload"), |ui| {
                            for problem in form.problems.iter().take(8) {
                                ui.label(problem);
                            }
                        });
                    }
                    match &form.review {
                        Review::Fetching(_) => {
                            dialog::hint(ui, tr!("Comparing the changes with the server's current data…"));
                        }
                        Review::Done(Ok(review_warnings)) if !review_warnings.is_empty() => {
                            dialog::alert(ui, true, tr!("Check these changes before uploading"), |ui| {
                                for warning in review_warnings.iter().take(8) {
                                    ui.label(warning);
                                }
                                if review_warnings.len() > 8 {
                                    ui.label(tr!("… and {count} more", count = review_warnings.len() - 8));
                                }
                                ui.checkbox(&mut form.review_accepted, tr!("I checked: these changes are intended"));
                            });
                        }
                        Review::Done(Ok(_)) => {}
                        Review::Done(Err(error)) => {
                            dialog::alert(ui, false, tr!("Could not compare with the server"), |ui| {
                                ui.label(error);
                            });
                        }
                    }
                    let (errors, warnings) = crate::validation::count(&form.issues);
                    if errors + warnings > 0 {
                        let heading = format!(
                            "{}, {}",
                            plural(warnings, tr!("no warnings"), tr!("1 warning"), tr!("{count} warnings")),
                            plural(errors, tr!("no errors"), tr!("1 error"), tr!("{count} errors"))
                        );
                        dialog::alert(ui, errors > 0, &heading, |ui| {
                            for issue in form.issues.iter().take(6) {
                                ui.label(tr!("{title}: {message}", title = issue.code.title(), message = issue.message));
                            }
                            show_results = ui.link(tr!("See the results and fix…")).clicked();
                            if errors > 0 {
                                ui.checkbox(&mut form.upload_despite_errors, tr!("Upload despite errors"));
                            }
                        });
                    }
                    if let Some(changeset) = unknown_changeset {
                        dialog::alert(ui, true, &tr!("The last upload (changeset {changeset}) has an unknown outcome", changeset = changeset), |ui| {
                            ui.hyperlink_to(tr!("Check the changeset on the website"), format!("{}/changeset/{changeset}", self.net.server.web));
                            ui.checkbox(&mut form.unknown_changeset_checked, tr!("I checked: this changeset is empty, I can upload again"));
                        });
                    }
                    ui.add_space(4.0);
                    dialog::label_note(ui, tr!("Comment"), tr!("required"));
                    let comment_field = ui.add(egui::TextEdit::multiline(&mut form.comment).char_limit(255).desired_rows(3).desired_width(f32::INFINITY));
                    if !std::mem::replace(&mut form.comment_focused, true) {
                        comment_field.request_focus();
                    }
                    ui.horizontal(|ui| {
                        dialog::hint(ui, tr!("What you did and why."));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| dialog::hint(ui, format!("{} / 255", form.comment.chars().count())));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |columns| {
                        dialog::label(&mut columns[0], tr!("Source"));
                        if self.net.auto_source {
                            columns[0].add_enabled(false, egui::TextEdit::singleline(&mut form.automatic_source.clone()).hint_text(tr!("no imagery used")).desired_width(f32::INFINITY));
                        } else {
                            columns[0].add(egui::TextEdit::singleline(&mut form.source).hint_text(tr!("survey, Bing, cadastre…")).desired_width(f32::INFINITY));
                        }
                        columns[0].checkbox(&mut self.net.auto_source, tr!("Obtain source automatically"))
                            .on_hover_text(tr!("The imagery shown while you edited this layer"));
                        dialog::label(&mut columns[1], tr!("Hashtags"));
                        columns[1].add(egui::TextEdit::singleline(&mut form.hashtags).hint_text(tr!("#project")).desired_width(f32::INFINITY));
                    });
                    if let Some(user) = &self.net.user {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                            crate::icons::paint(ui, icon!("user"), icon_rect.center(), 14.0, dialog::HINT);
                            dialog::hint(ui, tr!("Uploading as"));
                            ui.label(RichText::new(user).color(crate::theme::MENU_TEXT));
                        });
                    }
                });
                dialog::footer(ui, |ui| {
                    let errors = crate::validation::count(&form.issues).0;
                    let can_send = form.comment.trim().chars().count() >= 3
                        && form.problems.is_empty()
                        && (unknown_changeset.is_none() || form.unknown_changeset_checked)
                        && (errors == 0 || form.upload_despite_errors)
                        && match &form.review {
                            Review::Fetching(_) => false,
                            Review::Done(Ok(review_warnings)) => review_warnings.is_empty() || form.review_accepted,
                            Review::Done(Err(_)) => true,
                        };
                    if dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        keep_open = false;
                    }
                    let ctrl_enter = ui.input(|i| i.modifiers.command && i.key_pressed(Key::Enter));
                    if dialog::button_key(ui, tr!("Upload"), Some(tr!("Ctrl+Enter")), ButtonKind::Primary, can_send)
                        .on_disabled_hover_text(tr!("Write a comment, and tick the boxes of the warnings above if there are any"))
                        .clicked()
                        || (can_send && ctrl_enter)
                    {
                        send = true;
                    }
                });
            });
            keep_open &= !close_clicked;
            if save_osc {
                if let (Some(layer), Some(path)) = (self.layer(), rfd::FileDialog::new().add_filter("osmChange", &["osc"]).set_file_name(tr!("upload.osc")).save_file()) {
                    if let Err(e) = std::fs::write(&path, layer.dataset.write_osc(0)) {
                        self.error(tr!("Writing {path}: {error}", path = path.display(), error = e));
                    }
                }
            }
            if show_results {
                // the form closes: the user fixes what is listed, then opens it again
                self.validate_layer(true);
            } else if send {
                self.start_upload(ctx, &form);
            } else if keep_open {
                self.net.upload_form = Some(form);
            }
        }
        if self.net.uploading {
            // editing during an upload would be lost when the server's answer is applied
            dialog::modal(ctx, "uploading", 380.0, DialogHeader::new(tr!("Upload in progress")).no_close(), |ui| {
                dialog::body(ui, |ui| {
                    ui.label(self.net.busy.clone().unwrap_or_default());
                    // indeterminate bar: the server gives no progress
                    let (track, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
                    let phase = (ui.input(|i| i.time) * 0.6).fract() as f32;
                    let moving_segment = egui::Rect::from_x_y_ranges(
                        track.left() + (track.width() * 1.4 * phase - track.width() * 0.4).max(0.0)..=(track.left() + track.width() * 1.4 * phase).min(track.right()),
                        track.y_range(),
                    );
                    ui.painter().rect_filled(track, 2.0, Color32::from_rgb(0x2a, 0x2d, 0x33));
                    ui.painter().rect_filled(moving_segment, 2.0, crate::theme::ACCENT);
                    ui.ctx().request_repaint();
                    dialog::hint(ui, tr!("Editing is blocked until the server replies."));
                });
            });
        }
        if let Some(state) = self.net.conflict.take() {
            let mut choice = None;
            let (kind, id) = (state.conflict.kind, state.conflict.id);
            let theirs = state.server_data.as_ref().and_then(|data| data.by_id(kind, id).map(|prim| (data, prim)));
            let mine = self.layers.iter().find(|layer| layer.uid == state.layer_uid).and_then(|layer| layer.dataset.by_id(kind, id).map(|prim| (&layer.dataset, prim)));
            let (_, close_clicked) = dialog::modal(ctx, "conflict", 460.0, DialogHeader::new(tr!("Conflict: nothing was uploaded")).icon(icon!("error"), dialog::ICON_RED), |ui| {
                dialog::body(ui, |ui| {
                    let sentence = match kind {
                        osm::Kind::Node => tr!("Node {id} was modified on the server since your download."),
                        osm::Kind::Way => tr!("Way {id} was modified on the server since your download."),
                        osm::Kind::Relation => tr!("Relation {id} was modified on the server since your download."),
                    };
                    // the id is drawn highlighted, between the two halves of the sentence
                    let (before_id, after_id) = sentence.split_once("{id}").unwrap_or((sentence, ""));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(before_id);
                        ui.label(RichText::new(id.to_string()).color(dialog::STRONG));
                        ui.label(after_id);
                    });
                    dialog::hint(ui, RichText::new(&state.conflict.message).monospace().text());
                    ui.add_space(4.0);
                    let version_suffix = |side: Option<(&DataSet, osm::Primitive)>| side.map(|(data, prim)| format!(" (v{})", data.meta(prim).version)).unwrap_or_default();
                    let tag_list = |side: Option<(&DataSet, osm::Primitive)>| side.map(|(data, prim)| data.tag_pairs(prim)).unwrap_or_default();
                    let (my_tags, their_tags) = (tag_list(mine), tag_list(theirs));
                    let mut keys: Vec<&String> = my_tags.iter().map(|tag| &tag.0).collect();
                    keys.extend(their_tags.iter().map(|tag| &tag.0).filter(|key| !my_tags.iter().any(|tag| &tag.0 == *key)));
                    let value_of = |tags: &[(String, String)], key: &str| tags.iter().find(|tag| tag.0 == key).map(|tag| tag.1.clone());
                    let mut differing_tags = 0;
                    let rows: Vec<[dialog::Cell; 3]> = keys
                        .iter()
                        .map(|key| {
                            let (my_value, their_value) = (value_of(&my_tags, key), value_of(&their_tags, key));
                            let diff = my_value != their_value;
                            differing_tags += usize::from(diff);
                            let cell = |value: Option<String>| match value {
                                Some(value) => dialog::Cell { diff, ..dialog::Cell::plain(&value) },
                                None => dialog::Cell { diff, absent: true, ..dialog::Cell::plain(tr!("absent")) },
                            };
                            [dialog::Cell::plain(key), cell(my_value), cell(their_value)]
                        })
                        .collect();
                    let header = [tr!("Key").to_string(), tr!("Yours{version}", version = version_suffix(mine)), tr!("Server{version}", version = version_suffix(theirs))];
                    dialog::table(ui, &[0.3, 0.35, 0.35], Some(&header), &rows);
                    let geometry_note = match (mine, theirs) {
                        (Some((my_data, my_prim)), Some((their_data, their_prim))) if geometry_signature(my_data, my_prim) == geometry_signature(their_data, their_prim) => {
                            tr!("The geometry is identical.")
                        }
                        (Some(_), Some(_)) => tr!("The geometry differs too."),
                        _ => "",
                    };
                    let mut summary = format!("{}.", plural(differing_tags, tr!("No tag differences"), tr!("1 difference"), tr!("{count} differences")));
                    if !geometry_note.is_empty() {
                        summary = format!("{summary} {geometry_note}");
                    }
                    dialog::hint(ui, summary);
                });
                dialog::footer(ui, |ui| {
                    if dialog::button(ui, tr!("Later"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(Resolve::Later);
                    }
                    dialog::spacer(ui, 290.0);
                    if dialog::button(ui, tr!("Take the server's version"), ButtonKind::Plain, theirs.is_some()).clicked() {
                        choice = Some(Resolve::Theirs);
                    }
                    if dialog::button(ui, tr!("Keep mine"), ButtonKind::Plain, theirs.is_some()).on_hover_text(tr!("Your version will replace the server's on the next upload")).clicked() {
                        choice = Some(Resolve::Mine);
                    }
                });
            });
            if close_clicked {
                choice = Some(Resolve::Later);
            }
            match (choice, state.server_data.as_ref(), self.layers.iter_mut().find(|layer| layer.uid == state.layer_uid)) {
                (None, ..) => self.net.conflict = Some(state),
                (Some(Resolve::Later), ..) => self.info(tr!("Conflict unresolved: the upload is still to do")),
                (Some(resolution), Some(server_data), Some(layer)) => {
                    if resolution == Resolve::Mine {
                        // take the server's version number, keep our content
                        let server_version = server_data.by_id(kind, id).map(|prim| server_data.meta(prim).version);
                        if let (Some(server_version), Some(prim)) = (server_version, layer.dataset.by_id(kind, id)) {
                            layer.dataset.set_version(prim, server_version);
                        }
                    } else {
                        layer.dataset.merge(server_data, Some((kind, id)));
                    }
                    self.info(tr!("Conflict resolved: upload again (Ctrl+Shift+↑)"));
                }
                _ => {}
            }
        }
    }
}

/// `none`, `one`, or `many` with its `{count}` placeholder filled, depending on `count`.
fn plural(count: usize, none: &str, one: &str, many: &str) -> String {
    match count {
        0 => none.to_string(),
        1 => one.to_string(),
        _ => many.replace("{count}", &count.to_string()),
    }
}

/// What the server compares besides tags: position, node list or members, by OSM id.
fn geometry_signature(data: &DataSet, prim: osm::Primitive) -> String {
    match prim {
        osm::Primitive::Node(i) => format!("{:?}", data.nodes[i as usize].pos),
        osm::Primitive::Way(i) => data.ways[i as usize].nodes.iter().map(|&node| data.nodes[node as usize].meta.id.to_string()).collect::<Vec<_>>().join(","),
        osm::Primitive::Relation(i) => data.relations[i as usize]
            .members
            .iter()
            .map(|member| format!("{}{}{}", member.kind.name(), member.id, data.strings.str(member.role)))
            .collect::<Vec<_>>()
            .join(","),
    }
}

/// The three counters at the top of the upload form; a zero is dimmed.
fn change_counts(ui: &mut egui::Ui, cells: &[(usize, &str, Color32); 3]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, 2.0, Color32::from_rgb(0x19, 0x1b, 0x1f), egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE), egui::StrokeKind::Inside);
    let cell_width = rect.width() / 3.0;
    for (i, &(count, label, color)) in cells.iter().enumerate() {
        let x = rect.left() + cell_width * i as f32;
        if i > 0 {
            painter.vline(x, rect.y_range(), egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE));
        }
        let number_color = if count == 0 { Color32::from_rgb(0x6f, 0x75, 0x7e) } else { crate::theme::TEXT };
        painter.text(egui::pos2(x + 10.0, rect.top() + 7.0), egui::Align2::LEFT_TOP, count.to_string(), crate::theme::semibold(13.0), number_color);
        let dot = egui::Rect::from_min_size(egui::pos2(x + 10.0, rect.bottom() - 13.0), egui::vec2(6.0, 6.0));
        painter.rect_filled(dot, 0.0, if count == 0 { color.gamma_multiply(0.45) } else { color });
        painter.text(egui::pos2(x + 22.0, dot.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(12.0), crate::dialog::HINT);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Resolve {
    Mine,
    Theirs,
    Later,
}

#[cfg(test)]
mod tests {
    use super::NetMessage;

    #[test]
    fn only_the_upload_reply_ends_the_upload() {
        assert!(!NetMessage::Failed("download".into()).ends_upload());
        assert!(!NetMessage::User("me".into()).ends_upload());
        assert!(NetMessage::UploadFailed("upload".into()).ends_upload());
    }
}
