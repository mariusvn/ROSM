//! Which OSM server rosm works with: the choice kept in the settings, the check of a private server before it is
//! used, the change of server without a restart, and the question asked when landleft (or any web page) wants rosm to
//! connect to it.
//!
//! What keeps data and servers together: each data set knows the server its objects come from (`osm::DataSet::server`,
//! saved in .osm files and autosaves): the world that answered for landleft, the address for the others. `may_mix`
//! decides what may join a layer; requests made for a layer name its world (`Server::expecting`), so that landleft
//! refuses them if it serves another one now; `api::upload` sends nothing anywhere else. A layer drawn on a private
//! server belongs to it from its first edit (`tie_new_layers`). Changing server starts a new `Net`: answers still on
//! their way from the old one are lost.
//!
//! Only the preferences choose a server for good (`App::server_choice`, saved). One accepted from the remote control is
//! used until rosm is closed (`App::choice_in_use`).

use crate::app::App;
use crate::dialog::{self, ButtonKind, DialogHeader};
use crate::icons::icon;
use crate::imagery::Source;
use crate::imagery_sources::is_tile_address;
use crate::net::Net;
use api::Server;
use i18n::tr;
use osm::{Origin, ServerMark};
use std::sync::mpsc::{channel, Receiver};

/// rosm as registered on openstreetmap.org: a public client (not a secret, PKCE protects the login).
const OSM_CLIENT_ID: &str = "1TqEz4qXtk4mhrNCQrokfxIc6IGNgzjIFsMjUYSMyhg";

#[derive(Clone, Debug, PartialEq, Default)]
pub enum ServerChoice {
    #[default]
    Production,
    /// openstreetmap.org's test server, with the client id registered there.
    Test { client_id: String },
    /// landleft, or any OSM API. `address` may be a personal one, with its key.
    /// `tiles`: XYZ address of its map, "" when unknown or when landleft gives its own.
    Private { address: String, client_id: String, name: String, tiles: String },
}

impl ServerChoice {
    /// "", "dev:<client id>" or "private:<address><Tab><client id><Tab><name><Tab><tiles>". The key of a personal address is a
    /// secret: the settings only say that there is one ("private-key:…"), and `saved_key` finds it in the keychain.
    pub fn from_setting(setting: &str, saved_key: impl FnOnce(&Server) -> Option<String>) -> ServerChoice {
        if let Some(client_id) = setting.strip_prefix("dev:") {
            return ServerChoice::Test { client_id: client_id.to_string() };
        }
        let Some((kind, rest)) = setting.split_once(':').filter(|(kind, _)| matches!(*kind, "private" | "private-key")) else { return ServerChoice::Production };
        let mut fields = rest.split('\t').map(str::to_string);
        let mut field = || fields.next().unwrap_or_default();
        let (mut address, client_id, name, tiles) = (field(), field(), field(), field());
        if kind == "private-key" {
            if let Some(key) = Server::private(&address, "", "").ok().and_then(|server| saved_key(&server)) {
                address = format!("{address}/k/{key}");
            }
        }
        ServerChoice::Private { address, client_id, name, tiles }
    }

    pub fn to_setting(&self) -> String {
        match self {
            ServerChoice::Production => String::new(),
            ServerChoice::Test { client_id } => format!("dev:{client_id}"),
            ServerChoice::Private { client_id, name, tiles, .. } => {
                let kind = if self.server().is_ok_and(|server| server.key().is_some()) { "private-key" } else { "private" };
                let plain = |text: &str| text.replace(char::is_control, " ");
                format!("{kind}:{}\t{}\t{}\t{}", self.shown_address(), plain(client_id), plain(name), plain(tiles))
            }
        }
    }

    /// The address without its key.
    fn shown_address(&self) -> String {
        match self {
            ServerChoice::Private { address, .. } => self.server().map(|server| server.web).unwrap_or_else(|_| address.clone()),
            _ => String::new(),
        }
    }

    pub fn openstreetmap() -> Server {
        Server::production(OSM_CLIENT_ID)
    }

    pub fn server(&self) -> anyhow::Result<Server> {
        match self {
            ServerChoice::Production => Ok(Self::openstreetmap()),
            ServerChoice::Test { client_id } => Ok(Server::dev(client_id)),
            ServerChoice::Private { address, client_id, name, .. } => Server::private(address, client_id, name),
        }
    }
}

/// The server of this run when the ROSM_SERVER variable names one: it wins over the settings, and stays.
pub fn server_of_environment() -> Option<Server> {
    let setting = std::env::var("ROSM_SERVER").ok()?;
    Some(match setting.strip_prefix("dev:") {
        Some(client_id) => Server::dev(client_id),
        None if setting.is_empty() => ServerChoice::openstreetmap(),
        None => Server::private(&setting, "", "").unwrap_or_else(|_| Server::local(&setting)),
    })
}

/// openstreetmap.org or its test server.
fn is_openstreetmap(mark: &ServerMark) -> bool {
    [ServerChoice::openstreetmap(), Server::dev("")].iter().any(|server| *mark == server.mark())
}

/// Whether objects of these two origins may be in one layer. A file that does not say where it comes from may only
/// meet openstreetmap.org's data, as nearly all such files come from there.
pub fn may_mix(mine: Origin, theirs: Origin) -> bool {
    match (mine, theirs) {
        (Origin::New, _) | (_, Origin::New) | (Origin::Unknown, Origin::Unknown) => true,
        (Origin::Server(mine), Origin::Server(theirs)) => mine == theirs,
        (Origin::Unknown, Origin::Server(server)) | (Origin::Server(server), Origin::Unknown) => is_openstreetmap(server),
    }
}

