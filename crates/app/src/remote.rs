//! JOSM remote control on http://127.0.0.1:8111, so the "Edit → Remote control" button of openstreetmap.org and
//! tools such as HOT's Tasking Manager can open their work in rosm. Commands: `/version`; `/load_and_zoom` and
//! `/zoom` (left, right, top, bottom in degrees, `select=way123,node4`, `new_layer=true`); `/load_object`
//! (`objects=w123,n4`); `/imagery` (`id` of the editor-layer-index, or a TMS or WMS `url`, last, as in JOSM; `title`,
//! `max_zoom`); `/import` (`url` of an .osm file; `layer_name`; `upload_policy=never` or `layer_locked=true`: only
//! shown); `/landleft_connect` (`address` of a landleft server, http or https, and the `name` of its world): asks the
//! user whether rosm should work on it. Any of them may carry `changeset_comment`, `changeset_hashtags`, `changeset_source` for the next upload.
//! Off unless enabled in the preferences; listens on the loopback interface only.

use crate::app::App;
use i18n::tr;
use osm::Kind;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver, Sender};

pub const PORT: u16 = 8111;

#[derive(Debug, PartialEq)]
pub enum Command {
    /// `load_and_zoom` (`download`) or `zoom`. `bbox_wgs84`: [west, south, east, north] in degrees.
    Area { bbox_wgs84: [f64; 4], download: bool, new_layer: bool, select: Vec<(Kind, i64)> },
    LoadObjects { objects: Vec<(Kind, i64)>, new_layer: bool },
    /// A TMS source (`{z}`, `{x}`, `{y}`…) or a WMS one (`{bbox}`).
    Imagery { title: String, url: String, max_zoom: u8 },
    /// A source named by its editor-layer-index id ("EsriWorldImagery").
    NamedImagery { id: String },
    /// `overlay_name`: data to look at only (a Tasking Manager task's boundary), shown under that name.
    Import { url: String, overlay_name: Option<String> },
    /// Work on a private server, if the user accepts.
    Connect { address: String, name: String },
}

/// Changeset tags to offer in the next upload form.
#[derive(Debug, PartialEq, Default)]
pub struct ChangesetTags {
    pub comment: Option<String>,
    pub hashtags: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub command: Command,
    pub changeset: ChangesetTags,
}

/// `%2C` → `,`, `+` → space.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex_byte = || bytes.get(i + 1..i + 3).and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        match (bytes[i], hex_byte()) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                i += 2;
            }
            (b'+', _) => decoded.push(b' '),
            (byte, _) => decoded.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// "way123", "w123", "node4", "n4", "relation5", "r5", "way/123", "https://www.openstreetmap.org/way/123".
pub fn parse_object(text: &str) -> Option<(Kind, i64)> {
    let lowercase = text.to_lowercase();
    let mut segments = lowercase.trim_end_matches('/').rsplit('/');
    let text = &match (segments.next(), segments.next()) {
        (Some(id), Some(kind)) => format!("{kind}{id}"),
        _ => lowercase.clone(),
    };
    let digits_at = text.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let kind = match &text[..digits_at] {
        "n" | "node" => Kind::Node,
        "w" | "way" => Kind::Way,
        "r" | "relation" => Kind::Relation,
        _ => return None,
    };
    Some((kind, text[digits_at..].parse().ok()?))
}

/// The Tasking Manager gives the whole address as the title ("tms[22]:https://…"): the server's name reads better.
/// The number keeps two addresses of one server apart, as tiles are cached by source name.
fn imagery_name(title: Option<String>, url: &str) -> String {
    let title = title.unwrap_or_else(|| "Remote imagery".to_string());
    if !title.contains("://") {
        return title;
    }
    let host = url.split('/').nth(2).unwrap_or(url);
    let checksum = url.bytes().fold(0u32, |sum, byte| sum.wrapping_mul(31).wrapping_add(byte as u32));
    format!("{host} {:04x}", checksum & 0xffff)
}

fn parse_objects(list: &str) -> Vec<(Kind, i64)> {
    list.split(',').filter_map(|object| parse_object(object.trim())).collect()
}

