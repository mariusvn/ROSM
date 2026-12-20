//! OpenStreetMap API 0.6: OAuth 2.0 login (PKCE, public client), download, upload, conflicts.
//! Everything here blocks: the app calls it from worker threads.

use anyhow::{anyhow, bail, Context, Result};
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine;
use osm::{DataSet, DiffEntry, Kind};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Registered as the redirect URI of the rosm application on openstreetmap.org.
pub const REDIRECT_PORT: u16 = 8113;
pub const REDIRECT: &str = "http://127.0.0.1:8113/oauth/callback";
pub const SCOPES: &str = "read_prefs write_api";
/// Public client of openstreetmap.org (not a secret: PKCE protects the login).
pub const OSM_CLIENT_ID: &str = "1TqEz4qXtk4mhrNCQrokfxIc6IGNgzjIFsMjUYSMyhg";

#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    pub name: String,
    /// Website (OAuth endpoints).
    pub web: String,
    /// API root (…/api/0.6 is appended).
    pub api: String,
    pub client_id: String,
}

impl Server {
    pub fn production() -> Server {
        Server { name: "openstreetmap.org".into(), web: "https://www.openstreetmap.org".into(), api: "https://api.openstreetmap.org".into(), client_id: OSM_CLIENT_ID.into() }
    }

    /// The development server: same software, throwaway data.
    pub fn dev(client_id: &str) -> Server {
        let u = "https://master.apis.dev.openstreetmap.org".to_string();
        Server { name: "serveur de test OSM".into(), web: u.clone(), api: u, client_id: client_id.into() }
    }

    /// A server on this machine (tests), e.g. http://127.0.0.1:9077
    pub fn local(base: &str) -> Server {
        Server { name: format!("serveur local {base}"), web: base.into(), api: base.into(), client_id: "local".into() }
    }

    /// Only loopback hosts: automated runs may upload there and nowhere else.
    pub fn is_local(&self) -> bool {
        let host = |u: &str| u.split("://").nth(1).unwrap_or("").split(['/', ':']).next().unwrap_or("").to_string();
        [&self.web, &self.api].iter().all(|u| matches!(host(u).as_str(), "127.0.0.1" | "localhost" | "[::1]"))
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/0.6/{path}", self.api.trim_end_matches('/'))
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .user_agent(concat!("rosm/", env!("CARGO_PKG_VERSION")))
        .timeout_global(Some(Duration::from_secs(180)))
        .build()
        .into()
}

fn body(mut r: ureq::http::Response<ureq::Body>) -> Result<(u16, String)> {
    let status = r.status().as_u16();
    let text = r.body_mut().with_config().limit(2_000_000_000).read_to_string().context("lecture de la réponse")?;
    Ok((status, text))
}

fn check(what: &str, (status, text): (u16, String)) -> Result<String> {
    if (200..300).contains(&status) {
        Ok(text)
    } else {
        bail!("{what} : le serveur a répondu {status} — {}", text.trim())
    }
}

// ---------------- OAuth 2.0 ----------------

fn random_b64(bytes: usize) -> Result<String> {
    let mut b = vec![0u8; bytes];
    getrandom::fill(&mut b).map_err(|e| anyhow!("aléa indisponible : {e}"))?;
    Ok(B64.encode(b))
}

/// PKCE S256 challenge of a verifier (RFC 7636).
pub fn pkce_challenge(verifier: &str) -> String {
    B64.encode(Sha256::digest(verifier.as_bytes()))
}

fn query_param(q: &str, key: &str) -> Option<String> {
    form_urlencoded::parse(q.as_bytes()).find(|(k, _)| k == key).map(|(_, v)| v.into_owned())
}

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>rosm</title><body style='font:16px system-ui;padding:40px'>";

/// Browser login: opens the authorization page with `open`, waits for the redirect on 127.0.0.1:8113,
/// trades the code for a token. Gives up after 5 minutes or when `cancel` is set.
pub fn login(server: &Server, open: impl FnOnce(&str), cancel: &AtomicBool) -> Result<String> {
    let verifier = random_b64(48)?;
    let state = random_b64(16)?;
    let listener = TcpListener::bind(("127.0.0.1", REDIRECT_PORT))
        .with_context(|| format!("le port {REDIRECT_PORT} est déjà utilisé : fermez l'autre programme qui l'occupe puis réessayez"))?;
    listener.set_nonblocking(true)?;
    let auth = format!(
        "{}/oauth2/authorize?{}",
        server.web.trim_end_matches('/'),
        form_urlencoded::Serializer::new(String::new())
            .append_pair("response_type", "code")
            .append_pair("client_id", &server.client_id)
            .append_pair("redirect_uri", REDIRECT)
            .append_pair("scope", SCOPES)
            .append_pair("code_challenge", &pkce_challenge(&verifier))
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &state)
            .finish()
    );
    open(&auth);
    let deadline = Instant::now() + Duration::from_secs(300);
    let code = loop {
        if cancel.load(Ordering::Relaxed) {
            bail!("connexion annulée");
        }
        if Instant::now() > deadline {
            bail!("pas de réponse du navigateur après 5 minutes");
        }
        let mut stream = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line)?;
        let target = line.split_whitespace().nth(1).unwrap_or("");
        let Some(q) = target.strip_prefix("/oauth/callback?") else {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            continue;
        };
        let reply = |stream: &mut std::net::TcpStream, msg: &str| {
            let html = format!("{PAGE}{msg}");
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len());
        };
        if query_param(q, "state").as_deref() != Some(state.as_str()) {
            reply(&mut stream, "<p>Réponse inattendue (état invalide). Relancez la connexion depuis rosm.</p>");
            bail!("réponse d'autorisation invalide (state)");
        }
        if let Some(err) = query_param(q, "error") {
            reply(&mut stream, "<p>Connexion refusée. Vous pouvez fermer cet onglet.</p>");
            bail!("autorisation refusée : {err}");
        }
        match query_param(q, "code") {
            Some(c) => {
                reply(&mut stream, "<p><b>rosm est connecté.</b> Vous pouvez fermer cet onglet.</p>");
                break c;
            }
            None => bail!("réponse d'autorisation sans code"),
        }
    };
    let resp = agent()
        .post(format!("{}/oauth2/token", server.web.trim_end_matches('/')))
        .send_form([
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", REDIRECT),
            ("client_id", server.client_id.as_str()),
            ("code_verifier", verifier.as_str()),
        ])?;
    let json: serde_json::Value = serde_json::from_str(&check("obtention du jeton", body(resp)?)?)?;
    json["access_token"].as_str().map(str::to_string).ok_or_else(|| anyhow!("réponse sans access_token"))
}

