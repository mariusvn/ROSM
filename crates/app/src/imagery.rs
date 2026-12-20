//! Background imagery: XYZ / TMS tile sources, fetched by worker threads, kept on disk
//! (`<cache>/rosm/tiles/<source>/<z>/<x>/<y>`) and in GPU textures. While a tile loads, the nearest loaded
//! ancestor is drawn scaled up, so panning never shows holes. Per-source offset in metres (east, north).

use crate::view::View;
use ahash::{AHashMap, AHashSet};
use egui::{Color32, ColorImage, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};

#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub id: String,
    pub name: String,
    /// `{z}`, `{x}`, `{y}`, `{-y}` (TMS rows), `{switch:a,b,c}` (sub-domains).
    pub url: String,
    pub max_zoom: u8,
    pub attribution: String,
    /// Simultaneous downloads allowed by the provider's usage policy.
    pub conns: usize,
    /// Added by the user (saved with the settings).
    pub custom: bool,
}

pub fn builtin() -> Vec<Source> {
    let s = |id: &str, name: &str, url: &str, max_zoom, attribution: &str, conns| Source { id: id.into(), name: name.into(), url: url.into(), max_zoom, attribution: attribution.into(), conns, custom: false };
    vec![
        // tile.openstreetmap.org usage policy: identified client, at most 2 connections
        s("osm", "OpenStreetMap (standard)", "https://tile.openstreetmap.org/{z}/{x}/{y}.png", 19, "© contributeurs OpenStreetMap", 2),
        s("esri", "Esri World Imagery", "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}", 19, "Esri, Maxar, Earthstar Geographics", 4),
        s(
            "fr.ign.bdortho",
            "IGN BD ORTHO (France)",
            "https://data.geopf.fr/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=ORTHOIMAGERY.ORTHOPHOTOS&STYLE=normal&TILEMATRIXSET=PM&FORMAT=image/jpeg&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}",
            20,
            "IGN BD ORTHO",
            4,
        ),
    ]
}

/// Tile address: (source id, z, x, y).
type TKey = (Arc<str>, u8, u32, u32);

const WORLD: f64 = 2.0 * std::f64::consts::PI * osm::R;
const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 3600);
const RETRY: f64 = 30.0;
const KEEP: usize = 600;

fn url_for(src: &Source, z: u8, x: u32, y: u32) -> String {
    let mut u = src.url.replace("{z}", &z.to_string()).replace("{x}", &x.to_string()).replace("{y}", &y.to_string()).replace("{-y}", &((1u32 << z) - 1 - y).to_string());
    if let Some(i) = u.find("{switch:") {
        if let Some(j) = u[i..].find('}') {
            let opts: Vec<String> = u[i + 8..i + j].split(',').map(str::to_string).collect();
            let pick = opts[((x + y) as usize) % opts.len().max(1)].clone();
            u.replace_range(i..i + j + 1, &pick);
        }
    }
    u
}

/// Mercator box of a tile: [minx, miny, maxx, maxy].
fn tile_box(z: u8, x: u32, y: u32) -> [f64; 4] {
    let w = WORLD / (1u64 << z) as f64;
    let (x0, y1) = (x as f64 * w - WORLD / 2.0, WORLD / 2.0 - y as f64 * w);
    [x0, y1 - w, x0 + w, y1]
}

struct Job {
    key: TKey,
    url: String,
    path: PathBuf,
    conns: usize,
}

enum Fetched {
    Image(ColorImage),
    /// The server has no tile here (404, blank).
    None,
    Error(String),
}

#[derive(Default)]
struct Shared {
    queue: Mutex<(Vec<Job>, AHashSet<TKey>)>,
    cv: Condvar,
    network: AtomicUsize,
}

enum Slot {
    Ready(TextureHandle, u64),
    Missing(f64),
}

pub struct Imagery {
    pub sources: Vec<Source>,
    /// Index into `sources` of the background shown under the data.
    pub active: Option<usize>,
    pub visible: bool,
    pub opacity: f32,
    /// Offset per source id, metres (east, north).
    pub offsets: AHashMap<String, [f64; 2]>,
    slots: AHashMap<TKey, Slot>,
    shared: Arc<Shared>,
    tx: Sender<(TKey, Fetched)>,
    rx: Receiver<(TKey, Fetched)>,
    workers: usize,
    /// Tiles drawn this frame and still missing, nearest the centre first.
    wanted: Vec<(f32, Job)>,
    frame: u64,
    pub last_error: Option<String>,
    cache: Option<PathBuf>,
}

