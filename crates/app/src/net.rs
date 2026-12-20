//! OSM account and server round trips from the UI: login, download, upload, conflicts.
//! Network work runs on threads; results come back as messages read each frame.

use crate::app::App;
use api::Server;
use egui::{Color32, Key, RichText};
use osm::DataSet;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

pub enum Msg {
    LoggedIn { token: String, user: String },
    User(String),
    Failed(String),
    Downloaded { into: Option<String>, ds: DataSet },
    Uploaded { layer: String, up: api::Uploaded },
    Conflict { layer: String, conflict: api::Conflict, server: Option<DataSet> },
    Unknown { layer: String, unknown: api::Unknown },
}

pub struct UploadForm {
    comment: String,
    source: String,
    hashtags: String,
    /// The user confirmed the blocked changeset left nothing on the server.
    checked: bool,
    /// Validation of what is sent, run when the form opens.
    issues: Vec<osm::validate::Issue>,
    /// The user chose to send despite validation errors.
    force: bool,
    /// The comment got the keyboard when the form opened (only then: the other fields must stay reachable).
    focused: bool,
    /// The list of objects is unfolded.
    detail: bool,
}

pub struct ConflictState {
    layer: String,
    conflict: api::Conflict,
    server: Option<DataSet>,
}

pub struct Net {
    pub server: Server,
    pub token: Option<String>,
    pub user: Option<String>,
    /// What the network is doing now (status bar), if anything.
    pub busy: Option<String>,
    uploading: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    cancel: Arc<AtomicBool>,
    form: Option<UploadForm>,
    last_comment: String,
    conflict: Option<ConflictState>,
    /// Automated runs (script, screenshot) may only upload to a server on this machine.
    automated: bool,
}

impl Net {
    /// Server from ROSM_SERVER (a local test server URL, or "dev:<client id>"), production otherwise.
    pub fn new(automated: bool) -> Net {
        let server = match std::env::var("ROSM_SERVER") {
            Ok(s) if s.starts_with("dev:") => Server::dev(&s[4..]),
            Ok(s) if !s.is_empty() => Server::local(&s),
            _ => Server::production(),
        };
        // ROSM_TOKEN only for local test servers: a real token stays in the system keychain
        let token = std::env::var("ROSM_TOKEN").ok().filter(|_| server.is_local()).or_else(|| api::token::load(&server));
        let (tx, rx) = channel();
        let net = Net { server, token, user: None, busy: None, uploading: false, tx, rx, cancel: Arc::default(), form: None, last_comment: String::new(), conflict: None, automated };
        if let Some(t) = net.token.clone() {
            let (tx, server) = (net.tx.clone(), net.server.clone());
            std::thread::spawn(move || {
                // the stored token may have been revoked on the website
                let _ = tx.send(match api::user_name(&server, &t) {
                    Ok(u) => Msg::User(u),
                    Err(e) => Msg::Failed(format!("Compte OSM : {e:#}")),
                });
            });
        }
        net
    }

    fn spawn(&mut self, ctx: &egui::Context, what: &str, job: impl FnOnce() -> Msg + Send + 'static) {
        self.busy = Some(what.to_string());
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
    }

    pub fn login(&mut self, ctx: &egui::Context) {
        if self.automated && !self.server.is_local() {
            // checks never open the user's browser on a real server
            let _ = self.tx.send(Msg::Failed("Connexion bloquée : exécution automatique (--script, --screenshot) sur un serveur réel".into()));
            return;
        }
        self.cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        let (server, cancel) = (self.server.clone(), self.cancel.clone());
        self.spawn(ctx, "Connexion à OSM : autorisez rosm dans le navigateur…", move || {
            let open = |url: &str| {
                if server.is_local() {
                    // test server: play the browser (follow the redirect to our callback)
                    let url = url.to_string();
                    std::thread::spawn(move || {
                        let _ = ureq::get(&url).call();
                    });
                } else if let Err(e) = webbrowser::open(url) {
                    eprintln!("navigateur : {e}; ouvrez {url}");
                }
            };
            match api::login(&server, open, &cancel).and_then(|t| Ok((api::user_name(&server, &t)?, t))) {
                Ok((user, token)) => Msg::LoggedIn { token, user },
                Err(e) => Msg::Failed(format!("Connexion : {e:#}")),
            }
        });
    }