/// Token kept in the system keychain (Credential Manager / Keychain), one per server.
pub mod token {
    use super::*;

    fn entry(server: &Server) -> Result<keyring::Entry> {
        Ok(keyring::Entry::new("rosm", &server.api)?)
    }

    pub fn load(server: &Server) -> Option<String> {
        entry(server).ok()?.get_password().ok()
    }

    pub fn save(server: &Server, token: &str) -> Result<()> {
        entry(server)?.set_password(token).context("enregistrement du jeton dans le trousseau")
    }

    pub fn forget(server: &Server) {
        if let Ok(e) = entry(server) {
            let _ = e.delete_credential();
        }
    }
}

pub fn user_name(server: &Server, token: &str) -> Result<String> {
    let r = agent().get(server.url("user/details.json")).header("Authorization", format!("Bearer {token}")).call()?;
    let json: serde_json::Value = serde_json::from_str(&check("profil utilisateur", body(r)?)?)?;
    json["user"]["display_name"].as_str().map(str::to_string).ok_or_else(|| anyhow!("profil sans nom"))
}

// ---------------- download ----------------

/// Largest area the API serves in one call (square degrees).
pub const MAX_AREA: f64 = 0.25;

/// Data of a box [min_lon, min_lat, max_lon, max_lat].
pub fn download(server: &Server, token: Option<&str>, b: [f64; 4]) -> Result<DataSet> {
    if (b[2] - b[0]) * (b[3] - b[1]) > MAX_AREA {
        bail!("zone trop grande pour l'API (max {MAX_AREA} degré²) : zoomez davantage");
    }
    let url = server.url(&format!("map?bbox={:.7},{:.7},{:.7},{:.7}", b[0], b[1], b[2], b[3]));
    let mut req = agent().get(url);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    let text = check("téléchargement", body(req.call()?)?)?;
    osm::read_osm(&text)
}

/// One object as the server has it now (with its nodes for a way), to resolve a conflict.
pub fn fetch(server: &Server, token: Option<&str>, kind: Kind, id: i64) -> Result<DataSet> {
    let path = match kind {
        Kind::Node => format!("node/{id}"),
        Kind::Way => format!("way/{id}/full"),
        Kind::Rel => format!("relation/{id}"),
    };
    let mut req = agent().get(server.url(&path));
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    osm::read_osm(&check("lecture de l'objet", body(req.call()?)?)?)
}

// ---------------- upload ----------------

/// The server refused the upload because an object changed there meanwhile (HTTP 409).
#[derive(Debug, Clone, PartialEq)]
pub struct Conflict {
    pub kind: Kind,
    pub id: i64,
    pub message: String,
}

impl std::fmt::Display for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "conflit sur {} {} : {}", self.kind.name(), self.id, self.message)
    }
}

impl std::error::Error for Conflict {}

