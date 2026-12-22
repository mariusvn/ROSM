//! Which OSM server rosm works with: the choice kept in the settings, the check of a private server before it is
//! used, the change of server without a restart, and the question asked when landleft (or any web page) wants rosm to
//! connect to it.
//!
//! What keeps data and servers together: each data set knows the server its objects come from (`osm::DataSet::server`,
//! saved in .osm files and autosaves). `may_mix` decides what may join a layer, `api::Prepared` refuses to upload
//! anywhere else, and changing server starts a new `Net`: answers still on their way from the old one are lost.

use crate::app::App;
use crate::dialog::{self, ButtonKind, DialogHeader};
use crate::icons::icon;
use crate::net::Net;
use api::{Capabilities, Server};
use i18n::tr;
use osm::Origin;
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
    Private { address: String, client_id: String, name: String },
}

impl ServerChoice {
    /// "", "dev:<client id>" or "private:<address><Tab><client id><Tab><name>". The key of a personal address is a
    /// secret: the settings only say that there is one ("private-key:…"), and `saved_key` finds it in the keychain.
    pub fn from_setting(setting: &str, saved_key: impl FnOnce(&Server) -> Option<String>) -> ServerChoice {
        if let Some(client_id) = setting.strip_prefix("dev:") {
            return ServerChoice::Test { client_id: client_id.to_string() };
        }
        let Some((kind, rest)) = setting.split_once(':').filter(|(kind, _)| matches!(*kind, "private" | "private-key")) else { return ServerChoice::Production };
        let mut fields = rest.split('\t').map(str::to_string);
        let mut field = || fields.next().unwrap_or_default();
        let (mut address, client_id, name) = (field(), field(), field());
        if kind == "private-key" {
            if let Some(key) = Server::private(&address, "", "").ok().and_then(|server| saved_key(&server)) {
                address = format!("{address}/k/{key}");
            }
        }
        ServerChoice::Private { address, client_id, name }
    }

