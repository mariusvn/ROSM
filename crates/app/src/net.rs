//! OSM account and server round trips from the UI: login, download, upload, conflicts.
//! Network work runs on threads; results come back as messages read each frame.

use crate::app::App;
use crate::connection::ServerChoice;
use crate::keymap::with_local_key_names;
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
    /// What the server accepts, asked when rosm starts on a private one.
    Limits(api::Limits),
    /// The tags of the world of the server in use, and the text they were read from.
    ServerPresets(presets::Presets, String),
    Failed(String),
    UploadFailed(String),
    /// `is_area`: an area picked on a map, which the view shows already if the user wants it to. Its data can
    /// reach far outside (a river, a long road), so the view must not go to all of it.
    Downloaded { target_layer_uid: Option<String>, data: DataSet, is_area: bool },
    Uploaded { layer_uid: String, uploaded: api::Uploaded },
    Conflict { layer_uid: String, conflict: api::Conflict, server_data: Option<DataSet> },
    History { kind: osm::Kind, id: i64, versions: Vec<api::HistoryVersion> },
    /// The public GPS traces of a downloaded area; `complete`: every point of the area is there.
    GpsTraces { layer: crate::gpx::GpxLayer, complete: bool },
    /// Data only to look at (remote control).
    Overlay(crate::gpx::GpxLayer),
    /// The notes of a downloaded area.
    Notes(Vec<api::Note>, osm::ServerMark),
    /// A note created or changed here, as the server has it now.
    Note(api::Note),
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
    /// The layer does not say which server its objects come from: the user has to.
    origin_unknown: bool,
    origin_confirmed: bool,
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
    server_data: Option<std::rc::Rc<DataSet>>,
    /// Shown by an upload (nothing sent), or by a download that brought a newer version of an edited object.
    during_upload: bool,
    /// Differing tag key → keep the server's value.
    theirs_for_tag: std::collections::BTreeMap<String, bool>,
    geometry_theirs: bool,
}

impl ConflictState {
    fn new(layer_uid: String, conflict: api::Conflict, server_data: Option<std::rc::Rc<DataSet>>, during_upload: bool) -> Self {
        ConflictState { layer_uid, conflict, server_data, during_upload, theirs_for_tag: Default::default(), geometry_theirs: false }
    }
}

pub struct Net {
    /// The same for the life of this `Net`: another server takes another one (`App::use_server`).
    pub server: Server,
    /// Set by ROSM_SERVER: the preferences and the remote control cannot change it.
    pub(crate) server_is_fixed: bool,
    pub token: Option<String>,
    pub user: Option<String>,
    /// What the network is doing now (status bar), if anything.
    pub busy: Option<String>,
    uploading: bool,
    message_sender: Sender<NetMessage>,
    message_receiver: Receiver<NetMessage>,
    cancel_login: Arc<AtomicBool>,
    /// The last presets received: the same ones again change nothing.
    server_presets_text: String,
    upload_form: Option<UploadForm>,
    pub(crate) last_comment: String,
    /// Offered in the next upload form (remote control `changeset_hashtags`, `changeset_source`).
    pub(crate) suggested_hashtags: String,
    pub(crate) suggested_source: String,
    /// "Obtain source automatically" in the upload form (JOSM's), remembered.
    pub auto_source: bool,
    conflict: Option<ConflictState>,
    /// Conflicts found by a download, shown one after the other.
    conflict_queue: Vec<ConflictState>,
    /// Automated runs (script, screenshot) may only upload to a server on this machine.
    pub(crate) automated: bool,
}

impl Net {
    /// Server from ROSM_SERVER, else from the preferences (`choice`).
    pub fn new(ctx: &egui::Context, automated: bool, choice: &ServerChoice) -> Net {
        let fixed_server = crate::connection::server_of_environment();
        let server_is_fixed = fixed_server.is_some();
        let server = fixed_server.or_else(|| choice.server().ok()).unwrap_or_else(ServerChoice::openstreetmap);
        let mut net = Net::with_server(ctx, server, automated);
        net.server_is_fixed = server_is_fixed;
        if !net.server.is_openstreetmap() {
            let (sender, server, ctx) = (net.message_sender.clone(), net.server.clone(), ctx.clone());
            std::thread::spawn(move || {
                // no answer: openstreetmap.org's limits, and the first download says what is wrong
                if let Ok(capabilities) = api::capabilities(&server) {
                    let _ = sender.send(NetMessage::Limits(capabilities.limits));
                    ctx.request_repaint();
                }
            });
        }
        net
    }

    pub fn with_server(ctx: &egui::Context, server: Server, automated: bool) -> Net {
        let key = server.key().map(str::to_string);
        // ROSM_TOKEN only for local test servers: a real token stays in the system keychain, which automated runs leave alone
        let saved_token = || if automated { None } else { api::token::load(&server) };
        let token = std::env::var("ROSM_TOKEN").ok().filter(|_| server.is_local()).or(key).or_else(saved_token);
        let (message_sender, message_receiver) = channel();
        let net = Net {
            server,
            server_is_fixed: false,
            token,
            user: None,
            busy: None,
            uploading: false,
            message_sender,
            message_receiver,
            cancel_login: Arc::default(),
            server_presets_text: String::new(),
            upload_form: None,
            last_comment: String::new(),
            suggested_hashtags: String::new(),
            suggested_source: String::new(),
            auto_source: true,
            conflict: None,
            conflict_queue: Vec::new(),
            automated,
        };
        if let Some(stored_token) = net.token.clone() {
            let (sender, server, ctx) = (net.message_sender.clone(), net.server.clone(), ctx.clone());
            std::thread::spawn(move || {
                // the stored token may have been revoked on the website
                let _ = sender.send(match api::user_name(&server, &stored_token) {
                    Ok(user_name) => NetMessage::User(user_name),
                    // `net_receive` forgets it
                    Err(e) if server.refused_token().as_ref() == Some(&stored_token) => NetMessage::Failed(format!("{e:#}")),
                    Err(e) => NetMessage::Failed(tr!("Account on {server}: {error}", server = server.name, error = format!("{e:#}"))),
                });
                ctx.request_repaint();
            });
        }
        net
    }