    /// A dialog that must stop editing (shortcuts included) is open.
    pub fn modal_open(&self) -> bool {
        self.uploading || self.form.is_some() || self.conflict.is_some()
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
        while let Ok(m) = self.net.rx.try_recv() {
            self.net.busy = None;
            match m {
                Msg::LoggedIn { token, user } => {
                    if !self.net.server.is_local() {
                        if let Err(e) = api::token::save(&self.net.server, &token) {
                            self.error(format!("{e:#} (connecté pour cette session seulement)"));
                        }
                    }
                    self.info(format!("Connecté à {} en tant que {user}", self.net.server.name));
                    self.net.token = Some(token);
                    self.net.user = Some(user);
                }
                Msg::User(u) => self.net.user = Some(u),
                Msg::Failed(e) => {
                    self.net.uploading = false;
                    self.error(e);
                }
                Msg::Downloaded { into, ds } => {
                    let n = ds.nodes.len() + ds.ways.len() + ds.rels.len();
                    match into.and_then(|uid| self.layers.iter_mut().find(|l| l.uid == uid)) {
                        Some(l) => {
                            let r = l.ds.merge(&ds, None);
                            let kept = if r.kept_mine > 0 { format!(", {} objets modifiés localement conservés", r.kept_mine) } else { String::new() };
                            self.info(format!("Téléchargé : {} nouveaux, {} mis à jour{kept}", r.added, r.updated));
                        }
                        None => {
                            let k = self.layers.len() + 1;
                            self.add_layer(format!("Données OSM {k}"), ds, None, None);
                            self.info(format!("Téléchargé : {n} objets"));
                        }
                    }
                }
                Msg::Uploaded { layer, up } => {
                    self.net.uploading = false;
                    if let Some(l) = self.layers.iter_mut().find(|l| l.uid == layer) {
                        l.upload_blocked = None;
                        match l.ds.apply_diff(&up.diff) {
                            Ok(()) => {
                                // autosave this frame: a crash must not leave pre-upload data to send again
                                self.last_autosave = f64::NEG_INFINITY;
                                let n = up.diff.len();
                                self.info(format!("Envoyé : {n} objets, groupe de modifications {}", up.changeset));
                            }
                            Err(e) => self.error(format!("Envoyé (groupe {}), mais la réponse n'a pas pu être appliquée : {e}. Rechargez la zone avant de continuer.", up.changeset)),
                        }
                    }
                }
                Msg::Unknown { layer, unknown } => {
                    self.net.uploading = false;
                    if let Some(l) = self.layers.iter_mut().find(|l| l.uid == layer) {
                        l.upload_blocked = Some(unknown.changeset);
                    }
                    self.error(format!(
                        "Envoi incertain : {unknown}. Vérifiez {}/changeset/{} avant de renvoyer (sinon risque de doublons).",
                        self.net.server.web, unknown.changeset
                    ));
                }
                Msg::Conflict { layer, conflict, server } => {
                    self.net.uploading = false;
                    self.net.conflict = Some(ConflictState { layer, conflict, server });
                }
            }
        }
    }

    /// Downloads the visible area, into the active layer or a new one.
    pub fn download(&mut self, ctx: &egui::Context, new_layer: bool) {
        let v = self.view.visible();
        let ((s, w), (n, e)) = (osm::to_latlon([v[0], v[1]]), osm::to_latlon([v[2], v[3]]));
        self.download_area(ctx, [w, s, e, n], new_layer);
    }

    /// Downloads `b` (WGS84 [minlon, minlat, maxlon, maxlat]) into the active layer or a new one.
    pub fn download_area(&mut self, ctx: &egui::Context, b: [f64; 4], new_layer: bool) {
        if (b[2] - b[0]) * (b[3] - b[1]) > api::MAX_AREA {
            return self.error(format!("Zone trop grande pour l'API ({:.2} degré², max {}) : zoomez avant de télécharger", (b[2] - b[0]) * (b[3] - b[1]), api::MAX_AREA));
        }
        let into = if new_layer { None } else { self.layer().map(|l| l.uid.clone()) };
        let (server, token) = (self.net.server.clone(), self.net.token.clone());
        self.net.spawn(ctx, "Téléchargement…", move || match api::download(&server, token.as_deref(), b) {
            Ok(ds) => Msg::Downloaded { into, ds },
            Err(e) => Msg::Failed(format!("Téléchargement : {e:#}")),
        });
    }