    pub fn to_setting(&self) -> String {
        match self {
            ServerChoice::Production => String::new(),
            ServerChoice::Test { client_id } => format!("dev:{client_id}"),
            ServerChoice::Private { client_id, name, .. } => {
                let kind = if self.server().is_ok_and(|server| server.key().is_some()) { "private-key" } else { "private" };
                let plain = |text: &str| text.replace(char::is_control, " ");
                format!("{kind}:{}\t{}\t{}", self.shown_address(), plain(client_id), plain(name))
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
            ServerChoice::Private { address, client_id, name } => Server::private(address, client_id, name),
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

/// Whether objects of these two origins may be in one layer. A file that does not say where it comes from may only
/// meet openstreetmap.org's data, as nearly all such files do; its upload asks about it anyway.
pub fn may_mix(mine: Origin, theirs: Origin) -> bool {
    match (mine, theirs) {
        (Origin::New, _) | (_, Origin::New) | (Origin::Unknown, Origin::Unknown) => true,
        (Origin::Server(mine), Origin::Server(theirs)) => mine == theirs,
        (Origin::Unknown, Origin::Server(server)) | (Origin::Server(server), Origin::Unknown) => server == ServerChoice::openstreetmap().identity(),
    }
}

pub fn origin_name(origin: Origin) -> String {
    match origin {
        Origin::Server(server) => server.to_string(),
        _ => tr!("an unknown server").to_string(),
    }
}

/// How far the change to another server is.
#[derive(Default)]
enum Step {
    #[default]
    Asked,
    Checking(Receiver<Result<Capabilities, String>>),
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
    step: Step,
}

/// `dialog::error_line` on as many lines as it takes: the system's own messages are long.
fn error_text(ui: &mut egui::Ui, error: &str) {
    ui.add(egui::Label::new(egui::RichText::new(error).color(dialog::ICON_RED)).wrap());
}

impl ServerForm {
    pub fn new(current: &ServerChoice) -> ServerForm {
        let mut form = ServerForm { kind: 0, test_client_id: String::new(), address: current.shown_address(), client_id: String::new(), step: Step::Asked };
        match current {
            ServerChoice::Production => {}
            ServerChoice::Test { client_id } => (form.kind, form.test_client_id) = (1, client_id.clone()),
            ServerChoice::Private { client_id, .. } => (form.kind, form.client_id) = (2, client_id.clone()),
        }
        form
    }

    /// What is chosen, None when it is what rosm uses already.
    fn new_choice(&self, current: &ServerChoice) -> Option<ServerChoice> {
        let trimmed = |text: &str| text.trim().to_string();
        let choice = match self.kind {
            0 => ServerChoice::Production,
            1 => ServerChoice::Test { client_id: trimmed(&self.test_client_id) },
            _ => ServerChoice::Private { address: trimmed(&self.address), client_id: trimmed(&self.client_id), name: String::new() },
        };
        let is_current = match (&choice, current) {
            // shown without its key and its name
            (ServerChoice::Private { address, client_id, .. }, ServerChoice::Private { client_id: current_id, .. }) => *address == current.shown_address() && client_id == current_id,
            _ => choice == *current,
        };
        (!is_current).then_some(choice)
    }
}

impl App {
    /// `/landleft_connect` of the remote control: opens the question. Only one at a time, and it does not change under
    /// the user's pointer: the others are ignored.
    pub fn ask_to_connect(&mut self, address: String, name: String) {
        if self.connection_request.is_some() {
            return;
        }
        let choice = ServerChoice::Private { address, client_id: String::new(), name };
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

    /// Goes to the server of `choice`, after asking it what it is unless it is openstreetmap.org.
    fn start_connecting(&mut self, ctx: &egui::Context, choice: &ServerChoice) -> Step {
        let server = match choice.server() {
            Ok(server) => server,
            Err(e) => return Step::Failed(format!("{e:#}")),
        };
        if server.is_openstreetmap() {
            return self.use_server(ctx, choice.clone(), server, String::new());
        }
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(api::capabilities(&server).map_err(|e| format!("{e:#}")));
            ctx.request_repaint();
        });
        Step::Checking(receiver)
    }

    /// Reads the answer of the server being checked, and goes to it if it is one.
    fn follow_connecting(&mut self, ctx: &egui::Context, choice: Option<&ServerChoice>, step: Step) -> Step {
        let Step::Checking(receiver) = step else { return step };
        match (receiver.try_recv(), choice.map(ServerChoice::server)) {
            (Ok(Ok(capabilities)), Some(Ok(server))) => {
                self.use_server(ctx, choice.cloned().unwrap_or_default(), Server { limits: capabilities.limits, ..server }, capabilities.generator)
            }
            (Ok(Err(error)), _) => Step::Failed(error),
            (Err(std::sync::mpsc::TryRecvError::Empty), _) => Step::Checking(receiver),
            _ => Step::Asked,
        }
    }

    /// Works with `server` from now on. Layers stay open and stay tied to their own server.
    fn use_server(&mut self, ctx: &egui::Context, choice: ServerChoice, server: Server, generator: String) -> Step {
        if self.net.server_is_fixed || self.net.modal_open() {
            return Step::Asked;
        }
        if let Some(key) = server.key().filter(|_| !self.net.automated) {
            // the settings do not hold it
            if let Err(e) = api::token::save(&server, key) {
                return Step::Failed(format!("{e:#}"));
            }
        }
        let net = Net::with_server(ctx, server, self.net.automated);
        self.net.cancel_login();
        let auto_source = self.net.auto_source;
        self.net = net;
        self.net.auto_source = auto_source;
        self.server_choice = choice;
        self.server_form = None;
        // these belong to the server just left
        self.notes.clear();
        self.history = None;
        self.remote.pending_select.clear();
        self.info(tr!("rosm works on {server}", server = self.net.server.name));
        Step::Connected(generator)
    }

    /// Whether the active layer can be updated from the server in use; says why not.
    pub(crate) fn layer_is_of_this_server(&mut self) -> bool {
        let Some(layer) = self.layer() else { return false };
        let origin = layer.dataset.origin();
        if may_mix(origin, Origin::Server(&self.net.server.identity())) {
            return true;
        }
        self.error(tr!("This layer comes from {origin}, not from {server}: change server in the preferences", origin = origin_name(origin), server = self.net.server.name));
        false
    }

    /// The layer that takes what is downloaded now: the active one, None for a new one, also when the active layer
    /// comes from another server.
    pub(crate) fn download_target(&self, new_layer: bool) -> Option<&crate::app::Layer> {
        self.layer().filter(|layer| !new_layer && may_mix(layer.dataset.origin(), Origin::Server(&self.net.server.identity())))
    }

    /// The question of a `ConnectionRequest`, then how it went and the login.
    pub fn connection_dialog(&mut self, ctx: &egui::Context) {
        // an upload, its form or a conflict come first: they are about the server in use
        if self.net.modal_open() {
            return;
        }
        let Some(mut request) = self.connection_request.take() else { return };
        request.step = self.follow_connecting(ctx, Some(&request.choice), request.step);
        let (mut connect, mut log_in, mut close) = (false, false, false);
        let current = self.net.server.name.clone();
        let has_other_layers = self.layers.iter().any(|layer| !may_mix(layer.dataset.origin(), Origin::Server(&request.server.identity())));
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
                if has_other_layers {
                    dialog::hint(ui, tr!("The layers already open stay tied to their own server: they cannot be uploaded to this one."));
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
            request.step = self.start_connecting(ctx, &request.choice);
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
        let mut form = self.server_form.take().unwrap_or_else(|| ServerForm::new(&self.server_choice));
        let was_connected = matches!(form.step, Step::Connected(_));
        form.step = self.follow_connecting(ui.ctx(), form.new_choice(&self.server_choice).as_ref(), form.step);
        if !was_connected && matches!(form.step, Step::Connected(_)) {
            form.address = self.server_choice.shown_address();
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
            }
        });
        let choice = form.new_choice(&self.server_choice);
        let can_apply = choice.is_some() && !matches!(form.step, Step::Checking(_)) && !self.net.modal_open();
        ui.horizontal(|ui| {
            if dialog::button(ui, tr!("Use this server"), ButtonKind::Primary, can_apply).clicked() {
                form.step = self.start_connecting(ui.ctx(), &choice.unwrap_or_default());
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

    fn private(address: &str, name: &str) -> ServerChoice {
        ServerChoice::Private { address: address.into(), client_id: String::new(), name: name.into() }
    }

    #[test]
    fn choices_survive_a_restart() {
        let no_key = |_: &Server| panic!("no key to look for");
        for choice in [ServerChoice::Production, ServerChoice::Test { client_id: "id".into() }, private("http://127.0.0.1:8080", "Languedoc"), private("http://127.0.0.1:8080", "")] {
            assert_eq!(ServerChoice::from_setting(&choice.to_setting(), no_key), choice);
        }
        // as earlier versions wrote them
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
        assert_eq!(ServerForm::new(&personal).new_choice(&personal), None);
    }

    #[test]
    fn layers_only_take_data_of_their_server() {
        let production = ServerChoice::openstreetmap().identity();
        let (osm_org, landleft, other) = (Origin::Server(&production), Origin::Server("http://127.0.0.1:8080"), Origin::Server("http://127.0.0.1:8081"));
        for (mine, theirs, allowed) in [
            (Origin::New, landleft, true),
            (landleft, landleft, true),
            (landleft, other, false),
            (osm_org, landleft, false),
            // files that do not say, as those of JOSM
            (Origin::Unknown, osm_org, true),
            (Origin::Unknown, landleft, false),
            (Origin::Unknown, Origin::Unknown, true),
            (Origin::New, Origin::New, true),
        ] {
            assert_eq!((may_mix(mine, theirs), may_mix(theirs, mine)), (allowed, allowed), "{mine:?} {theirs:?}");
        }
    }
}