impl Default for Imagery {
    fn default() -> Self {
        let (tx, rx) = channel();
        Imagery {
            sources: builtin(),
            active: None,
            visible: true,
            opacity: 1.0,
            offsets: AHashMap::new(),
            slots: AHashMap::new(),
            shared: Arc::default(),
            tx,
            rx,
            workers: 0,
            wanted: Vec::new(),
            frame: 0,
            last_error: None,
            cache: dirs::cache_dir().map(|d| d.join("rosm").join("tiles")),
        }
    }
}

fn fetch(agent: &ureq::Agent, job: &Job, shared: &Shared) -> Fetched {
    let fresh = std::fs::metadata(&job.path).ok().and_then(|m| m.modified().ok()).is_some_and(|t| SystemTime::now().duration_since(t).unwrap_or_default() < MAX_AGE);
    let cached = || std::fs::read(&job.path).ok();
    if let Some(b) = fresh.then(cached).flatten() {
        match decode(&b) {
            img @ Fetched::Image(_) => return img,
            // a broken file would be read first for 30 days: drop it and download again
            _ => drop(std::fs::remove_file(&job.path)),
        }
    }
    // the provider's connection limit, shared by all workers
    while shared.network.fetch_add(1, Ordering::SeqCst) >= job.conns {
        shared.network.fetch_sub(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(15));
    }
    let r = agent.get(&job.url).call();
    shared.network.fetch_sub(1, Ordering::SeqCst);
    match r {
        Ok(mut resp) if resp.status() == 200 => match resp.body_mut().with_config().limit(8 << 20).read_to_vec() {
            Ok(b) => keep(&job.path, &b),
            Err(e) => cached().map_or(Fetched::Error(e.to_string()), |b| decode(&b)),
        },
        Ok(resp) if matches!(resp.status().as_u16(), 204 | 404) => Fetched::None,
        Ok(resp) => cached().map_or(Fetched::Error(format!("HTTP {}", resp.status())), |b| decode(&b)),
        // offline: a stale tile is better than none
        Err(e) => cached().map_or(Fetched::Error(e.to_string()), |b| decode(&b)),
    }
}

/// Decodes a downloaded tile and caches it only if it is an image (not an error page sent as 200).
fn keep(path: &std::path::Path, b: &[u8]) -> Fetched {
    let img = decode(b);
    if let (Fetched::Image(_), Some(dir)) = (&img, path.parent()) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(path, b);
    }
    img
}

fn decode(b: &[u8]) -> Fetched {
    match image::load_from_memory(b) {
        Ok(img) => {
            let img = img.to_rgba8();
            Fetched::Image(ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()))
        }
        Err(e) => Fetched::Error(format!("image illisible : {e}")),
    }
}

impl Imagery {
    pub fn active_source(&self) -> Option<&Source> {
        self.active.and_then(|i| self.sources.get(i)).filter(|_| self.visible)
    }

    pub fn offset(&self, id: &str) -> [f64; 2] {
        self.offsets.get(id).copied().unwrap_or([0.0, 0.0])
    }