    pub fn open_upload(&mut self, ctx: &egui::Context) {
        if self.net.modal_open() {
            return;
        }
        let Some(l) = self.layer() else { return self.error("Aucun calque à envoyer") };
        if l.ds.changes().total() == 0 {
            return self.info("Rien à envoyer dans ce calque");
        }
        if self.net.token.is_none() {
            self.info("Connectez-vous d'abord à OSM");
            return self.net.login(ctx);
        }
        let last = self.net.last_comment.clone();
        let issues = osm::validate::validate(&l.ds, Some(&osm::validate::changed_scope(&l.ds)));
        self.net.form = Some(UploadForm { comment: last, source: String::new(), hashtags: String::new(), checked: false, issues, force: false, focused: false, detail: false });
    }

    fn start_upload(&mut self, ctx: &egui::Context, form: &UploadForm) {
        if self.net.automated && !self.net.server.is_local() {
            return self.error("Envoi bloqué : une exécution automatique (--script, --screenshot) n'envoie que vers un serveur local");
        }
        let (Some(l), Some(token)) = (self.layer(), self.net.token.clone()) else { return };
        let prepared = match api::Prepared::new(&l.ds) {
            Ok(p) => p,
            Err(e) => return self.error(format!("Envoi : {e:#}")),
        };
        let layer = l.uid.clone();
        let mut tags = vec![("comment".to_string(), form.comment.trim().to_string()), ("created_by".to_string(), concat!("rosm ", env!("CARGO_PKG_VERSION")).to_string())];
        if !form.source.trim().is_empty() {
            tags.push(("source".into(), form.source.trim().into()));
        }
        if !form.hashtags.trim().is_empty() {
            tags.push(("hashtags".into(), form.hashtags.trim().into()));
        }
        self.net.last_comment = form.comment.clone();
        self.net.uploading = true;
        let server = self.net.server.clone();
        let what = format!("Envoi de {} modifications vers {}…", prepared.count, server.name);
        self.net.spawn(ctx, &what, move || match api::upload(&server, &token, &prepared, &tags) {
            Ok(up) => Msg::Uploaded { layer, up },
            Err(e) => match (e.downcast_ref::<api::Conflict>(), e.downcast_ref::<api::Unknown>()) {
                (Some(c), _) => Msg::Conflict { layer, conflict: c.clone(), server: api::fetch(&server, Some(&token), c.kind, c.id).ok() },
                (_, Some(u)) => Msg::Unknown { layer, unknown: u.clone() },
                _ => Msg::Failed(format!("Envoi : {e:#}")),
            },
        });
    }