/// The request target ("/load_and_zoom?left=…") as a command; Err: the reply's error text.
pub fn parse(target: &str) -> Result<Request, String> {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    // JOSM takes everything after "url=" as the address: the Tasking Manager does not encode the TMS template
    let (query, raw_url) = match query.find("url=").filter(|&at| at == 0 || query.as_bytes()[at - 1] == b'&') {
        Some(at) => (&query[..at], Some(percent_decode(&query[at + 4..]))),
        None => (query, None),
    };
    let parameters: Vec<(String, String)> = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (percent_decode(key), percent_decode(value)))
        .collect();
    let parameter = |name: &str| parameters.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());
    let text = |name: &str| parameter(name).map(str::trim).filter(|value| !value.is_empty()).map(str::to_string);
    let new_layer = parameter("new_layer") == Some("true");
    let url = || raw_url.clone().filter(|url| !url.is_empty()).ok_or_else(|| "missing parameter url".to_string());
    let command = match path {
        "/load_and_zoom" | "/zoom" => {
            let degrees = |name: &str| parameter(name).and_then(|value| value.parse::<f64>().ok()).ok_or_else(|| format!("missing or bad parameter {name}"));
            let bbox_wgs84 = [degrees("left")?, degrees("bottom")?, degrees("right")?, degrees("top")?];
            if !(bbox_wgs84[0] < bbox_wgs84[2] && bbox_wgs84[1] < bbox_wgs84[3]) || bbox_wgs84.iter().any(|value| value.abs() > 180.0) {
                return Err("bad bounding box".into());
            }
            Command::Area { bbox_wgs84, download: path == "/load_and_zoom", new_layer, select: parse_objects(parameter("select").unwrap_or("")) }
        }
        "/load_object" => {
            let objects = parse_objects(parameter("objects").unwrap_or(""));
            if objects.is_empty() {
                return Err("missing parameter objects".into());
            }
            Command::LoadObjects { objects, new_layer }
        }
        "/imagery" => {
            if let (None, Some(id)) = (&raw_url, text("id")) {
                Command::NamedImagery { id }
            } else {
                // JOSM's {zoom} is our {z}
                let url = url()?.replace("{zoom}", "{z}");
                if !["{z}", "{u}", "{bbox}"].iter().any(|placeholder| url.contains(placeholder)) {
                    return Err(tr!("this imagery is not made of tiles, rosm cannot show it: {url}", url = url));
                }
                let max_zoom = parameter("max_zoom").and_then(|zoom| zoom.parse().ok()).unwrap_or(19);
                Command::Imagery { title: imagery_name(text("title"), &url), url, max_zoom }
            }
        }
        "/import" => {
            let only_shown = parameter("upload_policy") == Some("never") || parameter("layer_locked") == Some("true");
            Command::Import { url: url()?, overlay_name: only_shown.then(|| text("layer_name").unwrap_or_else(|| "Remote data".to_string())) }
        }
        "/landleft_connect" => {
            let (address, name) = (text("address").ok_or("missing parameter address")?, text("name").unwrap_or_default());
            api::Server::private(&address, "", &name).map_err(|e| format!("address: {e}"))?;
            Command::Connect { address, name }
        }
        _ => return Err(format!("unknown command {path}")),
    };
    let changeset = ChangesetTags { comment: text("changeset_comment"), hashtags: text("changeset_hashtags"), source: text("changeset_source") };
    Ok(Request { command, changeset })
}