    fn spawn_workers(&mut self, ctx: &egui::Context) {
        while self.workers < 6 {
            self.workers += 1;
            let (shared, tx, ctx) = (self.shared.clone(), self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let agent: ureq::Agent = ureq::Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(20)))
                    .user_agent(concat!("rosm/", env!("CARGO_PKG_VERSION"), " (OpenStreetMap editor)"))
                    .http_status_as_error(false)
                    .build()
                    .into();
                loop {
                    let job = {
                        let mut q = shared.queue.lock().unwrap();
                        loop {
                            if let Some(j) = q.0.pop() {
                                q.1.insert(j.key.clone());
                                break j;
                            }
                            q = shared.cv.wait(q).unwrap();
                        }
                    };
                    let r = fetch(&agent, &job, &shared);
                    shared.queue.lock().unwrap().1.remove(&job.key);
                    if tx.send((job.key, r)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
    }

    /// Turns finished downloads into textures. Call once per frame, before drawing.
    pub fn receive(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        let now = ctx.input(|i| i.time);
        while let Ok((key, r)) = self.rx.try_recv() {
            match r {
                Fetched::Image(img) => {
                    let tex = ctx.load_texture(format!("tile {}/{}/{}/{}", key.0, key.1, key.2, key.3), img, TextureOptions::LINEAR);
                    self.slots.insert(key, Slot::Ready(tex, self.frame));
                    self.last_error = None;
                }
                Fetched::None => {
                    self.slots.insert(key, Slot::Missing(f64::INFINITY));
                }
                Fetched::Error(e) => {
                    self.last_error = Some(e);
                    self.slots.insert(key, Slot::Missing(now));
                }
            }
        }
        if self.slots.len() > KEEP {
            // drop the textures used least recently
            let mut ready: Vec<(u64, TKey)> = self.slots.iter().filter_map(|(k, s)| if let Slot::Ready(_, f) = s { Some((*f, k.clone())) } else { None }).collect();
            ready.sort_by_key(|r| r.0);
            for (f, k) in ready.into_iter().take(self.slots.len() - KEEP / 2) {
                if f + 2 < self.frame {
                    self.slots.remove(&k);
                }
            }
        }
    }

    /// Draws `src` (index into `sources`) under the data of `view`, with an opacity and the source's offset.
    pub fn draw(&mut self, ctx: &egui::Context, painter: &Painter, view: &View, src: usize, opacity: f32) {
        let Some(s) = self.sources.get(src).cloned() else { return };
        let id: Arc<str> = s.id.as_str().into();
        let off = self.offset(&s.id);
        let k = osm::merc_scale(view.center);
        let off = [off[0] * k, off[1] * k];
        // tile level: pixels of the tile match physical pixels (rounded so a 125 % display does not double the tiles)
        let level = view.step as f32 / crate::view::STEPS_PER_LEVEL as f32 + view.ppp.log2();
        let z = ((level - 0.35).ceil().max(0.0) as u8).min(s.max_zoom);
        let vis = view.visible();
        let (vis, n) = ([vis[0] - off[0], vis[1] - off[1], vis[2] - off[0], vis[3] - off[1]], 1u32 << z);
        let w = WORLD / n as f64;
        let col = |m: f64| (((m + WORLD / 2.0) / w).floor().max(0.0) as u32).min(n - 1);
        let row = |m: f64| (((WORLD / 2.0 - m) / w).floor().max(0.0) as u32).min(n - 1);
        let (x0, x1, y0, y1) = (col(vis[0]), col(vis[2]), row(vis[3]), row(vis[1]));
        if (x1 - x0 + 1) as u64 * (y1 - y0 + 1) as u64 > 600 {
            return;
        }
        let tint = Color32::from_white_alpha((opacity.clamp(0.0, 1.0) * 255.0) as u8);
        let now = ctx.input(|i| i.time);
        let screen = |b: [f64; 4]| Rect::from_two_pos(view.to_screen([b[0] + off[0], b[3] + off[1]]), view.to_screen([b[2] + off[0], b[1] + off[1]]));
        let center = view.rect.center();
        let frame = self.frame;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let rect = screen(tile_box(z, x, y));
                let key: TKey = (id.clone(), z, x, y);
                match self.slots.get_mut(&key) {
                    Some(Slot::Ready(tex, used)) => {
                        *used = frame;
                        painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
                        continue;
                    }
                    Some(Slot::Missing(t)) if now - *t < RETRY => {}
                    _ => {
                        let path = self.cache.as_ref().map(|c| c.join(&s.id).join(z.to_string()).join(x.to_string()).join(y.to_string())).unwrap_or_default();
                        let d = (rect.center() - center).length();
                        self.wanted.push((d, Job { key: key.clone(), url: url_for(&s, z, x, y), path, conns: s.conns }));
                    }
                }
                // nearest loaded ancestor, scaled up
                for up in 1..=6u8.min(z) {
                    let pk: TKey = (id.clone(), z - up, x >> up, y >> up);
                    if let Some(Slot::Ready(tex, used)) = self.slots.get_mut(&pk) {
                        *used = frame;
                        let f = 1.0 / (1u32 << up) as f32;
                        let (u, v) = ((x & ((1 << up) - 1)) as f32 * f, (y & ((1 << up) - 1)) as f32 * f);
                        painter.image(tex.id(), rect, Rect::from_min_max(Pos2::new(u, v), Pos2::new(u + f, v + f)), tint);
                        break;
                    }
                }
            }
        }
        if !self.wanted.is_empty() {
            self.spawn_workers(ctx);
        }
    }