/// The upload may or may not have been applied (connection lost, gateway timeout). Uploading the same
/// changes again could create everything twice: check the changeset on the website first.
#[derive(Debug, Clone, PartialEq)]
pub struct Unknown {
    pub changeset: u64,
    pub detail: String,
}

impl std::fmt::Display for Unknown {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "résultat inconnu pour le groupe de modifications {} ({})", self.changeset, self.detail)
    }
}

impl std::error::Error for Unknown {}

/// "Version mismatch: Provided 2, server had: 3 of Node 1234"
fn parse_conflict(text: &str) -> Option<Conflict> {
    let tail = text.rsplit(" of ").next()?;
    let mut w = tail.split_whitespace();
    let kind = match w.next()?.to_lowercase().as_str() {
        "node" => Kind::Node,
        "way" => Kind::Way,
        "relation" => Kind::Rel,
        _ => return None,
    };
    let id = w.next()?.trim_end_matches(['.', ',']).parse().ok()?;
    Some(Conflict { kind, id, message: text.trim().to_string() })
}

fn parse_diff(text: &str) -> Result<Vec<DiffEntry>> {
    let mut r = quick_xml::Reader::from_str(text);
    let mut out = Vec::new();
    loop {
        match r.read_event()? {
            quick_xml::events::Event::Empty(e) | quick_xml::events::Event::Start(e) => {
                let kind = match e.name().as_ref() {
                    "node" => Kind::Node,
                    "way" => Kind::Way,
                    "relation" => Kind::Rel,
                    _ => continue,
                };
                let (mut old, mut new, mut ver) = (None, None, None);
                for a in e.attributes() {
                    let a = a?;
                    let v = a.normalized_value(quick_xml::XmlVersion::Implicit1_0)?;
                    match a.key.as_ref() {
                        "old_id" => old = v.parse::<i64>().ok(),
                        "new_id" => new = v.parse::<i64>().ok(),
                        "new_version" => ver = v.parse::<u32>().ok(),
                        _ => {}
                    }
                }
                let old_id = old.ok_or_else(|| anyhow!("diffResult sans old_id"))?;
                out.push(DiffEntry { kind, old_id, new: new.zip(ver) });
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

#[derive(Debug)]
pub struct Uploaded {
    pub changeset: u64,
    pub diff: Vec<DiffEntry>,
}

/// What to upload, taken from the layer on the UI thread so the network thread needs no access to it.
pub struct Prepared {
    template: String,
    pub count: usize,
}

const CS_PLACEHOLDER: &str = " changeset='0'";

impl Prepared {
    pub fn new(ds: &DataSet) -> Result<Prepared> {
        if !ds.upload_allowed {
            bail!("ce calque est marqué « ne pas envoyer » (upload=never)");
        }
        let problems = ds.upload_problems();
        if !problems.is_empty() {
            let more = if problems.len() > 5 { format!(" (et {} autres)", problems.len() - 5) } else { String::new() };
            bail!("données invalides, rien n'est envoyé : {}{more}", problems[..problems.len().min(5)].join(" ; "));
        }
        let count = ds.changes().total();
        if count == 0 {
            bail!("rien à envoyer");
        }
        if count > 10_000 {
            bail!("{count} modifications : l'API en accepte 10 000 par groupe de modifications");
        }
        Ok(Prepared { template: ds.write_osc(0), count })
    }

    fn osc(&self, changeset: u64) -> String {
        self.template.replace(CS_PLACEHOLDER, &format!(" changeset='{changeset}'"))
    }
}

/// Opens a changeset with `tags`, uploads the prepared osmChange, closes the changeset.
/// The upload is atomic on the server: on error nothing was applied. A version conflict comes back as
/// a [`Conflict`] inside the error (`err.downcast_ref::<Conflict>()`).
pub fn upload(server: &Server, token: &str, prepared: &Prepared, tags: &[(String, String)]) -> Result<Uploaded> {
    let a = agent();
    let auth = format!("Bearer {token}");
    let mut cs = String::from("<osm><changeset>");
    for (k, v) in tags.iter().filter(|t| !t.1.trim().is_empty()) {
        cs.push_str(&format!("<tag k='{}' v='{}'/>", quick_xml::escape::escape(k.as_str()), quick_xml::escape::escape(v.trim())));
    }
    cs.push_str("</changeset></osm>");
    let r = a.put(server.url("changeset/create")).header("Authorization", &auth).content_type("text/xml; charset=utf-8").send(cs.as_bytes())?;
    let id: u64 = check("ouverture du groupe de modifications", body(r)?)?.trim().parse().context("numéro de groupe de modifications illisible")?;
    let osc = prepared.osc(id);
    let unknown = |detail: String| anyhow::Error::from(Unknown { changeset: id, detail });
    let r = a.post(server.url(&format!("changeset/{id}/upload"))).header("Authorization", &auth).content_type("text/xml; charset=utf-8").send(osc.as_bytes());
    let (status, text) = match r.map_err(anyhow::Error::from).and_then(body) {
        Ok(x) => x,
        // the request may have reached the server before the connection broke
        Err(e) => return Err(unknown(format!("{e:#}"))),
    };
    if matches!(status, 502..=504) {
        return Err(unknown(format!("le serveur a répondu {status}")));
    }
    // close in every case: an open empty changeset would linger for an hour
    let close = a.put(server.url(&format!("changeset/{id}/close"))).header("Authorization", &auth).send_empty().map_err(anyhow::Error::from).and_then(body);
    if status == 409 {
        if let Some(c) = parse_conflict(&text) {
            return Err(c.into());
        }
    }
    let text = check("envoi", (status, text))?;
    let diff = parse_diff(&text).map_err(|e| unknown(format!("réponse illisible : {e:#}")))?;
    if let Ok((s, t)) = close {
        if !(200..300).contains(&s) {
            // the data is uploaded; only the closing failed (the server closes it after an hour)
            eprintln!("fermeture du groupe {id} : {s} {t}");
        }
    }
    Ok(Uploaded { changeset: id, diff })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_rfc7636_vector() {
        assert_eq!(pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn conflict_and_diff_parsing() {
        let c = parse_conflict("Version mismatch: Provided 2, server had: 3 of Node 1234").unwrap();
        assert_eq!((c.kind, c.id), (Kind::Node, 1234));
        let d = parse_diff("<diffResult><node old_id='-1' new_id='55' new_version='1'/><way old_id='7' new_id='7' new_version='3'/><node old_id='9'/></diffResult>").unwrap();
        assert_eq!(d.len(), 3);
        assert_eq!(d[0].new, Some((55, 1)));
        assert_eq!(d[2].new, None);
    }

    #[test]
    fn prepared_sets_changeset() {
        let mut ds = osm::read_osm("<osm><node id='1' version='1' lat='1' lon='1'/></osm>").unwrap();
        let mut e = ds.edit();
        e.move_node(0, [10.0, 10.0]);
        e.commit("m");
        let p = Prepared::new(&ds).unwrap();
        assert_eq!(p.count, 1);
        let osc = p.osc(77);
        assert!(osc.contains("changeset='77'") && !osc.contains("changeset='0'"));
    }

    /// One-thread HTTP server: changeset create answers 42, close answers 200, upload answers `upload`
    /// (status line and body), or closes the connection unanswered when it is None.
    fn mock(upload: Option<(&'static str, &'static str)>) -> Server {
        use std::io::{BufRead, BufReader, Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                // read the whole request: headers, then Content-Length bytes of body
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut first, mut line, mut len) = (String::new(), String::new(), 0usize);
                r.read_line(&mut first).unwrap();
                while r.read_line(&mut line).unwrap() > 2 {
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap();
                    }
                    line.clear();
                }
                r.read_exact(&mut vec![0; len]).unwrap();
                let answer = if first.contains("/create") {
                    Some(("200 OK", "42"))
                } else if first.contains("/upload") {
                    upload
                } else {
                    Some(("200 OK", ""))
                };
                if let Some((status, body)) = answer {
                    write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                }
            }
        });
        Server::local(&format!("http://127.0.0.1:{port}"))
    }

    #[test]
    fn upload_errors_are_sorted() {
        let mut ds = osm::read_osm("<osm><node id='1' version='1' lat='1' lon='1'/></osm>").unwrap();
        let mut e = ds.edit();
        e.move_node(0, [10.0, 10.0]);
        e.commit("m");
        let p = Prepared::new(&ds).unwrap();
        let send = |answer| upload(&mock(answer), "t", &p, &[("comment".into(), "test".into())]).unwrap_err();
        // gateway timeout: the upload may have been applied, the changeset must be checked
        assert_eq!(send(Some(("504 Gateway Timeout", ""))).downcast_ref::<Unknown>().map(|u| u.changeset), Some(42));
        // connection lost before the answer: same
        assert_eq!(send(None).downcast_ref::<Unknown>().map(|u| u.changeset), Some(42));
        // conflict: nothing was applied
        let c = send(Some(("409 Conflict", "Version mismatch: Provided 2, server had: 3 of Node 1234")));
        let c = c.downcast_ref::<Conflict>().expect("conflict");
        assert_eq!((c.kind, c.id), (Kind::Node, 1234));
        assert!(send(Some(("409 Conflict", "Version mismatch: Provided 2, server had: 3 of Node 1234"))).downcast_ref::<Unknown>().is_none());
    }

    #[test]
    fn only_loopback_is_local() {
        assert!(Server::local("http://127.0.0.1:9077").is_local());
        assert!(!Server::production().is_local());
        assert!(!Server::local("http://127.0.0.1.evil.com").is_local());
    }
}