fn reply(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    // browsers call from openstreetmap.org pages: the reply must be readable from any origin, as in JOSM
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn serve(mut stream: TcpStream, sender: &Sender<Result<Request, String>>, ctx: &egui::Context) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let mut request_line = String::new();
    if BufReader::new(&stream).read_line(&mut request_line).is_err() {
        return;
    }
    let mut words = request_line.split_whitespace();
    let (Some("GET"), Some(target)) = (words.next(), words.next()) else {
        return reply(&mut stream, "405 Method Not Allowed", "text/plain", "GET only\r\n");
    };
    if target.split('?').next() == Some("/version") {
        let version = format!(r#"{{"protocolversion": {{"major": 1, "minor": 13}}, "application": "rosm {}"}}"#, crate::VERSION);
        return reply(&mut stream, "200 OK", "application/json", &version);
    }
    match parse(target) {
        Ok(request) => {
            let _ = sender.send(Ok(request));
            ctx.request_repaint();
            reply(&mut stream, "200 OK", "text/plain", "OK\r\n");
        }
        Err(error) => {
            reply(&mut stream, "400 Bad Request", "text/plain", &format!("{error}\r\n"));
            // web pages do not show the refusal: without the imagery, the user must know why
            if target.starts_with("/imagery") {
                let _ = sender.send(Err(error));
                ctx.request_repaint();
            }
        }
    }
}

pub struct Remote {
    receiver: Option<Receiver<Result<Request, String>>>,
    /// Objects to select once the download that asked for them is in.
    pub(crate) pending_select: Vec<(Kind, i64)>,
    /// Then zoom to them (`load_object`).
    pub(crate) zoom_to_selection: bool,
    /// Index id of the imagery to show once the imagery list is loaded.
    pending_imagery: Option<String>,
    /// Why the imagery asked for is not shown, said again after the download that follows (its message replaces this one).
    pub(crate) imagery_refusal: Option<String>,
}

impl Remote {
    pub fn new() -> Remote {
        Remote { receiver: None, pending_select: Vec::new(), zoom_to_selection: false, pending_imagery: None, imagery_refusal: None }
    }

    /// Starts listening. Err: the port is taken (JOSM running?).
    pub fn start(&mut self, ctx: &egui::Context) -> std::io::Result<()> {
        if self.receiver.is_some() {
            return Ok(());
        }
        let listener = TcpListener::bind(("127.0.0.1", PORT))?;
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        // shortcut: the listener lives until the app exits; disabling it only drops the requests
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve(stream, &sender, &ctx);
            }
        });
        self.receiver = Some(receiver);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.receiver = None;
    }
}

impl App {
    /// Starts or stops the remote control as the preference says.
    pub fn set_remote_control(&mut self, ctx: &egui::Context, enabled: bool) {
        self.remote_control_enabled = enabled;
        if !enabled {
            return self.remote.stop();
        }
        if let Err(e) = self.remote.start(ctx) {
            self.error(tr!("Remote control: port {port} unavailable ({error})", port = PORT, error = e.to_string()));
        }
    }

    fn refuse_imagery(&mut self, reason: String) {
        self.error(reason.clone());
        self.remote.imagery_refusal = Some(reason);
    }