    pub(crate) fn spawn(&mut self, ctx: &egui::Context, busy_text: &str, job: impl FnOnce() -> NetMessage + Send + 'static) {
        self.busy = Some(busy_text.to_string());
        let (sender, ctx) = (self.message_sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = sender.send(job());
            ctx.request_repaint();
        });
    }

    /// Asks landleft for the tags of its world, which may have changed since the last time. In silence: rosm works without.
    pub(crate) fn fetch_presets(&self, ctx: &egui::Context) {
        // only landleft says its world
        if self.server.is_openstreetmap() || self.server.mark().world.is_none() {
            return;
        }
        let (sender, server, ctx) = (self.message_sender.clone(), self.server.clone(), ctx.clone());
        let token = self.token.clone().filter(|_| server.key().is_none());
        std::thread::spawn(move || {
            let received = download_presets(&server, token.as_deref()).and_then(|text| Ok((presets::Presets::parse(&text)?, text)));
            match received {
                Ok((presets, text)) => {
                    let _ = sender.send(NetMessage::ServerPresets(presets, text));
                    ctx.request_repaint();
                }
                Err(e) => {
                    let error_text = format!("{e:#}");
                    // the key of a personal address is a secret
                    log::warn!("presets of the server: {}", server.key().map_or(error_text.clone(), |key| error_text.replace(key, "…")));
                }
            }
        });
    }

    /// What the status bar says during a download: from where, unless it is openstreetmap.org.
    fn downloading_text(&self) -> String {
        if self.server.identity() == ServerChoice::openstreetmap().identity() {
            tr!("Downloading…").to_string()
        } else {
            tr!("Downloading from {server}…", server = self.server.name)
        }
    }

    pub fn login(&mut self, ctx: &egui::Context) {
        if self.automated && !self.server.is_local() {
            // checks never open the user's browser on a real server
            let _ = self.message_sender.send(NetMessage::Failed(tr!("Login blocked: automated run (--script, --screenshot) on a real server").into()));
            return;
        }
        if self.server.key().is_some() {
            let _ = self.message_sender.send(NetMessage::Failed(tr!("A personal address logs in by itself: enter another one in the preferences to change user").into()));
            return;
        }
        self.cancel_login.store(false, std::sync::atomic::Ordering::Relaxed);
        let (server, cancel_login, automated) = (self.server.clone(), self.cancel_login.clone(), self.automated);
        let busy_text = tr!("Connecting to {server}: authorize rosm in the browser…", server = server.name);
        self.spawn(ctx, &busy_text, move || {
            let open_browser = |url: &str| {
                if automated {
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

    pub(crate) fn cancel_login(&self) {
        self.cancel_login.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn logout(&mut self) {
        if !self.automated {
            api::token::forget(&self.server);
        }
        self.token = None;
        self.user = None;
    }
}

/// The presets landleft publishes for its world, named in rosm's language.
fn download_presets(server: &Server, token: Option<&str>) -> anyhow::Result<String> {
    // not redirected: the token is this server's
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(30))).max_redirects(0).user_agent(osm::program().user_agent()).build().into();
    let mut request = agent.get(format!("{}/presets.xml?lang={}", server.api.trim_end_matches('/'), i18n::language().code()));
    if let Some(token) = token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let mut response = request.call()?;
    anyhow::ensure!(response.status().is_success(), "status {}", response.status());
    Ok(response.body_mut().with_config().limit(16 << 20).read_to_string()?)
}

impl App {
    /// Reads finished network jobs.
    pub fn net_receive(&mut self, ctx: &egui::Context) {
        // revoked, or given by another world served at this address before (landleft): without it, what needs no login
        // works again, and the next upload asks for one
        if self.net.token.is_some() && self.net.token == self.net.server.refused_token() {
            self.net.token = None;
            self.net.user = None;
        }
        while let Ok(message) = self.net.message_receiver.try_recv() {
            if message.ends_upload() {
                self.net.uploading = false;
            }
            // the upload dialog shows `busy`: other jobs finishing must not blank it; nor the presets, asked beside a job
            if !self.net.uploading && !matches!(message, NetMessage::ServerPresets(..)) {
                self.net.busy = None;
            }
            match message {
                NetMessage::LoggedIn { token, user } => {
                    if !self.net.automated {
                        if let Err(e) = api::token::save(&self.net.server, &token) {
                            self.error(tr!("{error} (logged in for this session only)", error = format!("{e:#}")));
                        }
                    }
                    self.info(tr!("Logged in to {server} as {user}", server = self.net.server.name, user = user));
                    self.net.token = Some(token);
                    self.net.user = Some(user);
                    // a world can be closed to those who are not logged in
                    self.net.fetch_presets(ctx);
                }
                NetMessage::User(user_name) => self.net.user = Some(user_name),
                NetMessage::Limits(limits) => {
                    self.net.server.limits = limits;
                    self.net.fetch_presets(ctx);
                }
                NetMessage::ServerPresets(presets, text) => {
                    if self.net.server_presets_text != text {
                        self.net.server_presets_text = text;
                        self.set_server_presets(presets);
                    }
                }
                NetMessage::Failed(error_text) | NetMessage::UploadFailed(error_text) => self.error(error_text),
                NetMessage::Downloaded { target_layer_uid, data, is_area } => {
                    self.net.fetch_presets(ctx);
                    let object_count = data.nodes.len() + data.ways.len() + data.relations.len();
                    let may_join = |layer: &crate::app::Layer| crate::connection::may_mix(layer.dataset.origin(), data.origin());
                    match target_layer_uid.and_then(|uid| self.layers.iter_mut().find(|layer| layer.uid == uid)).filter(|layer| may_join(layer)) {
                        Some(layer) => {
                            let was_saved = !layer.unsaved();
                            let mark = crate::connection::mark_once_mixed(layer.dataset.origin(), data.origin());
                            let merge = layer.dataset.merge(&data, None);
                            layer.dataset.server = mark.or(layer.dataset.server.take());
                            // like JOSM: server data is not an edit, a saved layer stays saved
                            if was_saved {
                                layer.saved = layer.dataset.version;
                            }
                            let layer_uid = layer.uid.clone();
                            let kept_text = if merge.kept_mine > 0 { tr!(", {count} locally modified objects kept", count = merge.kept_mine) } else { String::new() };
                            self.info(tr!("Downloaded: {added} new, {updated} updated{kept}", added = merge.added, updated = merge.updated, kept = kept_text));
                            // edited here and changed on the server: resolve now rather than at upload
                            let server_data = std::rc::Rc::new(data);
                            for (kind, id) in merge.conflicts {
                                let conflict = api::Conflict { kind, id, message: tr!("Edited here and changed on the server").to_string() };
                                self.net.conflict_queue.push(ConflictState::new(layer_uid.clone(), conflict, Some(server_data.clone()), false));
                            }
                        }
                        None => {
                            let layer_number = self.layers.len() + 1;
                            let layer_name = match data.origin() {
                                // an imported file may come from another one
                                osm::Origin::Server(mark) if !self.net.server.is_openstreetmap() && *mark == self.net.server.mark() => tr!("{server}, data {number}", server = self.net.server.name, number = layer_number),
                                _ => tr!("OSM Data {number}", number = layer_number),
                            };
                            self.add_layer(layer_name, data, None, None);
                            if self.layers.len() == 1 && !is_area {
                                self.zoom_data();
                            }
                            self.info(tr!("Downloaded: {count} objects", count = object_count));
                            if let Some(refusal) = self.remote.imagery_refusal.take() {
                                self.error(refusal);
                            }
                        }
                    }
                }
                NetMessage::Uploaded { layer_uid, uploaded } => {
                    if let Some(layer) = self.layers.iter_mut().find(|layer| layer.uid == layer_uid) {
                        layer.dataset.pending_changeset = None;
                        // what was drawn here has this server's numbers now
                        layer.dataset.server = Some(uploaded.server);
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
                            Err(e) => {
                                // the changes still look unsent: as after an unknown outcome, they need a check to go again
                                layer.dataset.pending_changeset = Some(uploaded.changeset);
                                layer.dataset.version += 1;
                                self.error(tr!(
                                    "Uploaded (changeset {changeset}), but the server's reply could not be applied: {error}. Download the area again before continuing.",
                                    changeset = uploaded.changeset,
                                    error = e
                                ));
                            }
                        }
                    }
                }
                NetMessage::Unknown { layer_uid, unknown } => {
                    if let Some(layer) = self.layers.iter_mut().find(|layer| layer.uid == layer_uid) {
                        layer.dataset.pending_changeset = Some(unknown.changeset);
                        layer.dataset.server = Some(unknown.server.clone());
                        // makes the layer unsaved: the block reaches the file (save, autosave) and survives a restart
                        layer.dataset.version += 1;
                    }
                    self.error(tr!(
                        "Upload outcome unknown: {error}. Check {url} before uploading again (otherwise objects may be duplicated).",
                        error = unknown,
                        url = self.net.server.page(&format!("changeset/{}", unknown.changeset))
                    ));
                }
                NetMessage::History { kind, id, versions } => self.history = Some(HistoryWindow { kind, id, versions }),
                NetMessage::GpsTraces { layer, complete } => self.gps_traces_received(layer, complete),
                NetMessage::Overlay(overlay) => {
                    // asked again for the same task: replaced
                    self.gpx_layers.retain(|layer| layer.name != overlay.name);
                    self.gpx_layers.push(overlay);
                }
                NetMessage::Notes(notes, server) => self.notes_received(notes, server),
                NetMessage::Note(note) => self.note_sent(note),
                NetMessage::Conflict { layer_uid, conflict, server_data } => {
                    self.net.conflict = Some(ConflictState::new(layer_uid, conflict, server_data.map(std::rc::Rc::new), true));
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
        if area_square_degrees > self.net.server.limits.area {
            return self.error(tr!(
                "Area too large for the API ({area} square degrees, max {max}): zoom in before downloading",
                area = i18n::format_decimal(area_square_degrees, 2),
                max = i18n::format_decimal(self.net.server.limits.area, 2)
            ));
        }
        let target_layer_uid = self.download_target(new_layer).map(|layer| layer.uid.clone());
        let (server, token) = (self.net.server.clone(), self.net.token.clone());
        self.net.spawn(ctx, &self.net.downloading_text(), move || match api::download(&server, token.as_deref(), bbox_wgs84) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid, data, is_area: true },
            Err(e) => NetMessage::Failed(tr!("Download: {error}", error = format!("{e:#}"))),
        });
    }

    /// Downloads objects by id (remote control `load_object`, Download Object), into the active layer or a new one.
    pub fn load_objects(&mut self, ctx: &egui::Context, objects: Vec<(osm::Kind, i64)>, new_layer: bool, relation_members: bool) {
        let target_layer_uid = self.download_target(new_layer).map(|layer| layer.uid.clone());
        self.fetch_objects(ctx, self.net.server.clone(), objects, target_layer_uid, relation_members);
    }

    /// Downloads objects by id for the layer `layer_uid`: only from the world its data comes from.
    pub fn load_objects_into(&mut self, ctx: &egui::Context, objects: Vec<(osm::Kind, i64)>, layer_uid: String, relation_members: bool) {
        let mark = self.layers.iter().find(|layer| layer.uid == layer_uid).and_then(|layer| layer.dataset.server.as_ref());
        self.fetch_objects(ctx, self.net.server.expecting(mark), objects, Some(layer_uid), relation_members);
    }

    fn fetch_objects(&mut self, ctx: &egui::Context, server: Server, objects: Vec<(osm::Kind, i64)>, target_layer_uid: Option<String>, relation_members: bool) {
        let token = self.net.token.clone();
        self.net.spawn(ctx, &self.net.downloading_text(), move || match api::fetch_objects(&server, token.as_deref(), &objects, relation_members) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid, data, is_area: false },
            Err(e) => NetMessage::Failed(tr!("Download: {error}", error = format!("{e:#}"))),
        });
    }

    /// Downloads the members of the selected relations into the active layer (JOSM's "Download members").
    pub fn download_members(&mut self, ctx: &egui::Context) {
        if self.active.is_some() && !self.layer_is_of_this_server() {
            return;
        }
        let Some(layer) = self.layer() else { return };
        let relations: Vec<(osm::Kind, i64)> =
            layer.selection.iter().filter(|prim| matches!(prim, osm::Primitive::Relation(_))).map(|&prim| (osm::Kind::Relation, layer.dataset.meta(prim).id)).filter(|&(_, id)| id > 0).collect();
        if relations.is_empty() {
            return self.info(tr!("Select a relation already on the server first"));
        }
        let layer_uid = layer.uid.clone();
        self.load_objects_into(ctx, relations, layer_uid, true);
    }

    /// Downloads again the areas the active layer holds (JOSM's Update Data): changes made on the server
    /// since show now, and objects edited on both sides open the conflict dialog.
    pub fn update_data(&mut self, ctx: &egui::Context) {
        if self.active.is_some() && !self.layer_is_of_this_server() {
            return;
        }
        let Some(layer) = self.layer() else { return };
        if layer.dataset.bounds.is_empty() {
            return self.info(tr!("This layer has no downloaded area: use Update Selection"));
        }
        let bounds_wgs84: Vec<[f64; 4]> = layer
            .dataset
            .bounds
            .iter()
            .map(|bbox| {
                let ((south, west), (north, east)) = (osm::mercator_to_latlon([bbox[0], bbox[1]]), osm::mercator_to_latlon([bbox[2], bbox[3]]));
                [west, south, east, north]
            })
            .collect();
        if bounds_wgs84.iter().any(|bbox| (bbox[2] - bbox[0]) * (bbox[3] - bbox[1]) > self.net.server.limits.area) {
            return self.error(tr!("An area of this layer is too large for the API: use Update Selection"));
        }
        let target_layer_uid = Some(layer.uid.clone());
        let (server, token) = (self.net.server.expecting(layer.dataset.server.as_ref()), self.net.token.clone());
        self.net.spawn(ctx, tr!("Updating…"), move || match api::download_areas(&server, token.as_deref(), &bounds_wgs84) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid, data, is_area: true },
            Err(e) => NetMessage::Failed(tr!("Update: {error}", error = format!("{e:#}"))),
        });
    }

    /// Downloads again the selected objects already on the server (JOSM's Update Selection).
    pub fn update_selection(&mut self, ctx: &egui::Context) {
        if self.active.is_some() && !self.layer_is_of_this_server() {
            return;
        }
        let Some(layer) = self.layer() else { return };
        let objects: Vec<(osm::Kind, i64)> = layer.selection.iter().map(|&prim| (prim.kind(), layer.dataset.meta(prim).id)).filter(|&(_, id)| id > 0).collect();
        if objects.is_empty() {
            return self.info(tr!("Select objects already on the server first"));
        }
        let layer_uid = layer.uid.clone();
        self.load_objects_into(ctx, objects, layer_uid, false);
    }

    /// Fetches the history of the selected object and shows it.
    pub fn open_history(&mut self, ctx: &egui::Context) {
        if self.active.is_some() && !self.layer_is_of_this_server() {
            return;
        }
        let Some(layer) = self.layer() else { return };
        let [prim] = layer.selection[..] else { return self.info(tr!("Select one object to see its history")) };
        let (kind, id) = (prim.kind(), layer.dataset.meta(prim).id);
        if id < 0 {
            return self.info(tr!("This object is new: it has no history on the server yet"));
        }
        let (server, token) = (self.net.server.expecting(layer.dataset.server.as_ref()), self.net.token.clone());
        self.net.spawn(ctx, tr!("Reading the history…"), move || match api::history(&server, token.as_deref(), kind, id) {
            Ok(versions) => NetMessage::History { kind, id, versions },
            Err(e) => NetMessage::Failed(tr!("History: {error}", error = format!("{e:#}"))),
        });
    }

    /// The object history window, while open: one row per version, newest first, with what it changed.
    pub fn history_ui(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader};
        let Some(history) = &self.history else { return };
        let mut open = true;
        let title = tr!("History of {kind} {id}", kind = history.kind.name(), id = history.id);
        let web_url = self.net.server.page(&format!("{}/{}/history", history.kind.name(), history.id));
        dialog::window(ctx, "history", 620.0, DialogHeader::new(&title).icon(crate::icons::icon!("history"), dialog::ICON_BLUE), &mut open, |ui| {
            dialog::body(ui, |ui| {
                let rows: Vec<[dialog::Cell; 4]> = history
                    .versions
                    .iter()
                    .enumerate()
                    .rev()
                    .map(|(i, version)| {
                        let previous = i.checked_sub(1).map(|i| &history.versions[i]);
                        [
                            dialog::Cell::mono(&format!("v{}", version.version)),
                            dialog::Cell::plain(&version.timestamp),
                            dialog::Cell::plain(&format!("{} · {}", version.user, version.changeset)),
                            dialog::Cell::plain(&history_changes(previous, version)),
                        ]
                    })
                    .collect();
                let header = [tr!("Version").to_string(), tr!("Date (UTC)").to_string(), tr!("User · changeset").to_string(), tr!("Changes").to_string()];
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| dialog::table(ui, &[0.1, 0.24, 0.24, 0.42], Some(&header), &rows));
                ui.hyperlink_to(tr!("Open on the website"), web_url);
            });
        });
        if !open {
            self.history = None;
        }
    }

    /// Shows an .osm file from the web under the data, never edited nor uploaded (a Tasking Manager task's boundary).
    pub fn import_overlay(&mut self, ctx: &egui::Context, url: String, name: String) {
        self.net.spawn(ctx, tr!("Downloading…"), move || match api::fetch_url(&url) {
            Ok(data) => NetMessage::Overlay(crate::gpx::GpxLayer::from_data(name, &data)),
            Err(e) => NetMessage::Failed(tr!("Import: {error}", error = format!("{e:#}"))),
        });
    }

    /// Opens an .osm file from the web as a new layer (remote control `import`).
    pub fn import_url(&mut self, ctx: &egui::Context, url: String) {
        self.net.spawn(ctx, tr!("Downloading…"), move || match api::fetch_url(&url) {
            Ok(data) => NetMessage::Downloaded { target_layer_uid: None, data, is_area: false },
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
        let origin_unknown = match layer.dataset.origin() {
            osm::Origin::New => false,
            // openstreetmap.org's, as such files always were
            osm::Origin::Unknown => !self.net.server.is_openstreetmap(),
            osm::Origin::Server(origin) if self.net.server.may_hold(origin) => false,
            osm::Origin::Server(_) => {
                self.layer_is_of_this_server();
                return;
            }
        };
        if self.net.token.is_none() {
            self.info(tr!("Log in to {server} first", server = self.net.server.name));
            return self.net.login(ctx);
        }
        let issues = osm::validate::validate(&layer.dataset, Some(&osm::validate::changed_scope(&layer.dataset)));
        let objects_to_check = osm::review::objects_to_check(&layer.dataset);
        let review = if objects_to_check.is_empty() && !origin_unknown {
            Review::Done(Ok(Vec::new()))
        } else {
            let (sender, receiver) = channel();
            let (server, token, ctx) = (self.net.server.expecting(layer.dataset.server.as_ref()), self.net.token.clone(), ctx.clone());
            std::thread::spawn(move || {
                if origin_unknown {
                    // the box ties the layer to the world that is served now
                    let _ = api::capabilities(&server);
                }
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
            origin_unknown,
            origin_confirmed: false,
            problems: layer.dataset.upload_problems(self.net.server.limits.way_nodes),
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
        let server = self.net.server.clone();
        let Some(token) = self.net.token.clone() else {
            // refused since the form opened
            return self.error(tr!("Log in to {server} first", server = server.name));
        };
        let Some(layer) = self.layer_mut() else { return };
        if form.origin_unknown && form.origin_confirmed {
            layer.dataset.server = Some(server.mark());
        }
        let prepared = match api::Prepared::new(&layer.dataset, &server) {
            Ok(prepared) => prepared,
            Err(e) => return self.error(tr!("Upload: {error}", error = format!("{e:#}"))),
        };
        let layer_uid = layer.uid.clone();
        let layer_server = server.expecting(layer.dataset.server.as_ref());
        if form.origin_unknown && layer_server.mark().world.is_none() {
            // it did not say its world, or did not answer yet: kept, this mark could close the layer to it for good. The
            // answer to the upload brings the right one
            layer.dataset.server = None;
        }
        let mut changeset_tags = vec![("comment".to_string(), form.comment.trim().to_string()), ("created_by".to_string(), format!("rosm {}", crate::VERSION))];
        let source = if self.net.auto_source { &form.automatic_source } else { &form.source };
        if !source.trim().is_empty() {
            changeset_tags.push(("source".into(), source.trim().into()));
        }
        let hashtags = changeset_hashtags(&form.hashtags, &form.comment);
        if !hashtags.is_empty() {
            changeset_tags.push(("hashtags".into(), hashtags));
        }
        self.net.last_comment = form.comment.clone();
        self.net.uploading = true;
        let busy_text = tr!("Uploading {count} changes to {server}…", count = prepared.count, server = server.name);
        self.net.spawn(ctx, &busy_text, move || match api::upload(&server, &token, &prepared, &changeset_tags) {
            Ok(uploaded) => NetMessage::Uploaded { layer_uid, uploaded },
            Err(e) => match (e.downcast_ref::<api::Conflict>(), e.downcast_ref::<api::Unknown>()) {
                (Some(conflict), _) => NetMessage::Conflict { layer_uid, conflict: conflict.clone(), server_data: api::fetch(&layer_server, Some(&token), conflict.kind, conflict.id, false).ok() },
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
                    if form.origin_unknown {
                        dialog::alert(ui, false, tr!("This layer does not say which server its data comes from"), |ui| {
                            ui.checkbox(&mut form.origin_confirmed, tr!("I checked: it all comes from {server}", server = self.net.server.name));
                        });
                    }
                    if let Some(changeset) = unknown_changeset {
                        dialog::alert(ui, true, &tr!("The last upload (changeset {changeset}) has an unknown outcome", changeset = changeset), |ui| {
                            ui.hyperlink_to(tr!("Check the changeset on the website"), self.net.server.page(&format!("changeset/{changeset}")));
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
                        // those of the comment are sent too: shown as long as nothing else is typed
                        let from_comment = changeset_hashtags("", &form.comment);
                        let hint = if from_comment.is_empty() { tr!("#project").to_string() } else { from_comment };
                        columns[1].add(egui::TextEdit::singleline(&mut form.hashtags).hint_text(hint).desired_width(f32::INFINITY))
                            .on_hover_text(tr!("The hashtags of the comment are added by themselves"));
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
                        && (!form.origin_unknown || form.origin_confirmed)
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
                    if dialog::button_key(ui, tr!("Upload"), Some(&with_local_key_names(tr!("Ctrl+Enter"))), ButtonKind::Primary, can_send)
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
        if self.net.conflict.is_none() && !self.net.conflict_queue.is_empty() {
            self.net.conflict = Some(self.net.conflict_queue.remove(0));
        }
        if let Some(mut state) = self.net.conflict.take() {
            let mut choice = None;
            let (kind, id) = (state.conflict.kind, state.conflict.id);
            let server_data = state.server_data.clone();
            let theirs = server_data.as_deref().and_then(|data| data.by_id(kind, id).map(|prim| (data, prim)));
            let mine = self.layers.iter().find(|layer| layer.uid == state.layer_uid).and_then(|layer| layer.dataset.by_id(kind, id).map(|prim| (&layer.dataset, prim)));
            let title = if state.during_upload { tr!("Conflict: nothing was uploaded") } else { tr!("Conflict with the server's version") };
            let remaining = self.net.conflict_queue.len();
            let (_, close_clicked) = dialog::modal(ctx, "conflict", 520.0, DialogHeader::new(title).icon(icon!("error"), dialog::ICON_RED), |ui| {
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
                    let geometry_differs = match (mine, theirs) {
                        (Some((my_data, my_prim)), Some((their_data, their_prim))) => geometry_signature(my_data, my_prim) != geometry_signature(their_data, their_prim),
                        _ => false,
                    };
                    let differing_keys = differing_tag_keys(&my_tags, &their_tags);
                    if differing_keys.is_empty() && !geometry_differs {
                        dialog::hint(ui, tr!("No differences: only the version number changed on the server."));
                    } else {
                        // one row per difference: click the side to keep
                        let column_width = (ui.available_width() - 2.0 * 12.0) / 3.0;
                        egui::Grid::new("conflict_choices").num_columns(3).max_col_width(column_width).spacing([12.0, 6.0]).striped(true).show(ui, |ui| {
                            dialog::label(ui, tr!("Key"));
                            dialog::label(ui, tr!("Yours{version}", version = version_suffix(mine)));
                            dialog::label(ui, tr!("Server{version}", version = version_suffix(theirs)));
                            ui.end_row();
                            let value_of = |tags: &[(String, String)], key: &str| tags.iter().find(|tag| tag.0 == key).map_or(tr!("absent").to_string(), |tag| tag.1.clone());
                            for key in &differing_keys {
                                let take_theirs = state.theirs_for_tag.entry(key.clone()).or_insert(false);
                                ui.label(RichText::new(key).monospace());
                                if ui.radio(!*take_theirs, value_of(&my_tags, key)).clicked() {
                                    *take_theirs = false;
                                }
                                if ui.radio(*take_theirs, value_of(&their_tags, key)).clicked() {
                                    *take_theirs = true;
                                }
                                ui.end_row();
                            }
                            if geometry_differs {
                                let geometry_label = |side: Option<(&DataSet, osm::Primitive)>| side.map(|(data, prim)| geometry_summary(data, prim)).unwrap_or_default();
                                ui.label(RichText::new(tr!("Geometry")).italics());
                                if ui.radio(!state.geometry_theirs, geometry_label(mine)).clicked() {
                                    state.geometry_theirs = false;
                                }
                                if ui.radio(state.geometry_theirs, geometry_label(theirs)).clicked() {
                                    state.geometry_theirs = true;
                                }
                                ui.end_row();
                            }
                        });
                        dialog::hint(ui, tr!("Pick the value to keep on each line. The result is uploaded as your version."));
                    }
                    if remaining > 0 {
                        dialog::hint(ui, tr!("{count} more conflicts after this one.", count = remaining));
                    }
                });
                dialog::footer(ui, |ui| {
                    if dialog::button(ui, tr!("Later"), ButtonKind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(Resolve::Later);
                    }
                    dialog::spacer(ui, 300.0);
                    if dialog::button(ui, tr!("Take the server's version"), ButtonKind::Plain, theirs.is_some()).clicked() {
                        choice = Some(Resolve::Theirs);
                    }
                    if dialog::button(ui, tr!("Apply"), ButtonKind::Primary, theirs.is_some()).on_hover_text(tr!("The chosen values replace the server's on the next upload")).clicked() {
                        choice = Some(Resolve::Chosen);
                    }
                });
            });
            if close_clicked {
                choice = Some(Resolve::Later);
            }
            match (choice, server_data.as_deref(), self.layers.iter_mut().find(|layer| layer.uid == state.layer_uid)) {
                (None, ..) => self.net.conflict = Some(state),
                (Some(Resolve::Later), ..) => {
                    if state.during_upload {
                        self.info(tr!("Conflict unresolved: the upload is still to do"));
                    } else {
                        self.info(tr!("Conflict unresolved: the upload will report it again"));
                    }
                }
                (Some(resolution), Some(server_data), Some(layer)) => {
                    match resolution {
                        Resolve::Theirs => {
                            layer.dataset.merge(server_data, Some((kind, id)));
                        }
                        _ => resolve_with_choices(&mut layer.dataset, server_data, kind, id, &state.theirs_for_tag, state.geometry_theirs),
                    }
                    if state.during_upload {
                        self.info(with_local_key_names(tr!("Conflict resolved: upload again (Ctrl+Shift+↑)")));
                    } else {
                        self.info(tr!("Conflict resolved"));
                    }
                }
                _ => {}
            }
        }
    }
}

/// Keys whose value differs between the two tag lists (a missing key counts as a value).
fn differing_tag_keys(my_tags: &[(String, String)], their_tags: &[(String, String)]) -> Vec<String> {
    let mut keys: Vec<String> = my_tags.iter().chain(their_tags).map(|tag| tag.0.clone()).collect();
    keys.sort();
    keys.dedup();
    keys.retain(|key| my_tags.iter().find(|tag| &tag.0 == key) != their_tags.iter().find(|tag| &tag.0 == key));
    keys
}

/// Our version with the server's values where chosen, numbered as the server's version so the next upload
/// replaces it. Undoable, except the version number (as in "Keep mine" before).
fn resolve_with_choices(dataset: &mut DataSet, server_data: &DataSet, kind: osm::Kind, id: i64, theirs_for_tag: &std::collections::BTreeMap<String, bool>, geometry_theirs: bool) {
    let (Some(prim), Some(their_prim)) = (dataset.by_id(kind, id), server_data.by_id(kind, id)) else { return };
    // the server's nodes and members we lack (our edited object itself is kept)
    dataset.merge(server_data, None);
    let (my_tags, their_tags) = (dataset.tag_pairs(prim), server_data.tag_pairs(their_prim));
    let mut tags: Vec<(String, String)> = my_tags.iter().filter(|tag| !theirs_for_tag.get(&tag.0).copied().unwrap_or(false)).cloned().collect();
    tags.extend(their_tags.iter().filter(|tag| theirs_for_tag.get(&tag.0).copied().unwrap_or(false)).cloned());
    let mut edit = dataset.edit();
    let tags = edit.intern_tags(&tags);
    edit.set_tags(prim, tags);
    if geometry_theirs {
        match (prim, their_prim) {
            (osm::Primitive::Node(node), osm::Primitive::Node(their_node)) => edit.move_node(node, server_data.nodes[their_node as usize].pos),
            (osm::Primitive::Way(way), osm::Primitive::Way(their_way)) => {
                let nodes: Option<Vec<u32>> = server_data.ways[their_way as usize]
                    .nodes
                    .iter()
                    .map(|&node| edit.dataset().by_id(osm::Kind::Node, server_data.nodes[node as usize].meta.id).and_then(|prim| if let osm::Primitive::Node(i) = prim { Some(i) } else { None }))
                    .collect();
                if let Some(nodes) = nodes {
                    edit.set_way_nodes(way, nodes);
                }
            }
            (osm::Primitive::Relation(relation), osm::Primitive::Relation(their_relation)) => {
                let members = server_data.relations[their_relation as usize]
                    .members
                    .iter()
                    .map(|member| osm::Member { kind: member.kind, id: member.id, role: edit.intern(server_data.strings.str(member.role)) })
                    .collect();
                edit.set_members(relation, members);
            }
            _ => {}
        }
    }
    edit.commit(tr!("Resolve conflict"));
    dataset.set_version(prim, server_data.meta(their_prim).version);
}

/// "52.1234, 4.5678", "12 nodes", "3 members".
fn geometry_summary(data: &DataSet, prim: osm::Primitive) -> String {
    match prim {
        osm::Primitive::Node(i) => {
            let (lat, lon) = osm::mercator_to_latlon(data.nodes[i as usize].pos);
            format!("{}, {}", i18n::format_decimal(lat, 6), i18n::format_decimal(lon, 6))
        }
        osm::Primitive::Way(i) => tr!("{count} nodes", count = data.ways[i as usize].nodes.len()),
        osm::Primitive::Relation(i) => tr!("{count} members", count = data.relations[i as usize].members.len()),
    }
}

/// The changeset's `hashtags`, separated by ";": those typed in their field, then those found in the comment, which
/// keeps them (as JOSM: the Tasking Manager writes its own there).
fn changeset_hashtags(typed: &str, comment: &str) -> String {
    let separator = |c: char| c.is_whitespace() || c == ';' || c == ',';
    let typed = typed.split(separator).map(|word| word.trim_start_matches('#')).filter(|word| !word.is_empty());
    // "#1" is more likely a number than a hashtag
    let in_comment = comment.split(separator).filter_map(|word| word.strip_prefix('#')).map(|word| word.trim_end_matches(['.', ':', '!', '?', ')'])).filter(|word| {
        word.chars().count() > 1 && word.starts_with(char::is_alphanumeric) && word.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    });
    let mut hashtags: Vec<String> = Vec::new();
    let mut length = 0;
    for hashtag in typed.chain(in_comment).map(|word| format!("#{word}")) {
        // the API refuses a value over 255 characters
        let new_length = length + hashtag.chars().count() + 1;
        if !hashtags.contains(&hashtag) && new_length <= 256 {
            hashtags.push(hashtag);
            length = new_length;
        }
    }
    hashtags.join(";")
}

pub struct HistoryWindow {
    kind: osm::Kind,
    id: i64,
    versions: Vec<api::HistoryVersion>,
}

/// What a version changed compared with the one before: "created", tags added, changed, removed, geometry.
fn history_changes(previous: Option<&api::HistoryVersion>, version: &api::HistoryVersion) -> String {
    let Some(previous) = previous else { return tr!("created").to_string() };
    if !version.visible {
        return tr!("deleted").to_string();
    }
    let mut changes: Vec<String> = Vec::new();
    if !previous.visible {
        changes.push(tr!("restored").to_string());
    }
    for (key, value) in &version.tags {
        match previous.tags.iter().find(|tag| &tag.0 == key) {
            None => changes.push(format!("+{key}={value}")),
            Some(old) if &old.1 != value => changes.push(format!("{key}: {} → {value}", old.1)),
            _ => {}
        }
    }
    changes.extend(previous.tags.iter().filter(|old| !version.tags.iter().any(|tag| tag.0 == old.0)).map(|old| format!("−{}", old.0)));
    if previous.geometry != version.geometry {
        changes.push(if previous.size != version.size { tr!("geometry ({before} → {after})", before = previous.size, after = version.size) } else { tr!("geometry").to_string() });
    }
    if changes.is_empty() { tr!("no visible change").to_string() } else { changes.join(", ") }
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
    Chosen,
    Theirs,
    Later,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashtags_come_from_the_field_and_the_comment() {
        let comment = "#hotosm-project-62112 Mapped roads in Ampanihy Ouest, Madagascar #missingmaps #msf #mdgBaA";
        assert_eq!(changeset_hashtags("", comment), "#hotosm-project-62112;#missingmaps;#msf;#mdgBaA");
        assert_eq!(changeset_hashtags("#msf mine", "Roads #msf, house #1 a#b"), "#msf;#mine");
        assert_eq!(changeset_hashtags(" ", "Roads"), "");
        assert_eq!(changeset_hashtags(&"x".repeat(250), "#abc #abcdef"), format!("#{}", "x".repeat(250)));
    }

    #[test]
    fn resolves_tag_by_tag_with_the_server_version() {
        let mut dataset = osm::read_osm("<osm><node id='1' version='1' lat='1' lon='1'><tag k='name' v='a'/><tag k='shop' v='x'/></node></osm>").unwrap();
        let mut edit = dataset.edit();
        edit.set_tag(osm::Primitive::Node(0), "name", Some("mine"));
        edit.set_tag(osm::Primitive::Node(0), "shop", Some("mine"));
        edit.commit("t");
        let server = osm::read_osm("<osm><node id='1' version='3' lat='2' lon='2'><tag k='name' v='theirs'/><tag k='shop' v='theirs'/></node></osm>").unwrap();
        let choices = std::collections::BTreeMap::from([("shop".to_string(), true)]);
        resolve_with_choices(&mut dataset, &server, osm::Kind::Node, 1, &choices, true);
        let node = osm::Primitive::Node(0);
        assert_eq!((dataset.tag(node, "name"), dataset.tag(node, "shop")), (Some("mine"), Some("theirs")));
        assert_eq!(dataset.nodes[0].pos, server.nodes[0].pos);
        assert_eq!((dataset.nodes[0].meta.version, dataset.nodes[0].meta.modified), (3, true));
    }

    #[test]
    fn a_server_that_has_not_answered_does_not_close_a_layer_to_itself() {
        use crate::app::test_app::{Settings, TestApp};
        // nothing listens there
        let mut rosm = TestApp::start(&Settings::with_server("private:http://127.0.0.1:1\t\t"));
        rosm.app.add_layer("From JOSM".into(), osm::read_osm("<osm><node id='1' action='modify' version='1' lat='1' lon='1'/></osm>").unwrap(), None, None);
        rosm.app.net.token = Some("test".into());
        rosm.app.open_upload(&rosm.ctx.clone());
        let mut form = rosm.app.net.upload_form.take().unwrap();
        assert!(form.origin_unknown);
        form.origin_confirmed = true;
        rosm.app.start_upload(&rosm.ctx.clone(), &form);
        // marked with the address alone, it would be refused once the server says its world
        assert!(rosm.app.net.uploading && rosm.app.layer().unwrap().dataset.server.is_none());
    }

    #[test]
    fn an_accepted_upload_is_not_offered_again() {
        use crate::app::test_app::{Settings, TestApp};
        let mut rosm = TestApp::start(&Settings::default());
        rosm.draw_node();
        let layer_uid = rosm.app.layer().unwrap().uid.clone();
        // accepted, with an answer that says nothing of the object sent
        let uploaded = api::Uploaded { changeset: 42, diff: Vec::new(), server: rosm.app.net.server.mark() };
        rosm.app.net.message_sender.send(NetMessage::Uploaded { layer_uid, uploaded }).unwrap();
        rosm.frame(Vec::new());
        assert!(rosm.screen().contains("Uploaded (changeset 42)"));
        let layer = rosm.app.layer().unwrap();
        // the upload form asks to check that changeset first, after a restart too
        assert_eq!((layer.dataset.pending_changeset, layer.unsaved()), (Some(42), true));
    }

    #[test]
    fn history_lists_what_changed() {
        let version = |number: u32, tags: &[(&str, &str)], geometry: &str| api::HistoryVersion {
            version: number,
            timestamp: String::new(),
            user: String::new(),
            changeset: 0,
            visible: true,
            tags: tags.iter().map(|&(k, v)| (k.to_string(), v.to_string())).collect(),
            geometry: geometry.to_string(),
            size: 0,
        };
        let (first, second) = (version(1, &[("a", "1"), ("b", "1")], "x"), version(2, &[("a", "2"), ("c", "1")], "y"));
        assert_eq!(history_changes(Some(&first), &second), "a: 1 → 2, +c=1, −b, geometry");
        assert_eq!(history_changes(None, &first), "created");
    }

    #[test]
    fn only_the_upload_reply_ends_the_upload() {
        assert!(!NetMessage::Failed("download".into()).ends_upload());
        assert!(!NetMessage::User("me".into()).ends_upload());
        assert!(NetMessage::UploadFailed("upload".into()).ends_upload());
    }
}