/// openstreetmap.org's data and a file that does not say where it comes from (`may_mix` allows no other): together they
/// are openstreetmap.org's, and may not go to a private server any more. None: `osm` finds the mark by itself.
pub fn mark_once_mixed(mine: Origin, theirs: Origin) -> Option<ServerMark> {
    match (mine, theirs) {
        (Origin::Unknown, Origin::Server(server)) | (Origin::Server(server), Origin::Unknown) => Some(server.clone()),
        _ => None,
    }
}

pub fn origin_name(origin: Origin) -> String {
    match origin {
        // two worlds can have been served at the same address
        Origin::Server(ServerMark { address, world: Some(world) }) => tr!("{address} (world {id})", address = address, id = world.get(..8).unwrap_or(world)),
        Origin::Server(server) => server.address.clone(),
        _ => tr!("an unknown server").to_string(),
    }
}

/// How far the change to another server is.
#[derive(Default)]
enum Step {
    #[default]
    Asked,
    /// The server that answered, which knows its world and its limits, and the program there.
    Checking(Receiver<Result<(Server, String), String>>),
    Failed(String),
    /// Done; the program that answers.
    Connected(String),
}

/// Another program or a web page asks rosm to work on its server (remote control). Nothing is done, not even a request
/// to that server, before the user accepts.
pub struct ConnectionRequest {
    choice: ServerChoice,
    server: Server,
    step: Step,
}

/// The server part of the preferences, while they are open.
pub struct ServerForm {
    /// 0: openstreetmap.org, 1: its test server, 2: a private one.
    kind: u8,
    test_client_id: String,
    address: String,
    client_id: String,
    tiles: String,
    step: Step,
}

/// `dialog::error_line` on as many lines as it takes: the system's own messages are long.
fn error_text(ui: &mut egui::Ui, error: &str) {
    ui.add(egui::Label::new(egui::RichText::new(error).color(dialog::ICON_RED)).wrap());
}

impl ServerForm {
    pub fn new(current: &ServerChoice) -> ServerForm {
        let mut form = ServerForm { kind: 0, test_client_id: String::new(), address: current.shown_address(), client_id: String::new(), tiles: String::new(), step: Step::Asked };
        match current {
            ServerChoice::Production => {}
            ServerChoice::Test { client_id } => (form.kind, form.test_client_id) = (1, client_id.clone()),
            ServerChoice::Private { client_id, tiles, .. } => (form.kind, form.client_id, form.tiles) = (2, client_id.clone(), tiles.clone()),
        }
        form
    }

    /// What is chosen, None when rosm uses it already and will at the next start (`saved`).
    fn new_choice(&self, in_use: &ServerChoice, saved: &ServerChoice) -> Option<ServerChoice> {
        let trimmed = |text: &str| text.trim().to_string();
        let choice = match self.kind {
            0 => ServerChoice::Production,
            1 => ServerChoice::Test { client_id: trimmed(&self.test_client_id) },
            _ => {
                let (address, name) = match in_use {
                    // shown without its key and its name: it keeps them
                    ServerChoice::Private { address, name, .. } if self.address.trim() == in_use.shown_address() => (address.clone(), name.clone()),
                    _ => (trimmed(&self.address), String::new()),
                };
                ServerChoice::Private { address, client_id: trimmed(&self.client_id), name, tiles: trimmed(&self.tiles) }
            }
        };
        if choice == *in_use {
            return (in_use != saved).then(|| in_use.clone());
        }
        Some(choice)
    }

    fn tiles_are_usable(&self) -> bool {
        let tiles = self.tiles.trim();
        self.kind != 2 || tiles.is_empty() || is_tile_address(tiles)
    }
}

impl App {
    /// The map of the private server in use: the address typed in the preferences, else landleft's own. None: it is not
    /// known, or the server is openstreetmap.org.
    pub(crate) fn server_map(&self) -> Option<Source> {
        let server = &self.net.server;
        if server.is_openstreetmap() {
            return None;
        }
        let typed = match &self.choice_in_use {
            ServerChoice::Private { tiles, .. } if !self.net.server_is_fixed && is_tile_address(tiles) => Some(tiles.clone()),
            _ => None,
        };
        // the token is the server's: an address typed may lead elsewhere
        let (url, max_zoom, token) = match typed {
            Some(url) => (url, 19, None),
            // only landleft says its world
            None if server.mark().world.is_some() => (format!("{}/{{z}}/{{x}}/{{y}}.png", server.api), 20, self.net.token.clone().filter(|_| server.key().is_none())),
            None => return None,
        };
        Some(Source { id: format!("server.{url}"), name: server.name.clone(), url, max_zoom, attribution: server.name.clone(), conns: 4, custom: false, live: true, token })
    }

    /// `/landleft_connect` of the remote control: opens the question. Only one at a time, and it does not change under
    /// the user's pointer: the others are ignored.
    pub fn ask_to_connect(&mut self, address: String, name: String) {
        if self.connection_request.is_some() {
            return;
        }
        let choice = ServerChoice::Private { address, client_id: String::new(), name, tiles: String::new() };
        // checked by `remote::parse` already
        let Ok(server) = choice.server() else { return };
        if self.net.server_is_fixed {
            return self.error(tr!("{server} asks to connect, but ROSM_SERVER sets the server of this run", server = server.name));
        }
        let is_current = server.api == self.net.server.api;
        let step = if is_current { Step::Connected(String::new()) } else { Step::Asked };
        self.connection_request = Some(ConnectionRequest { choice, server, step });
        self.splash = None;
    }