    /// Hands this frame's missing tiles to the workers (nearest the centre first); older requests are dropped.
    pub fn end_frame(&mut self) {
        let mut wanted = std::mem::take(&mut self.wanted);
        wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut q = self.shared.queue.lock().unwrap();
        let busy = std::mem::take(&mut q.1);
        q.0 = wanted.into_iter().map(|w| w.1).filter(|j| !busy.contains(&j.key)).collect();
        q.1 = busy;
        drop(q);
        self.shared.cv.notify_all();
    }

    pub fn store(&self, st: &mut dyn eframe::Storage) {
        let active = self.active.and_then(|i| self.sources.get(i)).map(|s| s.id.clone()).unwrap_or_default();
        st.set_string("imagery", format!("{active}\t{}\t{}", self.opacity, self.visible as u8));
        let offs: Vec<String> = self.offsets.iter().filter(|(_, o)| **o != [0.0, 0.0]).map(|(id, o)| format!("{id}\t{}\t{}", o[0], o[1])).collect();
        st.set_string("imagery_offsets", offs.join("\n"));
        let custom: Vec<String> = self.sources.iter().filter(|s| s.custom).map(|s| format!("{}\t{}\t{}", s.name, s.url, s.max_zoom)).collect();
        st.set_string("imagery_custom", custom.join("\n"));
    }

    pub fn restore(&mut self, st: &dyn eframe::Storage) {
        for l in st.get_string("imagery_custom").unwrap_or_default().lines() {
            if let [name, url, z] = l.split('\t').collect::<Vec<_>>()[..] {
                self.add_custom(name, url, z.parse().unwrap_or(19));
            }
        }
        for l in st.get_string("imagery_offsets").unwrap_or_default().lines() {
            if let [id, e, n] = l.split('\t').collect::<Vec<_>>()[..] {
                self.offsets.insert(id.to_string(), [e.parse().unwrap_or(0.0), n.parse().unwrap_or(0.0)]);
            }
        }
        if let Some(s) = st.get_string("imagery") {
            if let [id, op, vis] = s.split('\t').collect::<Vec<_>>()[..] {
                self.active = self.sources.iter().position(|x| x.id == id);
                self.opacity = op.parse().unwrap_or(1.0);
                self.visible = vis != "0";
            }
        }
    }

    /// Adds a user source; returns its index.
    pub fn add_custom(&mut self, name: &str, url: &str, max_zoom: u8) -> usize {
        let id = format!("custom.{}", name.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase());
        self.sources.retain(|s| s.id != id);
        self.sources.push(Source { id, name: name.into(), url: url.into(), max_zoom, attribution: name.into(), conns: 2, custom: true });
        self.sources.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_images_are_cached() {
        let dir = std::env::temp_dir().join(format!("rosm-tile-test-{}", std::process::id()));
        let bad = dir.join("bad.png");
        assert!(matches!(keep(&bad, b"<html>quota exceeded</html>"), Fetched::Error(_)));
        assert!(!bad.exists());
        let mut png = Vec::new();
        image::RgbaImage::new(2, 2).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let good = dir.join("good.png");
        assert!(matches!(keep(&good, &png), Fetched::Image(_)));
        assert!(good.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn urls_and_boxes() {
        let s = Source { id: "t".into(), name: "t".into(), url: "https://{switch:a,b}.t/{z}/{x}/{-y}".into(), max_zoom: 19, attribution: String::new(), conns: 2, custom: false };
        assert_eq!(url_for(&s, 2, 1, 0), "https://b.t/2/1/3");
        // tile 0/0/0 is the whole Mercator square
        let b = tile_box(0, 0, 0);
        assert!((b[0] + WORLD / 2.0).abs() < 1e-6 && (b[3] - WORLD / 2.0).abs() < 1e-6);
        // Montpellier at z17
        let m = osm::to_merc(43.6119, 3.8772);
        let w = WORLD / (1u64 << 17) as f64;
        assert_eq!((((m[0] + WORLD / 2.0) / w) as u32, ((WORLD / 2.0 - m[1]) / w) as u32), (66947, 47856));
    }
}