    /// Acts on remote control requests, and selects what they asked for once it is downloaded.
    pub fn remote_receive(&mut self, ctx: &egui::Context) {
        let requests: Vec<Result<Request, String>> = self.remote.receiver.as_ref().map(|receiver| receiver.try_iter().collect()).unwrap_or_default();
        for request in requests {
            let request = match request {
                Ok(request) => request,
                Err(error) => {
                    self.refuse_imagery(tr!("Remote control: {error}", error = error));
                    continue;
                }
            };
            let changeset = request.changeset;
            if let Some(comment) = changeset.comment {
                self.net.last_comment = comment;
            }
            if changeset.hashtags.is_some() || changeset.source.is_some() {
                self.net.suggested_hashtags = changeset.hashtags.unwrap_or_default();
                self.net.suggested_source = changeset.source.unwrap_or_default();
            }
            match request.command {
                Command::Area { bbox_wgs84, download, new_layer, select } => {
                    let [west, south, east, north] = bbox_wgs84;
                    let (min, max) = (osm::latlon_to_mercator(south, west), osm::latlon_to_mercator(north, east));
                    self.view.fit([min[0], min[1], max[0], max[1]]);
                    if download {
                        self.download_area(ctx, bbox_wgs84, new_layer || self.active.is_none());
                    }
                    self.remote.pending_select = select;
                    self.remote.zoom_to_selection = false;
                }
                Command::LoadObjects { objects, new_layer } => {
                    self.load_objects(ctx, objects.clone(), new_layer || self.active.is_none(), false);
                    self.remote.pending_select = objects;
                    self.remote.zoom_to_selection = true;
                }
                Command::Imagery { title, url, max_zoom } => {
                    let source_index = self.imagery.add_custom(&title, &url, max_zoom);
                    self.imagery.active = Some(source_index);
                    self.imagery.visible = true;
                    self.info(tr!("Imagery: {name}", name = title));
                }
                Command::NamedImagery { id } => {
                    let builtin_id = match id.as_str() {
                        "Bing" => "bing",
                        "EsriWorldImagery" => "esri",
                        "EsriWorldImageryClarity" => "esri.clarity",
                        _ => "",
                    };
                    match self.imagery.sources.iter().position(|source| source.id == builtin_id) {
                        Some(source_index) => {
                            self.imagery.active = Some(source_index);
                            self.imagery.visible = true;
                            self.info(tr!("Imagery: {name}", name = self.imagery.sources[source_index].name));
                        }
                        None => self.remote.pending_imagery = Some(id),
                    }
                }
                Command::Import { url, overlay_name: Some(name) } => self.import_overlay(ctx, url, name),
                Command::Import { url, overlay_name: None } => self.import_url(ctx, url),
                Command::Connect { address, name } => self.ask_to_connect(address, name),
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if let Some(id) = self.remote.pending_imagery.take() {
            match self.find_index_entry(ctx, &id) {
                None => self.remote.pending_imagery = Some(id),
                Some(Ok(entry)) => {
                    self.show_index_entry(&entry);
                    self.info(tr!("Imagery: {name}", name = entry.name));
                }
                Some(Err(error)) => self.refuse_imagery(error),
            }
        }
        if !self.remote.pending_select.is_empty() && self.net.busy.is_none() {
            let wanted = std::mem::take(&mut self.remote.pending_select);
            if let Some(layer) = self.layer_mut() {
                layer.selection = wanted.iter().filter_map(|&(kind, id)| layer.dataset.by_id(kind, id)).filter(|&prim| layer.dataset.is_live(prim)).collect();
            }
            if std::mem::take(&mut self.remote.zoom_to_selection) {
                self.zoom_selection();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_objects_and_urls() {
        assert_eq!(parse_object("https://www.openstreetmap.org/way/123"), Some((Kind::Way, 123)));
        assert_eq!(parse_object("relation/5/"), Some((Kind::Relation, 5)));
        assert_eq!(parse_object("N4"), Some((Kind::Node, 4)));
        assert_eq!(parse_object("4"), None);
    }

    #[test]
    fn parses_josm_commands() {
        let request = parse("/load_and_zoom?left=3.87&right=3.88&top=43.61&bottom=43.60&select=way123%2Cn4,relation5&new_layer=true&changeset_comment=Buildings%20%23hotosm-project-1").unwrap();
        assert_eq!(
            request.command,
            Command::Area { bbox_wgs84: [3.87, 43.60, 3.88, 43.61], download: true, new_layer: true, select: vec![(Kind::Way, 123), (Kind::Node, 4), (Kind::Relation, 5)] }
        );
        assert_eq!(request.changeset.comment.as_deref(), Some("Buildings #hotosm-project-1"));
        assert!(matches!(parse("/zoom?left=3.87&right=3.88&top=43.61&bottom=43.60").unwrap().command, Command::Area { download: false, .. }));
        assert_eq!(parse("/load_object?objects=w12,n3").unwrap().command, Command::LoadObjects { objects: vec![(Kind::Way, 12), (Kind::Node, 3)], new_layer: false });
        // as the Tasking Manager sends it: the template unencoded, after the other parameters
        assert_eq!(
            parse("/imagery?title=Maxar&type=tms&url=https://tiles.example/{zoom}/{x}/{y}.png?key=a&b=c").unwrap().command,
            Command::Imagery { title: "Maxar".into(), url: "https://tiles.example/{z}/{x}/{y}.png?key=a&b=c".into(), max_zoom: 19 }
        );
        // no tile placeholder: a plain file (GeoTIFF)
        assert!(parse("/imagery?type=tms&url=https%3A%2F%2Fx%2Fimage.tif").is_err());
        assert_eq!(parse("/import?url=https%3A%2F%2Fexample.org%2Ftask.osm").unwrap().command, Command::Import { url: "https://example.org/task.osm".into(), overlay_name: None });
        assert!(parse("/zoom?left=3.88&right=3.87&top=43.61&bottom=43.60").is_err());
        assert!(parse("/export?url=x").is_err());
    }

    #[test]
    fn parses_what_the_tasking_manager_sends() {
        assert_eq!(parse("/imagery?id=EsriWorldImagery").unwrap().command, Command::NamedImagery { id: "EsriWorldImagery".into() });
        // title and address encoded, the title being the whole address
        let imagery = |ids: &str| {
            let address = format!("https%3A%2F%2Fapi.example%2F%7Bz%7D%2F%7Bx%7D%2F%7By%7D%3Fids%3D{ids}%26nodata%3D0");
            parse(&format!("/imagery?title=tms%5B22%5D%3A{address}&type=tms&max_zoom=22&url={address}")).unwrap().command
        };
        let Command::Imagery { title, url, max_zoom } = imagery("A%2CB") else { panic!("not imagery") };
        assert_eq!((url.as_str(), max_zoom), ("https://api.example/{z}/{x}/{y}?ids=A,B&nodata=0", 22));
        assert!(title.starts_with("api.example "));
        // another project on the same server is another source: its tiles are cached apart
        assert!(!matches!(imagery("C"), Command::Imagery { title: other_title, .. } if other_title == title));
        assert!(matches!(parse("/imagery?type=wms&title=W&url=https://w?SRS={proj}&BBOX={bbox}").unwrap().command, Command::Imagery { .. }));
        assert_eq!(
            parse("/import?new_layer=true&layer_name=Boundary%20for%20task%3A%201&layer_locked=true&download_policy=never&upload_policy=never&url=https%3A%2F%2Ft%2Fxml%2F%3Ftasks%3D1").unwrap().command,
            Command::Import { url: "https://t/xml/?tasks=1".into(), overlay_name: Some("Boundary for task: 1".into()) }
        );
    }

    #[test]
    fn connection_requests() {
        assert_eq!(
            parse("/landleft_connect?address=http%3A%2F%2F127.0.0.1%3A8080&name=Languedoc%20%26%20co").unwrap().command,
            Command::Connect { address: "http://127.0.0.1:8080".into(), name: "Languedoc & co".into() }
        );
        assert!(matches!(parse("/landleft_connect?address=https://maps.example.org/k/abc/api").unwrap().command, Command::Connect { name, .. } if name.is_empty()));
        for refused in ["", "?name=x", "?address=", "?address=127.0.0.1:8080", "?address=file:///c:/x", "?address=javascript:alert(1)", "?address=http://openstreetmap.org%40evil.example", "?address=http://a%0Ab"] {
            assert!(parse(&format!("/landleft_connect{refused}")).is_err(), "{refused}");
        }
    }

    #[test]
    fn no_other_command_changes_the_server() {
        use crate::app::test_app::{Settings, TestApp};
        let mut rosm = TestApp::start(&Settings::default());
        let (sender, receiver) = channel();
        rosm.app.remote.receiver = Some(receiver);
        // no download: it would go to openstreetmap.org
        for target in ["/zoom?left=1&right=2&top=2&bottom=1&address=http://127.0.0.1:1&server=http://127.0.0.1:1", "/imagery?id=Bing&address=http://127.0.0.1:1", "/import?layer_locked=true&url=http://127.0.0.1:1/town.osm"] {
            sender.send(parse(target)).unwrap();
            rosm.frame(Vec::new());
            assert!(rosm.app.connection_request.is_none() && rosm.app.net.server.name == "openstreetmap.org", "{target}");
        }
        // this one asks, and the next ones do not change the question
        for name in ["first", "second"] {
            sender.send(parse(&format!("/landleft_connect?address=http://127.0.0.1:1&name={name}"))).unwrap();
        }
        let screen = rosm.screen();
        assert!(screen.contains("first (127.0.0.1:1) asks rosm to work on it.") && !screen.contains("second"), "{screen}");
        assert_eq!(rosm.app.net.server.name, "openstreetmap.org");
    }

    #[test]
    fn answers_over_http() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let (sender, receiver) = channel();
        let server = std::thread::spawn(move || {
            let ctx = egui::Context::default();
            for stream in listener.incoming().take(2).flatten() {
                serve(stream, &sender, &ctx);
            }
        });
        let get = |target: &str| {
            let mut stream = TcpStream::connect(address).unwrap();
            write!(stream, "GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
            let mut answer = String::new();
            std::io::Read::read_to_string(&mut stream, &mut answer).unwrap();
            answer
        };
        assert!(get("/version").contains("protocolversion"));
        let answer = get("/zoom?left=3.87&right=3.88&top=43.61&bottom=43.60&select=n4");
        assert!(answer.starts_with("HTTP/1.1 200") && answer.contains("Access-Control-Allow-Origin: *"));
        assert!(matches!(receiver.recv().unwrap().unwrap().command, Command::Area { download: false, .. }));
        server.join().unwrap();
    }
}