    /// Goes to the server of `choice`, after asking it what it is unless it is openstreetmap.org. `for_good`: see
    /// `use_server`.
    fn start_connecting(&mut self, ctx: &egui::Context, choice: &ServerChoice, for_good: bool) -> Step {
        let mut server = match choice.server() {
            Ok(server) => server,
            Err(e) => return Step::Failed(format!("{e:#}")),
        };
        if server.is_openstreetmap() {
            return self.use_server(ctx, choice.clone(), server, String::new(), for_good);
        }
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let answer = api::capabilities(&server).map_err(|e| format!("{e:#}"));
            let _ = sender.send(answer.map(|capabilities| {
                server.limits = capabilities.limits;
                (server, capabilities.generator)
            }));
            ctx.request_repaint();
        });
        Step::Checking(receiver)
    }

    /// Reads the answer of the server being checked, and goes to it if it is one.
    fn follow_connecting(&mut self, ctx: &egui::Context, choice: Option<&ServerChoice>, step: Step, for_good: bool) -> Step {
        let Step::Checking(receiver) = step else { return step };
        match (receiver.try_recv(), choice) {
            (Ok(Ok((server, generator))), Some(choice)) => self.use_server(ctx, choice.clone(), server, generator, for_good),
            (Ok(Err(error)), _) => Step::Failed(error),
            (Err(std::sync::mpsc::TryRecvError::Empty), _) => Step::Checking(receiver),
            _ => Step::Asked,
        }
    }

    /// Works with `server` from now on, at the next start too if it is `for_good` (chosen in the preferences). Layers stay
    /// open and stay tied to their own server.
    fn use_server(&mut self, ctx: &egui::Context, choice: ServerChoice, server: Server, generator: String, for_good: bool) -> Step {
        if self.net.server_is_fixed || self.net.modal_open() {
            return Step::Asked;
        }
        if let Some(key) = server.key().filter(|_| for_good && !self.net.automated) {
            // the settings do not hold it
            if let Err(e) = api::token::save(&server, key) {
                return Step::Failed(format!("{e:#}"));
            }
        }
        // what was drawn until now was drawn on the server being left
        self.tie_new_layers();
        let net = Net::with_server(ctx, server, self.net.automated);
        self.net.cancel_login();
        let auto_source = self.net.auto_source;
        self.net = net;
        self.net.auto_source = auto_source;
        if for_good {
            self.server_choice = choice.clone();
        }
        self.choice_in_use = choice;
        self.server_form = None;
        // these belong to the server just left
        self.notes.clear();
        self.history = None;
        self.remote.pending_select.clear();
        self.set_server_presets(Default::default());
        self.net.fetch_presets(ctx);
        self.info(tr!("rosm works on {server}", server = self.net.server.name));
        Step::Connected(generator)
    }

    /// A layer of new objects only belongs to the private server in use from its first edit there: nothing else would keep
    /// an invented town from openstreetmap.org once rosm is back on it. Called at each frame, and before the server
    /// changes or a layer is saved.
    pub(crate) fn tie_new_layers(&mut self) {
        let mark = (!self.net.server.is_openstreetmap()).then(|| self.net.server.mark());
        for layer in &mut self.layers {
            let was_edited = std::mem::replace(&mut layer.server_checked_version, layer.dataset.version) != layer.dataset.version;
            let Some(mark) = &mark else { continue };
            let needs_mark = match &layer.dataset.server {
                None => was_edited,
                // tied before the server had said its world
                Some(tied) => tied.world.is_none() && mark.world.is_some() && tied.address == mark.address,
            };
            if needs_mark {
                let previous = layer.dataset.server.take();
                layer.dataset.server = if layer.dataset.origin() == Origin::New { Some(mark.clone()) } else { previous };
            }
        }
    }

    /// Before copied objects join the active layer: what comes from a private server may not enter data that can go to
    /// openstreetmap.org. Says why not.
    pub(crate) fn may_paste(&mut self, copied_from: Option<ServerMark>) -> bool {
        let Some(source) = copied_from.filter(|mark| !is_openstreetmap(mark)) else { return true };
        let on_private_server = !self.net.server.is_openstreetmap();
        let Some(layer) = self.layer_mut() else { return true };
        let is_possible = match layer.dataset.origin() {
            Origin::Server(mark) => !is_openstreetmap(mark),
            // `tie_new_layers` follows
            Origin::New if on_private_server => true,
            Origin::New if layer.dataset.nodes.iter().all(|node| node.meta.deleted) => {
                layer.dataset.server = Some(source.clone());
                true
            }
            _ => false,
        };
        if !is_possible {
            self.error(tr!("These objects come from {origin}: they cannot be pasted into data for openstreetmap.org", origin = origin_name(Origin::Server(&source))));
        }
        is_possible
    }

    /// Whether the active layer can be updated from the server in use, as far as is known before asking it with
    /// `Server::expecting`; says why not.
    pub(crate) fn layer_is_of_this_server(&mut self) -> bool {
        let Some(layer) = self.layer() else { return false };
        let origin = layer.dataset.origin();
        let is_possible = match origin {
            Origin::New => true,
            Origin::Unknown => self.net.server.is_openstreetmap(),
            Origin::Server(mark) => self.net.server.may_hold(mark),
        };
        if is_possible {
            return true;
        }
        self.error(tr!("This layer comes from {origin}, not from {server}: change server in the preferences", origin = origin_name(origin), server = self.net.server.name));
        false
    }

    /// The layer that takes what is downloaded now: the active one, None for a new one, also when the active layer
    /// comes from another server. The answer has the last word (`NetMessage::Downloaded`).
    pub(crate) fn download_target(&self, new_layer: bool) -> Option<&crate::app::Layer> {
        self.layer().filter(|_| !new_layer).filter(|layer| match layer.dataset.origin() {
            Origin::New => true,
            Origin::Unknown => self.net.server.is_openstreetmap(),
            Origin::Server(mark) => self.net.server.seems_to_hold(mark),
        })
    }

    /// The question of a `ConnectionRequest`, then how it went and the login.
    pub fn connection_dialog(&mut self, ctx: &egui::Context) {
        // an upload, its form or a conflict come first: they are about the server in use
        if self.net.modal_open() {
            return;
        }
        let Some(mut request) = self.connection_request.take() else { return };
        request.step = self.follow_connecting(ctx, Some(&request.choice), request.step, false);
        let (mut connect, mut log_in, mut close) = (false, false, false);
        let current = self.net.server.name.clone();
        let has_other_layers = self.layers.iter().any(|layer| match layer.dataset.origin() {
            Origin::New => false,
            Origin::Unknown => true,
            Origin::Server(mark) => mark.address != request.server.identity(),
        });
        let header = DialogHeader::new(tr!("Connect to a Private Server")).icon(icon!("cloud-sync"), dialog::ICON_BLUE);
        let (_, close_clicked) = dialog::modal(ctx, "connection_request", 460.0, header, |ui| {
            dialog::body(ui, |ui| {
                if let Step::Connected(generator) = &request.step {
                    ui.label(tr!("rosm works on {server}", server = self.net.server.name));
                    if !generator.is_empty() {
                        dialog::hint(ui, tr!("{program} answers there.", program = generator));
                    }
                    if self.net.token.is_none() {
                        dialog::hint(ui, tr!("Log in to upload your changes: your browser opens the server's page."));
                    }
                    return;
                }
                ui.label(tr!("{server} asks rosm to work on it.", server = request.server.name));
                ui.horizontal(|ui| {
                    dialog::label(ui, tr!("Address"));
                    ui.label(egui::RichText::new(&request.server.web).monospace().color(dialog::STRONG));
                });
                if request.server.key().is_some() {
                    dialog::hint(ui, tr!("This personal address logs you in by itself."));
                }
                dialog::hint(ui, tr!("Your downloads and uploads will go there instead of {server}. Accept only if you know this server.", server = current));
                dialog::hint(ui, tr!("This lasts until rosm is closed: only the preferences choose the server it starts with."));
                if has_other_layers {
                    dialog::hint(ui, tr!("The layers already open stay tied to the server they come from."));
                }
                match &request.step {
                    Step::Checking(_) => {
                        dialog::hint(ui, tr!("Connecting…"));
                    }
                    Step::Failed(error) => error_text(ui, error),
                    _ => {}
                }
            });
            dialog::footer(ui, |ui| {
                let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
                if let Step::Connected(_) = request.step {
                    let offers_login = self.net.token.is_none();
                    let label = if offers_login { tr!("Later") } else { tr!("Close") };
                    close = dialog::button(ui, label, if offers_login { ButtonKind::Plain } else { ButtonKind::Primary }, true).clicked() || escape;
                    log_in = offers_login && dialog::button(ui, tr!("Log in…"), ButtonKind::Primary, true).clicked();
                } else {
                    close = dialog::button(ui, tr!("Refuse"), ButtonKind::Plain, true).clicked() || escape;
                    // no key does it: one typed for something else must not accept
                    let label = if matches!(request.step, Step::Failed(_)) { tr!("Try again") } else { tr!("Connect") };
                    connect = dialog::button(ui, label, ButtonKind::Primary, !matches!(request.step, Step::Checking(_))).clicked();
                }
            });
        });
        if connect {
            request.step = self.start_connecting(ctx, &request.choice, false);
        }
        if log_in {
            self.net.login(ctx);
        }
        if !(close || close_clicked || log_in) {
            self.connection_request = Some(request);
        }
    }

    /// "OSM server" in the preferences.
    pub(crate) fn server_preferences(&mut self, ui: &mut egui::Ui) {
        if self.net.server_is_fixed {
            dialog::hint(ui, tr!("{server}, set by ROSM_SERVER for this run", server = self.net.server.name));
            return;
        }
        let mut form = self.server_form.take().unwrap_or_else(|| ServerForm::new(&self.choice_in_use));
        let was_connected = matches!(form.step, Step::Connected(_));
        form.step = self.follow_connecting(ui.ctx(), form.new_choice(&self.choice_in_use, &self.server_choice).as_ref(), form.step, true);
        if !was_connected && matches!(form.step, Step::Connected(_)) {
            form.address = self.choice_in_use.shown_address();
        }
        // what is being checked does not change meanwhile
        ui.add_enabled_ui(!matches!(form.step, Step::Checking(_)), |ui| {
            ui.radio_value(&mut form.kind, 0, "openstreetmap.org");
            ui.radio_value(&mut form.kind, 1, tr!("OSM test server (master.apis.dev.openstreetmap.org)"));
            if form.kind == 1 {
                ui.add(egui::TextEdit::singleline(&mut form.test_client_id).hint_text(tr!("OAuth client id registered on the test server")).desired_width(320.0));
            }
            ui.radio_value(&mut form.kind, 2, tr!("Private server (landleft or another OSM API)"));
            if form.kind == 2 {
                ui.add(egui::TextEdit::singleline(&mut form.address).hint_text(tr!("Address, such as http://192.168.1.24:8080")).desired_width(320.0));
                ui.add(egui::TextEdit::singleline(&mut form.client_id).hint_text(tr!("OAuth client id (landleft: leave empty)")).desired_width(320.0));
                let tiles = ui.add(egui::TextEdit::singleline(&mut form.tiles).hint_text(tr!("Map tiles, XYZ address (landleft: leave empty)")).desired_width(320.0));
                if form.tiles_are_usable() {
                    dialog::hint(ui, tr!("Background of the download window, such as https://example.org/{z}/{x}/{y}.png"));
                } else {
                    dialog::mark_invalid(ui, &tiles);
                    dialog::error_line(ui, tr!("Write an address such as https://example.org/{z}/{x}/{y}.png"));
                }
            }
        });
        let choice = form.new_choice(&self.choice_in_use, &self.server_choice);
        let can_apply = choice.is_some() && form.tiles_are_usable() && !matches!(form.step, Step::Checking(_)) && !self.net.modal_open();
        ui.horizontal(|ui| {
            if dialog::button(ui, tr!("Use this server"), ButtonKind::Primary, can_apply).clicked() {
                form.step = self.start_connecting(ui.ctx(), &choice.unwrap_or_default(), true);
            }
            if matches!(form.step, Step::Connected(_)) && self.net.token.is_none() && self.net.busy.is_none() && dialog::button(ui, tr!("Log in…"), ButtonKind::Plain, true).clicked() {
                self.net.login(ui.ctx());
            }
        });
        match &form.step {
            Step::Checking(_) => {
                dialog::hint(ui, tr!("Connecting…"));
            }
            Step::Failed(error) => error_text(ui, error),
            Step::Connected(generator) if !generator.is_empty() => {
                dialog::hint(ui, tr!("rosm works on {server} ({program})", server = self.net.server.name, program = generator));
            }
            _ => {
                dialog::hint(ui, tr!("rosm works on {server}", server = self.net.server.name));
            }
        }
        self.server_form = Some(form);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_app::{landleft, Settings, TestApp};
    use crate::keymap::Action;

    const WORLD: &str = "0123456789abcdef0123456789abcdef";

    fn is_on_openstreetmap(rosm: &TestApp) -> bool {
        rosm.app.net.server.api == "https://api.openstreetmap.org"
    }

    /// rosm on a private server chosen in its settings, which has said its world.
    fn on_landleft() -> (TestApp, ServerMark) {
        let (address, _) = landleft(WORLD);
        let mut rosm = TestApp::start(&Settings::with_server(&private(&address, "Town").to_setting()));
        while rosm.app.net.server.mark().world.is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        rosm.frame(Vec::new());
        let mark = rosm.app.net.server.mark();
        (rosm, mark)
    }

    fn go_to_openstreetmap(rosm: &mut TestApp) {
        rosm.app.use_server(&rosm.ctx.clone(), ServerChoice::Production, ServerChoice::openstreetmap(), String::new(), true);
        assert!(is_on_openstreetmap(rosm));
    }

    fn upload_is_refused(rosm: &mut TestApp) -> bool {
        // logged in: only the origin of the layer can stop it
        rosm.app.net.token = Some("test".into());
        rosm.app.run(&rosm.ctx.clone(), Action::Upload);
        let refused = !rosm.app.net.modal_open();
        assert_eq!(refused, api::Prepared::new(&rosm.app.layer().unwrap().dataset, &rosm.app.net.server).is_err());
        refused
    }

    #[test]
    fn starts_on_openstreetmap_unless_the_settings_say_otherwise() {
        assert!(is_on_openstreetmap(&TestApp::start(&Settings::default())));
        // empty, damaged, written by an earlier version
        for setting in ["", " ", "\u{0}", "private", "private-key", "Private:http://a", "http://127.0.0.1:9077", "1", "{\"private\":1}"] {
            let rosm = TestApp::start(&Settings::with_server(setting));
            assert!(is_on_openstreetmap(&rosm) && rosm.app.server_choice == ServerChoice::Production, "{setting:?}");
        }
    }

    #[test]
    fn an_unusable_private_server_is_announced() {
        for setting in ["private:", "private:not an address\t\t", "private:ftp://a\t\t", "private-key:http://a b\t\tTown"] {
            let mut rosm = TestApp::start(&Settings::with_server(setting));
            assert!(is_on_openstreetmap(&rosm), "{setting:?}");
            assert!(rosm.screen().contains("rosm works on openstreetmap.org: the private server of the preferences cannot be used"), "{setting:?}");
            // as long as the user has not chosen, it is said again
            assert!(rosm.restart().screen().contains("cannot be used"), "{setting:?}");
        }
        assert!(!TestApp::start(&Settings::default()).screen().contains("cannot be used"));
    }

    #[test]
    fn a_request_does_nothing_without_a_click_and_lasts_until_rosm_closes() {
        let (address, requests) = landleft(WORLD);
        let mut rosm = TestApp::start(&Settings::default());
        rosm.app.ask_to_connect(format!("{address}/k/sEcret/api"), "openstreetmap.org".into());
        let screen = rosm.screen();
        assert!(screen.contains(&address) && !screen.contains("sEcret"), "{screen}");
        // typed for something else
        for key in [egui::Key::Enter, egui::Key::Space, egui::Key::Y] {
            rosm.frame(vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        }
        assert!(is_on_openstreetmap(&rosm) && requests.lock().unwrap().is_empty());
        rosm.click("Refuse");
        assert!(rosm.app.connection_request.is_none() && is_on_openstreetmap(&rosm) && requests.lock().unwrap().is_empty());

        rosm.app.ask_to_connect(format!("{address}/k/sEcret/api"), "Town".into());
        rosm.click("Connect");
        rosm.wait_for("landleft answers there.");
        assert_eq!(rosm.app.net.server.identity(), address);
        assert!(!rosm.screen().contains("sEcret"));
        assert!(is_on_openstreetmap(&rosm.restart()));
    }

    #[test]
    fn the_preferences_choose_for_good_and_lead_back() {
        let (address, _) = landleft(WORLD);
        let mut rosm = TestApp::start(&Settings::default());
        // accepted for this run, then kept
        rosm.app.ask_to_connect(address.clone(), "Town".into());
        rosm.click("Connect");
        rosm.wait_for("landleft answers there.");
        rosm.click("Later");
        rosm.app.preferences_open = true;
        rosm.click("Connection");
        rosm.click("Use this server");
        rosm.wait_for(&format!("rosm works on Town ({}) (landleft)", address.trim_start_matches("http://")));
        let mut rosm = rosm.restart();
        assert_eq!(rosm.app.net.server.identity(), address);
        // the way back: one choice, one button
        rosm.app.preferences_open = true;
        rosm.click("Connection");
        rosm.click("openstreetmap.org");
        rosm.click("Use this server");
        assert!(is_on_openstreetmap(&rosm));
        assert!(is_on_openstreetmap(&rosm.restart()));
    }

    #[test]
    fn leaving_a_server_accepted_for_this_run_keeps_the_saved_one() {
        let (saved, _) = landleft(WORLD);
        let (asked, _) = landleft("ffffffffffffffffffffffffffffffff");
        let mut rosm = TestApp::start(&Settings::with_server(&private(&saved, "").to_setting()));
        rosm.app.ask_to_connect(asked.clone(), String::new());
        rosm.click("Connect");
        rosm.wait_for("landleft answers there.");
        assert_eq!(rosm.app.net.server.identity(), asked);
        assert_eq!(rosm.restart().app.net.server.identity(), saved);
    }

    #[test]
    fn a_file_does_not_change_the_server() {
        let mut rosm = TestApp::start(&Settings::default());
        let path = std::env::temp_dir().join(format!("rosm-test-{}-private.osm", std::process::id()));
        std::fs::write(&path, format!("<osm version='0.6' server='http://127.0.0.1:1' world='{WORLD}'><node id='1' version='1' lat='1' lon='1'/></osm>")).unwrap();
        // opened, then as the autosave of the last session
        for uid in [None, Some("recovered".to_string())] {
            rosm.app.open(&rosm.ctx.clone(), path.clone(), uid);
            let layer_count = rosm.app.layers.len();
            while rosm.app.layers.len() == layer_count {
                rosm.frame(Vec::new());
            }
            assert!(is_on_openstreetmap(&rosm));
            assert!(matches!(rosm.app.layer().unwrap().dataset.origin(), Origin::Server(_)));
        }
        std::fs::remove_file(path).unwrap();
        assert!(is_on_openstreetmap(&rosm.restart()));
    }

    #[test]
    fn a_private_server_is_named_when_downloading_and_uploading() {
        let (mut rosm, _) = on_landleft();
        let name = rosm.app.net.server.name.clone();
        rosm.app.run(&rosm.ctx.clone(), Action::Download);
        assert!(rosm.screen().contains(&format!("Download from {name}")));
        rosm.click("Cancel");
        rosm.app.download_area(&rosm.ctx.clone(), [0.0, 0.0, 0.1, 0.1], false);
        assert_eq!(rosm.app.net.busy, Some(format!("Downloading from {name}…")));
        rosm.wait_for("Downloaded: 1 objects");
        rosm.draw_node();
        assert!(!upload_is_refused(&mut rosm));
        assert!(rosm.screen().contains(&format!("Upload to {name}")));
        // nothing changes on openstreetmap.org
        let mut rosm = TestApp::start(&Settings::default());
        rosm.draw_node();
        assert!(!upload_is_refused(&mut rosm));
        assert!(rosm.screen().contains("Upload to openstreetmap.org"));
        assert_eq!(rosm.app.layer().unwrap().dataset.server, None);
    }

    #[test]
    fn what_is_drawn_on_a_private_server_never_goes_to_openstreetmap() {
        let (mut rosm, mark) = on_landleft();
        rosm.draw_node();
        assert_eq!(rosm.app.layer().unwrap().dataset.server.as_ref(), Some(&mark));
        assert!(!upload_is_refused(&mut rosm));
        rosm.click("Cancel");
        go_to_openstreetmap(&mut rosm);
        assert!(upload_is_refused(&mut rosm));
        // saved and opened again, as the autosave after a restart
        let file = osm::write_osm(&rosm.app.layer().unwrap().dataset);
        let mut rosm = rosm.restart();
        rosm.app.add_layer("Recovered".into(), osm::read_osm(&file).unwrap(), None, None);
        assert!(upload_is_refused(&mut rosm));
        rosm.draw_node();
        assert!(upload_is_refused(&mut rosm));
    }

    #[test]
    fn a_layer_belongs_to_the_private_server_from_its_first_edit_there() {
        // begun on openstreetmap.org, and left alone on the private server
        let (address, _) = landleft(WORLD);
        let server = Server::private(&address, "", "").unwrap();
        let mut rosm = TestApp::start(&Settings::default());
        rosm.draw_node();
        rosm.app.use_server(&rosm.ctx.clone(), private(&address, ""), server.clone(), String::new(), false);
        rosm.frame(Vec::new());
        assert_eq!(rosm.app.layer().unwrap().dataset.server, None);
        // the edit and the change of server in the same frame; the server has not said its world yet
        rosm.app.ensure_layer();
        let mut edit = rosm.app.layer_mut().unwrap().dataset.edit();
        edit.add_node([0.0, 0.0], Default::default());
        edit.commit("test");
        go_to_openstreetmap(&mut rosm);
        assert_eq!(rosm.app.layer().unwrap().dataset.server, Some(ServerMark { address: address.clone(), world: None }));
        assert!(upload_is_refused(&mut rosm));
        // once it has, the layer can still go there
        api::capabilities(&server).unwrap();
        rosm.app.use_server(&rosm.ctx.clone(), private(&address, ""), server.clone(), String::new(), false);
        rosm.frame(Vec::new());
        assert_eq!(rosm.app.layer().unwrap().dataset.server, Some(server.mark()));
        assert!(!upload_is_refused(&mut rosm));
    }

    #[test]
    fn copied_objects_of_a_private_server_stay_out_of_openstreetmap_data() {
        let (mut rosm, mark) = on_landleft();
        rosm.draw_node();
        rosm.app.layer_mut().unwrap().selection = vec![osm::Primitive::Node(0)];
        rosm.app.run(&rosm.ctx.clone(), Action::Copy);
        go_to_openstreetmap(&mut rosm);
        let mut paste_into = |data: &str| {
            rosm.app.add_layer("Target".into(), osm::read_osm(data).unwrap(), None, None);
            let count = rosm.app.layer().unwrap().dataset.nodes.len();
            rosm.app.run(&rosm.ctx.clone(), Action::Paste);
            let dataset = &rosm.app.layer().unwrap().dataset;
            (dataset.nodes.len() - count, dataset.server.clone())
        };
        let numbered = "<node id='1' version='1' lat='1' lon='1'/></osm>";
        let osm_org = ServerChoice::openstreetmap().mark();
        assert_eq!(paste_into(&format!("<osm server='{}'>{numbered}", osm_org.address)), (0, Some(osm_org)));
        assert_eq!(paste_into(&format!("<osm>{numbered}")), (0, None));
        assert_eq!(paste_into("<osm><node id='-1' lat='1' lon='1'/></osm>"), (0, None));
        // an empty layer takes them, and their server with them
        assert_eq!(paste_into("<osm/>"), (1, Some(mark.clone())));
        assert_eq!(paste_into(&format!("<osm server='{}' world='{WORLD}'>{numbered}", mark.address)), (1, Some(mark)));
        // what comes from openstreetmap.org is pasted as before
        rosm.app.clipboard.as_mut().unwrap().server = None;
        rosm.app.add_layer("Target".into(), osm::read_osm(&format!("<osm>{numbered}")).unwrap(), None, None);
        rosm.app.run(&rosm.ctx.clone(), Action::Paste);
        assert_eq!(rosm.app.layer().unwrap().dataset.nodes.len(), 2);
    }

    #[test]
    fn layers_of_two_servers_are_not_merged() {
        let (mut rosm, _) = on_landleft();
        rosm.draw_node();
        go_to_openstreetmap(&mut rosm);
        rosm.app.add_layer("Real".into(), osm::read_osm("<osm><node id='1' version='1' lat='1' lon='1'/></osm>").unwrap(), None, None);
        for (source, target) in [(0, 1), (1, 0)] {
            rosm.app.merge_layer(source, target);
            assert_eq!(rosm.app.layers.len(), 2);
        }
    }

    fn private(address: &str, name: &str) -> ServerChoice {
        ServerChoice::Private { address: address.into(), client_id: String::new(), name: name.into(), tiles: String::new() }
    }

    const TILES: &str = "https://tiles.example.org/{z}/{x}/{y}.png";

    fn with_tiles(address: &str, tiles_address: &str) -> ServerChoice {
        let mut choice = private(address, "");
        if let ServerChoice::Private { tiles, .. } = &mut choice {
            *tiles = tiles_address.into();
        }
        choice
    }

    #[test]
    fn downloading_shows_the_map_of_the_server() {
        let map_of = |rosm: &TestApp| rosm.app.server_map().map(|source| (source.url, source.token));
        assert_eq!(map_of(&TestApp::start(&Settings::default())), None);

        let (address, requests) = landleft(WORLD);
        let mut rosm = TestApp::start(&Settings::with_server(&private(&address, "Town").to_setting()));
        rosm.app.net.token = Some("sEcret".into());
        while rosm.app.net.server.mark().world.is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let landleft_map = format!("{address}/{{z}}/{{x}}/{{y}}.png");
        assert_eq!(map_of(&rosm), Some((landleft_map, Some("sEcret".into()))));
        rosm.app.run(&rosm.ctx.clone(), Action::Download);
        let start = std::time::Instant::now();
        while !requests.lock().unwrap().iter().any(|request| request.ends_with(".png")) {
            assert!(start.elapsed().as_secs() < 20);
            rosm.frame(Vec::new());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!rosm.screen().contains("© OpenStreetMap contributors"));

        // an address of the preferences wins, and does not get the token
        rosm.app.choice_in_use = with_tiles(&address, TILES);
        assert_eq!(map_of(&rosm), Some((TILES.into(), None)));
        go_to_openstreetmap(&mut rosm);
        assert_eq!(map_of(&rosm), None);

        // a server that does not say its world is not landleft: its map is not guessed
        let (other, _) = landleft("");
        let mut rosm = TestApp::start(&Settings::default());
        rosm.app.use_server(&rosm.ctx.clone(), private(&other, ""), Server::private(&other, "", "").unwrap(), String::new(), false);
        api::capabilities(&rosm.app.net.server).unwrap();
        assert_eq!(map_of(&rosm), None);
    }

    #[test]
    fn the_tags_of_the_world_are_offered_while_rosm_works_on_it() {
        let offers_canal_street = |rosm: &mut TestApp| crate::panels::tests::type_new_value(rosm, "highway", "canal").contains("canal_street");
        let (mut rosm, _) = on_landleft();
        rosm.draw_node();
        rosm.app.layer_mut().unwrap().selection = vec![osm::Primitive::Node(0)];
        let start = std::time::Instant::now();
        while rosm.app.presets.own_and_server_items().1.is_empty() {
            assert!(start.elapsed().as_secs() < 20);
            rosm.frame(Vec::new());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(offers_canal_street(&mut rosm));
        assert_eq!(rosm.app.presets.search("canal street", None).len(), 1);
        go_to_openstreetmap(&mut rosm);
        assert!(!offers_canal_street(&mut rosm));
        assert!(rosm.app.presets.search("canal street", None).is_empty());
    }

    #[test]
    fn choices_survive_a_restart() {
        let no_key = |_: &Server| panic!("no key to look for");
        for choice in [ServerChoice::Production, ServerChoice::Test { client_id: "id".into() }, private("http://127.0.0.1:8080", "Languedoc"), private("http://127.0.0.1:8080", ""), with_tiles("http://127.0.0.1:8080", TILES)] {
            assert_eq!(ServerChoice::from_setting(&choice.to_setting(), no_key), choice);
        }
        // as earlier versions wrote them
        assert_eq!(ServerChoice::from_setting("private:http://127.0.0.1:8080\t\tTown", no_key), private("http://127.0.0.1:8080", "Town"));
        assert_eq!(ServerChoice::from_setting("dev:", no_key), ServerChoice::Test { client_id: String::new() });
        assert_eq!(ServerChoice::from_setting("http://127.0.0.1:9077", no_key), ServerChoice::Production);
    }

    #[test]
    fn the_key_of_a_personal_address_stays_out_of_the_settings() {
        let personal = private("http://host:8080/k/secret/api", "a\tb");
        let setting = personal.to_setting();
        assert!(!setting.contains("secret"), "{setting}");
        let again = ServerChoice::from_setting(&setting, |server| (server.identity() == "http://host:8080").then(|| "secret".to_string()));
        assert_eq!(again.server().unwrap().key(), Some("secret"));
        // gone from the keychain: the server stays, and asks for a login
        assert_eq!(ServerChoice::from_setting(&setting, |_| None).server().unwrap().key(), None);
        assert_eq!(ServerForm::new(&personal).address, "http://host:8080");
        assert_eq!(ServerForm::new(&personal).new_choice(&personal, &personal), None);
        // used for this run only: the preferences can keep it, with its key, or leave it
        assert_eq!(ServerForm::new(&personal).new_choice(&personal, &ServerChoice::Production), Some(personal.clone()));
        // another map for it: the key stays
        let other_map = ServerForm { tiles: TILES.into(), ..ServerForm::new(&personal) }.new_choice(&personal, &personal).unwrap();
        assert_eq!((other_map.server().unwrap().key(), other_map.to_setting().contains(TILES)), (Some("secret"), true));
        let back = ServerForm { kind: 0, ..ServerForm::new(&personal) };
        assert_eq!(back.new_choice(&personal, &ServerChoice::Production), Some(ServerChoice::Production));
    }

    #[test]
    fn layers_only_take_data_of_their_server() {
        let mark = |address: &str, world: Option<&str>| ServerMark { address: address.into(), world: world.map(str::to_string) };
        let (production, test_server) = (ServerChoice::openstreetmap().mark(), Server::dev("x").mark());
        let marks = [mark("http://a", None), mark("http://b", None), mark("http://a", Some("1")), mark("http://b", Some("1")), mark("http://a", Some("2"))];
        let (osm_org, test_server) = (Origin::Server(&production), Origin::Server(&test_server));
        let [landleft, other, world, moved_world, other_world] = marks.each_ref().map(Origin::Server);
        for (mine, theirs, allowed) in [
            (Origin::New, landleft, true),
            (landleft, landleft, true),
            (landleft, other, false),
            (osm_org, landleft, false),
            // files that do not say, as those of JOSM
            (Origin::Unknown, osm_org, true),
            (Origin::Unknown, test_server, true),
            (Origin::Unknown, world, false),
            (osm_org, test_server, false),
            // the world counts, not where it is served
            (world, moved_world, true),
            (world, other_world, false),
            (world, landleft, false),
            (Origin::Unknown, landleft, false),
            (Origin::Unknown, Origin::Unknown, true),
            (Origin::New, Origin::New, true),
        ] {
            assert_eq!((may_mix(mine, theirs), may_mix(theirs, mine)), (allowed, allowed), "{mine:?} {theirs:?}");
        }
        // an unmarked file that took openstreetmap.org's data is not "unknown" any more
        assert_eq!(mark_once_mixed(Origin::Unknown, osm_org), Some(production.clone()));
        assert_eq!(mark_once_mixed(world, moved_world), None);
        assert_eq!(origin_name(Origin::Server(&mark("http://a", Some("0123456789abcdef")))), "http://a (world 01234567)");
    }
}