    /// Upload form, blocking "sending" dialog and conflict dialog.
    pub fn net_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as d, Head, Kind};
        use crate::icons::icon;
        if let Some(mut form) = self.net.form.take() {
            let counts = self.layer().map(|l| l.ds.changes()).unwrap_or_default();
            let problems = self.layer().map(|l| l.ds.upload_problems()).unwrap_or_default();
            let list = self.layer().map(|l| l.ds.change_list()).unwrap_or_default();
            let blocked = self.layer().and_then(|l| l.upload_blocked);
            let mut save_osc = false;
            let mut show_results = false;
            let mut keep = true;
            let mut send = false;
            let title = format!("Envoyer vers {}", self.net.server.name);
            let (_, x) = d::modal(ctx, "upload", 460.0, Head::new(&title).icon(icon!("upload"), d::ICON_BLUE), |ui| {
                d::body(ui, |ui| {
                    change_counts(ui, &[(counts.create, "à créer", Color32::from_rgb(0x6f, 0xbf, 0x73)), (counts.modify, "à modifier", Color32::from_rgb(0x6a, 0xa3, 0xe6)), (counts.delete, "à supprimer", Color32::from_rgb(0xe5, 0x73, 0x6b))]);
                    ui.horizontal(|ui| {
                        let chevron = if form.detail { icon!("chevron-down") } else { icon!("chevron-right") };
                        let r = ui.add(egui::Button::image_and_text(egui::Image::new(chevron).fit_to_exact_size(egui::vec2(10.0, 10.0)).tint(crate::theme::WEAK), RichText::new("Détail des objets").color(d::LABEL)).frame(false));
                        if r.clicked() {
                            form.detail = !form.detail;
                        }
                        d::hint(ui, format!("{} lignes", list.len()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| save_osc = ui.link("Enregistrer le .osc…").clicked());
                    });
                    if form.detail {
                        egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for l in list.iter().take(1000) {
                                ui.monospace(l);
                            }
                        });
                    }
                    if !problems.is_empty() {
                        d::alert(ui, true, "Envoi impossible", |ui| {
                            for p in problems.iter().take(8) {
                                ui.label(p);
                            }
                        });
                    }
                    let (errors, warnings) = crate::validation::count(&form.issues);
                    if errors + warnings > 0 {
                        let head = format!("{}, {}", plural(warnings, "avertissement", "aucun avertissement"), plural(errors, "erreur", "aucune erreur"));
                        d::alert(ui, errors > 0, &head, |ui| {
                            for i in form.issues.iter().take(6) {
                                ui.label(format!("{} : {}", i.code.title(), i.message));
                            }
                            show_results = ui.link("Voir les résultats et corriger…").clicked();
                            if errors > 0 {
                                ui.checkbox(&mut form.force, "Envoyer malgré les erreurs");
                            }
                        });
                    }
                    if let Some(cs) = blocked {
                        d::alert(ui, true, &format!("Le dernier envoi (groupe {cs}) a un résultat inconnu"), |ui| {
                            ui.hyperlink_to("Vérifier le groupe sur le site", format!("{}/changeset/{cs}", self.net.server.web));
                            ui.checkbox(&mut form.checked, "J'ai vérifié : ce groupe est vide, je peux renvoyer");
                        });
                    }
                    ui.add_space(4.0);
                    d::label_note(ui, "Commentaire", "obligatoire");
                    let r = ui.add(egui::TextEdit::multiline(&mut form.comment).char_limit(255).desired_rows(3).desired_width(f32::INFINITY));
                    if !std::mem::replace(&mut form.focused, true) {
                        r.request_focus();
                    }
                    ui.horizontal(|ui| {
                        d::hint(ui, "Ce que vous avez fait et pourquoi.");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| d::hint(ui, format!("{} / 255", form.comment.chars().count())));
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |c| {
                        d::label(&mut c[0], "Source");
                        c[0].add(egui::TextEdit::singleline(&mut form.source).hint_text("survey, Bing, cadastre…").desired_width(f32::INFINITY));
                        d::label(&mut c[1], "Hashtags");
                        c[1].add(egui::TextEdit::singleline(&mut form.hashtags).hint_text("#projet").desired_width(f32::INFINITY));
                    });
                    if let Some(u) = &self.net.user {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                            crate::icons::paint(ui, icon!("user"), r.center(), 14.0, d::HINT);
                            d::hint(ui, "Envoyé en tant que");
                            ui.label(RichText::new(u).color(crate::theme::MENU_TEXT));
                        });
                    }
                });
                d::footer(ui, |ui| {
                    let errors = crate::validation::count(&form.issues).0;
                    let ok = form.comment.trim().chars().count() >= 3 && problems.is_empty() && (blocked.is_none() || form.checked) && (errors == 0 || form.force);
                    if d::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        keep = false;
                    }
                    let ctrl_enter = ui.input(|i| i.modifiers.command && i.key_pressed(Key::Enter));
                    if d::button_key(ui, "Envoyer", Some("Ctrl+Entrée"), Kind::Primary, ok).on_disabled_hover_text("Écrivez un commentaire (et cochez « Envoyer malgré les erreurs » s'il y en a)").clicked() || (ok && ctrl_enter) {
                        send = true;
                    }
                });
            });
            keep &= !x;
            if save_osc {
                if let (Some(l), Some(path)) = (self.layer(), rfd::FileDialog::new().add_filter("osmChange", &["osc"]).set_file_name("envoi.osc").save_file()) {
                    if let Err(e) = std::fs::write(&path, l.ds.write_osc(0)) {
                        self.error(format!("Écriture de {} : {e}", path.display()));
                    }
                }
            }
            if show_results {
                // the form closes: the user fixes what is listed, then opens it again
                self.validate_layer(true);
            } else if send {
                self.start_upload(ctx, &form);
            } else if keep {
                self.net.form = Some(form);
            }
        }
        if self.net.uploading {
            // editing during an upload would be lost when the server's answer is applied
            d::modal(ctx, "uploading", 380.0, Head::new("Envoi en cours").no_close(), |ui| {
                d::body(ui, |ui| {
                    ui.label(self.net.busy.clone().unwrap_or_default());
                    // indeterminate bar: the server gives no progress
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
                    let t = (ui.input(|i| i.time) * 0.6).fract() as f32;
                    let seg = egui::Rect::from_x_y_ranges(r.left() + (r.width() * 1.4 * t - r.width() * 0.4).max(0.0)..=(r.left() + r.width() * 1.4 * t).min(r.right()), r.y_range());
                    ui.painter().rect_filled(r, 2.0, Color32::from_rgb(0x2a, 0x2d, 0x33));
                    ui.painter().rect_filled(seg, 2.0, crate::theme::ACCENT);
                    ui.ctx().request_repaint();
                    d::hint(ui, "Les modifications sont bloquées jusqu'à la réponse du serveur.");
                });
            });
        }
        if let Some(c) = self.net.conflict.take() {
            let mut choice = None;
            let theirs = c.server.as_ref().and_then(|s| s.by_id(c.conflict.kind, c.conflict.id).map(|p| (s, p)));
            let mine = self.layers.iter().find(|l| l.uid == c.layer).and_then(|l| l.ds.by_id(c.conflict.kind, c.conflict.id).map(|p| (&l.ds, p)));
            let (_, x) = d::modal(ctx, "conflict", 460.0, Head::new("Conflit : rien n'a été envoyé").icon(icon!("error"), d::ICON_RED), |ui| {
                d::body(ui, |ui| {
                    let what = match c.conflict.kind {
                        osm::Kind::Node => "Le nœud",
                        osm::Kind::Way => "La voie",
                        osm::Kind::Rel => "La relation",
                    };
                    let done = if c.conflict.kind == osm::Kind::Node { "modifié" } else { "modifiée" };
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(format!("{what} "));
                        ui.label(RichText::new(c.conflict.id.to_string()).color(d::STRONG));
                        ui.label(format!(" a été {done} sur le serveur depuis votre téléchargement."));
                    });
                    d::hint(ui, RichText::new(&c.conflict.message).monospace().text());
                    ui.add_space(4.0);
                    let ver = |x: Option<(&DataSet, osm::Prim)>| x.map(|(s, p)| format!(" (v{})", s.meta(p).version)).unwrap_or_default();
                    let tags = |x: Option<(&DataSet, osm::Prim)>| x.map(|(s, p)| s.tag_pairs(p)).unwrap_or_default();
                    let (a, b) = (tags(mine), tags(theirs));
                    let mut keys: Vec<&String> = a.iter().map(|t| &t.0).collect();
                    keys.extend(b.iter().map(|t| &t.0).filter(|k| !a.iter().any(|t| &t.0 == *k)));
                    let get = |v: &[(String, String)], k: &str| v.iter().find(|t| t.0 == k).map(|t| t.1.clone());
                    let mut differ = 0;
                    let rows: Vec<[d::Cell; 3]> = keys
                        .iter()
                        .map(|k| {
                            let (x, y) = (get(&a, k), get(&b, k));
                            let diff = x != y;
                            differ += usize::from(diff);
                            let cell = |v: Option<String>| match v {
                                Some(v) => d::Cell { diff, ..d::Cell::plain(&v) },
                                None => d::Cell { diff, absent: true, ..d::Cell::plain("absent") },
                            };
                            [d::Cell::plain(k), cell(x), cell(y)]
                        })
                        .collect();
                    d::table(ui, &[0.3, 0.35, 0.35], Some(&["Clé".to_string(), format!("La vôtre{}", ver(mine)), format!("Serveur{}", ver(theirs))]), &rows);
                    let geo = match (mine, theirs) {
                        (Some((m, p)), Some((s, q))) if geometry(m, p) == geometry(s, q) => " La géométrie est identique.",
                        (Some(_), Some(_)) => " La géométrie diffère aussi.",
                        _ => "",
                    };
                    d::hint(ui, format!("{}.{geo}", plural(differ, "différence", "Aucune différence de tags")));
                });
                d::footer(ui, |ui| {
                    if d::button(ui, "Plus tard", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(Resolve::Later);
                    }
                    d::spacer(ui, 290.0);
                    if d::button(ui, "Prendre celle du serveur", Kind::Plain, theirs.is_some()).clicked() {
                        choice = Some(Resolve::Theirs);
                    }
                    if d::button(ui, "Garder la mienne", Kind::Plain, theirs.is_some()).on_hover_text("Votre version remplacera celle du serveur au prochain envoi").clicked() {
                        choice = Some(Resolve::Mine);
                    }
                });
            });
            if x {
                choice = Some(Resolve::Later);
            }
            match (choice, c.server.as_ref(), self.layers.iter_mut().find(|l| l.uid == c.layer)) {
                (None, ..) => self.net.conflict = Some(c),
                (Some(Resolve::Later), ..) => self.info("Conflit non résolu : l'envoi reste à faire"),
                (Some(how), Some(server), Some(l)) => {
                    let (k, id) = (c.conflict.kind, c.conflict.id);
                    if how == Resolve::Mine {
                        // take the server's version number, keep our content
                        let v = server.by_id(k, id).map(|p| server.meta(p).version);
                        if let (Some(v), Some(p)) = (v, l.ds.by_id(k, id)) {
                            l.ds.set_version(p, v);
                        }
                    } else {
                        l.ds.merge(server, Some((k, id)));
                    }
                    self.info("Conflit résolu : relancez l'envoi (Ctrl+Shift+↑)");
                }
                _ => {}
            }
        }
    }
}

/// "2 avertissements", "1 erreur", or `none` for zero.
pub fn plural(n: usize, word: &str, none: &str) -> String {
    match n {
        0 => none.to_string(),
        1 => format!("1 {word}"),
        n => format!("{n} {word}s"),
    }
}

/// What the server compares besides tags: position, node list or members, by OSM id.
fn geometry(d: &DataSet, p: osm::Prim) -> String {
    match p {
        osm::Prim::Node(i) => format!("{:?}", d.nodes[i as usize].pos),
        osm::Prim::Way(i) => d.ways[i as usize].nodes.iter().map(|&n| d.nodes[n as usize].meta.id.to_string()).collect::<Vec<_>>().join(","),
        osm::Prim::Rel(i) => d.rels[i as usize].members.iter().map(|m| format!("{}{}{}", m.kind.name(), m.id, d.strings.str(m.role))).collect::<Vec<_>>().join(","),
    }
}

/// The three counters at the top of the upload form; a zero is dimmed.
fn change_counts(ui: &mut egui::Ui, cells: &[(usize, &str, Color32); 3]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect(rect, 2.0, Color32::from_rgb(0x19, 0x1b, 0x1f), egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE), egui::StrokeKind::Inside);
    let w = rect.width() / 3.0;
    for (i, &(n, label, color)) in cells.iter().enumerate() {
        let x = rect.left() + w * i as f32;
        if i > 0 {
            p.vline(x, rect.y_range(), egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE));
        }
        let fg = if n == 0 { Color32::from_rgb(0x6f, 0x75, 0x7e) } else { crate::theme::TEXT };
        p.text(egui::pos2(x + 10.0, rect.top() + 7.0), egui::Align2::LEFT_TOP, n.to_string(), crate::theme::semibold(13.0), fg);
        let dot = egui::Rect::from_min_size(egui::pos2(x + 10.0, rect.bottom() - 13.0), egui::vec2(6.0, 6.0));
        p.rect_filled(dot, 0.0, if n == 0 { color.gamma_multiply(0.45) } else { color });
        p.text(egui::pos2(x + 22.0, dot.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(12.0), crate::dialog::HINT);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Resolve {
    Mine,
    Theirs,
    Later,
}
