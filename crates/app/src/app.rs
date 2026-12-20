//! Main window: JOSM layout (menus, toolbar, mode palette on the left, map, panel column on the right,
//! status bar), layers, actions, files, autosave and dialogs.

use crate::keymap::{Action, Keymap, ALL};
use crate::map::MapState;
use crate::panels::{Panels, TagsState};
use crate::render::{LayerGpu, Map2d};
use crate::view::View;
use crate::Args;
use egui::{Button, Key, RichText, Ui};
use osm::{ops, DataSet, Edit, Kind, Prim};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

pub struct Layer {
    pub uid: String,
    pub name: String,
    pub path: Option<PathBuf>,
    pub ds: DataSet,
    pub sel: Vec<Prim>,
    pub gpu: LayerGpu,
    /// `ds.version` at the last save to file / autosave.
    pub saved: u64,
    pub autosaved: u64,
    pub visible: bool,
    /// Changeset whose upload result is unknown: no new upload until the user has checked it.
    pub upload_blocked: Option<u64>,
}

impl Layer {
    pub fn unsaved(&self) -> bool {
        self.ds.version != self.saved
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Select,
    Draw,
    Zoom,
    Building,
}

impl Mode {
    pub fn help(self) -> &'static str {
        match self {
            Mode::Select => "Glisser pour déplacer ; Shift pour ajouter à la sélection (Ctrl pour basculer) ; Ctrl+Shift pour pivoter ; Ctrl+Alt pour redimensionner ; Alt+clic pour cycler ; glisser dans le vide pour sélectionner une zone",
            Mode::Draw => "Clic pour placer un nœud ; clic sur le dernier nœud, Entrée ou Échap pour terminer ; clic sur le premier nœud pour fermer",
            Mode::Zoom => "Glisser un rectangle pour zoomer ; clic pour zoomer, clic droit pour dézoomer",
            Mode::Building => "Clic sur un coin, clic sur l'autre bout de la façade, puis clic pour la profondeur ; Échap pour annuler",
        }
    }
}

struct Loaded {
    name: String,
    path: Option<PathBuf>,
    uid: Option<String>,
    result: Result<DataSet, String>,
}

pub struct Clip {
    nodes: Vec<([f64; 2], Vec<(String, String)>)>,
    ways: Vec<(Vec<usize>, Vec<(String, String)>)>,
    center: [f64; 2],
}

/// Full-width list row: label, and a weak note aligned right.
enum Row<'a> {
    Action(Option<egui::ImageSource<'static>>),
    Preset(&'a presets::Item),
}

/// One 24 px row of the command palette or preset search: icon, name, group or shortcut on the right.
fn list_row(ui: &mut Ui, selected: bool, label: &str, note: &str, row: Row) -> egui::Response {
    use crate::theme as t;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
    let bg = if selected { t::SEL_BG } else if resp.hovered() { t::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, bg);
    let icon_at = egui::Rect::from_center_size(rect.left_center() + egui::vec2(15.0, 0.0), egui::vec2(14.0, 14.0));
    let mono = match row {
        Row::Preset(it) => {
            crate::preview::paint(ui.painter(), icon_at.expand(1.0), it);
            false
        }
        Row::Action(src) => {
            if let Some(src) = src {
                crate::icons::paint(ui, src, icon_at.center(), 14.0, if selected { t::SEL_ICON } else { t::STATUS_TEXT });
            }
            true
        }
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    ui.painter().text(rect.left_center() + egui::vec2(30.0, 0.0), egui::Align2::LEFT_CENTER, label, font.clone(), if selected { t::SEL_TEXT } else { t::TEXT });
    let note_font = if mono { egui::FontId::monospace(11.5) } else { font };
    ui.painter().text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, note, note_font, if selected { t::SEL_NOTE } else { crate::dialog::HINT });
    if selected {
        resp.scroll_to_me(None);
    }
    resp
}

/// Icon of an action where the toolbar or mode palette has one.
fn action_icon(a: Action) -> Option<egui::ImageSource<'static>> {
    use crate::icons::icon;
    use Action::*;
    Some(match a {
        Open => icon!("open"),
        Save => icon!("save"),
        Download => icon!("download"),
        Upload => icon!("upload"),
        Undo => icon!("undo"),
        Redo => icon!("redo"),
        ZoomIn => icon!("zoom-in"),
        ZoomSelection => icon!("zoom-fit"),
        Combine => icon!("combine-ways"),
        Split => icon!("split-way"),
        Orthogonalize => icon!("orthogonalize"),
        Circle => icon!("circularize"),
        ModeSelect => icon!("select"),
        ModeDraw => icon!("draw-way"),
        DrawBuildings => icon!("draw-building"),
        Delete => icon!("delete"),
        Validate => icon!("validate"),
        _ => return None,
    })
}

/// "il y a 12 min", "il y a 3 h", "il y a 2 j".
fn ago(secs: u64) -> String {
    match secs {
        s if s < 3600 => format!("il y a {} min", s / 60),
        s if s < 86400 => format!("il y a {} h", s / 3600),
        s => format!("il y a {} j", s / 86400),
    }
}

/// Command palette and preset search frame: a search line over a list, no title strip.
fn search_window(ctx: &egui::Context, id: &str, query: &mut String, hint: &str, list: impl FnOnce(&mut Ui)) {
    egui::Window::new(id).title_bar(false).resizable(false).collapsible(false).frame(crate::dialog::frame()).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 22.0), egui::Sense::hover());
                crate::icons::paint(ui, crate::icons::icon!("search"), r.center(), 16.0, crate::theme::WEAK);
                ui.add(egui::TextEdit::singleline(query).hint_text(hint).frame(egui::Frame::NONE).font(egui::FontId::proportional(13.0)).desired_width(f32::INFINITY)).request_focus();
            });
        });
        let r = ui.min_rect();
        ui.painter().hline(r.x_range(), r.bottom() - 0.5, egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE));
        egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 4)).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(12.0 * 24.0).show(ui, list);
        });
    });
}

#[derive(Default)]
pub struct PaletteState {
    query: String,
    pick: usize,
}

pub struct App {
    pub layers: Vec<Layer>,
    pub active: Option<usize>,
    pub view: View,
    pub mode: Mode,
    pub map2d: Option<Map2d>,
    pub render_state: Option<egui_wgpu::RenderState>,
    pub view3d: crate::view3d::View3d,
    pub editor3d: crate::building3d::Editor,
    pub km: Keymap,
    pub presets: presets::Presets,
    pub panels: Panels,
    pub map: MapState,
    pub tags: TagsState,
    pub pending: Vec<Action>,
    msg: Option<(String, bool)>,
    loading: Vec<String>,
    tx: Sender<Loaded>,
    rx: Receiver<Loaded>,
    palette: Option<PaletteState>,
    pub preset_search: Option<PaletteState>,
    show_shortcuts: bool,
    clip: Option<Clip>,
    autosave_dir: Option<PathBuf>,
    pub(crate) last_autosave: f64,
    recover: Vec<PathBuf>,
    /// Held while the app runs (see `new`); dropping it releases the lock.
    _instance_lock: Option<std::fs::File>,
    quit_dialog: bool,
    close_dialog: Option<usize>,
    may_close: bool,
    args: Args,
    started: bool,
    shot_requested: bool,
    uid_counter: u64,
    script: Option<crate::script::Script>,
    dump: bool,
    pub show_perf: bool,
    pub imagery: crate::imagery::Imagery,
    pub dl: Option<crate::download::DownloadDialog>,
    pub tool_dialog: Option<crate::tools_ui::ToolDialog>,
    pub validation: Option<crate::validation::Results>,
    /// Current and previous non-empty selections (layer uid, objects), for "paste tags from previous selection".
    pub sel_now: Option<(String, Vec<Prim>)>,
    pub sel_prev: Option<(String, Vec<Prim>)>,
    offset_dialog: bool,
    /// "Ajouter une source" dialog: name, URL, max zoom.
    custom_source: Option<(String, String, String)>,
    pub net: crate::net::Net,
    /// Last frame: (CPU time of our update in ms, tiles rebuilt).
    pub perf: (f32, usize),
    /// Window title last sent to the system.
    title: String,
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

/// Writes through a temporary file, so a crash mid-write never leaves a truncated file.
fn write_atomic(path: &Path, data: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("osm.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut f, data.as_bytes())?;
    // on disk before the rename: a power cut must not leave an empty file in place of the good one
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

impl App {
    pub fn new(cc: &eframe::CreationContext, args: Args) -> Self {
        crate::theme::apply(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let map2d = cc.wgpu_render_state.as_ref().map(Map2d::new);
        let presets = presets::Presets::parse(include_str!("../../../data/defaultpresets.xml")).unwrap_or_else(|e| {
            log::error!("presets: {e}");
            Default::default()
        });
        let net = crate::net::Net::new(args.screenshot.is_some() || args.script.is_some());
        let (tx, rx) = channel();
        let autosave_dir = dirs::data_dir().map(|d| d.join("rosm").join("autosave"));
        // the first instance holds this lock for its whole life; a second one must not offer (and delete)
        // the autosaves of the first, which may still be running
        let lock = dirs::data_dir().and_then(|d| {
            std::fs::create_dir_all(d.join("rosm")).ok()?;
            std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(d.join("rosm").join("instance.lock")).ok()
        });
        let alone = lock.as_ref().is_none_or(|f| f.try_lock().is_ok());
        let recover: Vec<PathBuf> = autosave_dir
            .as_ref()
            .filter(|_| alone)
            .and_then(|d| std::fs::read_dir(d).ok())
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "osm")).collect())
            .unwrap_or_default();
        let mut app = App {
            layers: Vec::new(),
            active: None,
            view: View::default(),
            mode: Mode::Select,
            map2d,
            render_state: cc.wgpu_render_state.clone(),
            view3d: Default::default(),
            editor3d: Default::default(),
            km: Keymap::load(),
            presets,
            panels: Panels::default(),
            map: MapState::default(),
            tags: TagsState::default(),
            pending: Vec::new(),
            msg: None,
            loading: Vec::new(),
            tx,
            rx,
            palette: None,
            preset_search: None,
            show_shortcuts: false,
            clip: None,
            autosave_dir,
            last_autosave: 0.0,
            recover: if args.screenshot.is_some() { Vec::new() } else { recover },
            _instance_lock: lock,
            quit_dialog: false,
            close_dialog: None,
            may_close: false,
            args,
            started: false,
            shot_requested: false,
            uid_counter: 0,
            script: None,
            dump: false,
            show_perf: false,
            imagery: Default::default(),
            dl: None,
            tool_dialog: None,
            validation: None,
            sel_now: None,
            sel_prev: None,
            offset_dialog: false,
            custom_source: None,
            net,
            perf: (0.0, 0),
            title: String::new(),
        };
        if let Some(s) = app.args.script.take() {
            match crate::script::Script::parse(&s) {
                Ok(s) => app.script = Some(s),
                Err(e) => {
                    eprintln!("--script : {e}");
                    std::process::exit(2);
                }
            }
        }
        if app.args.screenshot.is_none() {
            if let Some(st) = cc.storage {
                app.panels.restore(st);
                app.imagery.restore(st);
                if st.get_string("theme").as_deref() == Some("carto") {
                    crate::style::set_theme(crate::style::Theme::Carto);
                }
                if let Some(v) = st.get_string("view") {
                    let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if let [x, y, s] = p[..] {
                        app.view.center = [x, y];
                        app.view.step = s as i32;
                    }
                }
            }
        }
        if !app.km.errors.is_empty() {
            app.error(format!("keymap.txt : {}", app.km.errors.join(" ; ")));
        }
        for f in std::mem::take(&mut app.args.files) {
            app.open(&cc.egui_ctx, f, None);
        }
        app
    }

    pub fn info(&mut self, s: impl Into<String>) {
        self.msg = Some((s.into(), false));
    }

    pub fn error(&mut self, s: impl Into<String>) {
        self.msg = Some((s.into(), true));
    }

    pub fn layer(&self) -> Option<&Layer> {
        self.active.map(|i| &self.layers[i])
    }

    pub fn layer_mut(&mut self) -> Option<&mut Layer> {
        self.active.map(|i| &mut self.layers[i])
    }

    fn new_uid(&mut self) -> String {
        self.uid_counter += 1;
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        format!("{t}-{}", self.uid_counter)
    }

    pub fn add_layer(&mut self, name: String, ds: DataSet, path: Option<PathBuf>, uid: Option<String>) {
        let uid = uid.unwrap_or_else(|| self.new_uid());
        let v = ds.version;
        let first = self.layers.is_empty();
        if ds.missing_refs > 0 {
            self.error(format!("{name} : {} nœuds absents du fichier ignorés : ce calque ne peut pas être envoyé", ds.missing_refs));
        }
        self.layers.push(Layer { uid, name, path, ds, sel: Vec::new(), gpu: LayerGpu::default(), saved: v, autosaved: v, visible: true, upload_blocked: None });
        self.active = Some(self.layers.len() - 1);
        if first {
            self.zoom_data();
        }
    }

    pub fn open(&mut self, ctx: &egui::Context, path: PathBuf, uid: Option<String>) {
        let name = file_name(&path);
        self.loading.push(name.clone());
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        let recovered = uid.is_some();
        // a large .pbf is read only inside the view, when the view is small enough (same limit as the API)
        let v = self.view.visible();
        let ((s, w), (n, e)) = (osm::to_latlon([v[0], v[1]]), osm::to_latlon([v[2], v[3]]));
        let area = (self.view.rect.width() > 0.0 && (e - w) * (n - s) <= 0.25).then_some([w, s, e, n]);
        std::thread::spawn(move || {
            let result = osm::read_file(&path, area).map_err(|e| format!("{e:#}"));
            // only a plain .osm is saved back to the file it came from; others go through "Enregistrer sous"
            let plain = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("osm"));
            let (name, path) = if recovered { (format!("Récupéré {name}"), None) } else { (name, plain.then_some(path)) };
            let _ = tx.send(Loaded { name, path, uid, result });
            ctx.request_repaint();
        });
    }

    fn receive(&mut self) {
        while let Ok(l) = self.rx.try_recv() {
            let base = l.path.as_ref().map(|p| file_name(p)).unwrap_or_else(|| l.name.trim_start_matches("Récupéré ").to_string());
            if let Some(i) = self.loading.iter().position(|x| *x == base) {
                self.loading.remove(i);
            } else {
                self.loading.pop();
            }
            match l.result {
                Ok(ds) => {
                    let recovered = l.uid.is_some();
                    self.add_layer(l.name, ds, l.path, l.uid);
                    if recovered {
                        // recovered data is not saved anywhere yet
                        let la = self.layers.last_mut().unwrap();
                        la.saved = u64::MAX;
                    }
                }
                Err(e) => self.error(format!("Impossible d'ouvrir {} : {e}", l.name)),
            }
        }
    }

    fn save(&mut self, ask: bool) {
        let Some(i) = self.active else { return self.error("Aucun calque à enregistrer") };
        self.save_layer(i, ask);
    }

    fn save_layer(&mut self, i: usize, ask: bool) -> bool {
        let l = &self.layers[i];
        let path = match (&l.path, ask) {
            (Some(p), false) => p.clone(),
            _ => match rfd::FileDialog::new().add_filter("OpenStreetMap", &["osm"]).set_file_name(format!("{}.osm", l.name.trim_end_matches(".osm"))).save_file() {
                Some(p) => p,
                None => return false,
            },
        };
        match write_atomic(&path, &osm::write_osm(&l.ds)) {
            Ok(()) => {
                let l = &mut self.layers[i];
                l.saved = l.ds.version;
                l.name = file_name(&path);
                l.path = Some(path.clone());
                self.info(format!("Enregistré : {}", path.display()));
                true
            }
            Err(e) => {
                self.error(format!("Échec de l'enregistrement de {} : {e}", path.display()));
                false
            }
        }
    }

    fn autosave_path(&self, l: &Layer) -> Option<PathBuf> {
        self.autosave_dir.as_ref().map(|d| d.join(format!("{}.osm", l.uid)))
    }

    /// Writes changed layers to the autosave folder, only while the user is not dragging or typing.
    fn autosave(&mut self, ctx: &egui::Context) {
        // ROSM_AUTOSAVE_SECS overrides the 60 s period (tests)
        let every: f64 = std::env::var("ROSM_AUTOSAVE_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0);
        let now = ctx.input(|i| i.time);
        let changed = self.layers.iter().any(|l| l.ds.version != l.autosaved);
        if !changed {
            self.last_autosave = now;
            return;
        }
        if now - self.last_autosave < every {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(every - (now - self.last_autosave) + 0.1));
            return;
        }
        if ctx.input(|i| i.pointer.any_down()) || ctx.egui_wants_keyboard_input() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
            return;
        }
        self.last_autosave = now;
        let Some(dir) = self.autosave_dir.clone() else { return };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            return self.error(format!("Sauvegarde automatique impossible : {e}"));
        }
        for i in 0..self.layers.len() {
            if self.layers[i].ds.version == self.layers[i].autosaved {
                continue;
            }
            let path = self.autosave_path(&self.layers[i]).unwrap();
            match write_atomic(&path, &osm::write_osm(&self.layers[i].ds)) {
                Ok(()) => self.layers[i].autosaved = self.layers[i].ds.version,
                Err(e) => self.error(format!("Sauvegarde automatique impossible : {e}")),
            }
        }
    }

    fn drop_autosave(&self, l: &Layer) {
        if let Some(p) = self.autosave_path(l) {
            let _ = std::fs::remove_file(p);
        }
    }

    fn close_layer(&mut self, i: usize) {
        let l = self.layers.remove(i);
        self.drop_autosave(&l);
        self.active = if self.layers.is_empty() { None } else { Some(self.active.unwrap_or(0).min(self.layers.len() - 1)) };
        self.map.reset();
    }

    pub fn set_mode(&mut self, m: Mode) {
        self.map.finish_draw();
        self.mode = m;
    }

    fn zoom_data(&mut self) {
        let Some(l) = self.layer() else { return };
        let b = osm::bbox(l.ds.nodes.iter().filter(|n| !n.meta.deleted).map(|n| n.pos)).or_else(|| l.ds.bounds.first().copied());
        if let Some(b) = b {
            self.view.fit(b);
        }
    }

    pub fn zoom_selection(&mut self) {
        let Some(l) = self.layer() else { return };
        let b = l.sel.iter().filter_map(|&p| l.ds.prim_bbox(p)).reduce(osm::union);
        match b {
            Some(b) => {
                self.view.fit(b);
                self.view.step = self.view.step.min(19 * crate::view::STEPS_PER_LEVEL);
            }
            None => self.info("Rien de sélectionné"),
        }
    }

    /// Runs an editing action as one undo step; a failed action leaves the data untouched.
    pub fn op(&mut self, name: &str, f: impl FnOnce(&mut Edit, &[Prim]) -> ops::R) {
        let Some(l) = self.layer_mut() else { return self.error("Aucun calque actif") };
        let sel = l.sel.clone();
        let mut e = l.ds.edit();
        match f(&mut e, &sel) {
            Ok(()) => {
                e.commit(name);
                let l = self.layer_mut().unwrap();
                let ds = &l.ds;
                l.sel.retain(|&p| ds.is_live(p));
                self.info(name.to_string());
            }
            Err(m) => {
                e.rollback();
                self.error(format!("{name} : {m}"));
            }
        }
    }

    fn copy(&mut self, ctx: &egui::Context) {
        let Some(l) = self.layer() else { return };
        let ds = &l.ds;
        let mut nodes: Vec<u32> = Vec::new();
        let mut ways: Vec<u32> = Vec::new();
        for &p in &l.sel {
            match p {
                Prim::Node(n) => nodes.push(n),
                Prim::Way(w) => {
                    ways.push(w);
                    nodes.extend(&ds.ways[w as usize].nodes);
                }
                Prim::Rel(_) => {}
            }
        }
        nodes.sort_unstable();
        nodes.dedup();
        if nodes.is_empty() {
            return self.info("Rien à copier");
        }
        let idx = |n: u32| nodes.binary_search(&n).unwrap();
        let clip = Clip {
            nodes: nodes.iter().map(|&n| (ds.nodes[n as usize].pos, ds.tag_pairs(Prim::Node(n)))).collect(),
            ways: ways.iter().map(|&w| (ds.ways[w as usize].nodes.iter().map(|&n| idx(n)).collect(), ds.tag_pairs(Prim::Way(w)))).collect(),
            center: {
                let b = osm::bbox(nodes.iter().map(|&n| ds.nodes[n as usize].pos)).unwrap();
                [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0]
            },
        };
        // tags as text on the system clipboard, so they paste anywhere (and back with Ctrl+Shift+V)
        let mut text: Vec<String> = l.sel.iter().flat_map(|&p| ds.tag_pairs(p)).map(|(k, v)| format!("{k}={v}")).collect();
        text.dedup();
        ctx.copy_text(text.join("\n"));
        let n = l.sel.len();
        self.clip = Some(clip);
        self.info(format!("{n} objet(s) copié(s)"));
    }

    fn paste(&mut self) {
        let Some(clip) = &self.clip else { return self.info("Le presse-papiers est vide") };
        let at = self.map.mouse.unwrap_or(self.view.center);
        let (dx, dy) = (at[0] - clip.center[0], at[1] - clip.center[1]);
        let clip_nodes = clip.nodes.clone();
        let clip_ways = clip.ways.clone();
        let Some(l) = self.layer_mut() else { return };
        let mut e = l.ds.edit();
        let ids: Vec<u32> = clip_nodes.iter().map(|(p, t)| {
            let t = e.intern_tags(t);
            e.add_node([p[0] + dx, p[1] + dy], t)
        }).collect();
        let mut sel: Vec<Prim> = Vec::new();
        for (ns, t) in &clip_ways {
            let t = e.intern_tags(t);
            sel.push(Prim::Way(e.add_way(ns.iter().map(|&i| ids[i]).collect(), t)));
        }
        if sel.is_empty() {
            sel = ids.iter().map(|&n| Prim::Node(n)).collect();
        }
        e.commit("Coller");
        l.sel = sel;
    }

    fn paste_tags(&mut self, ctx: &egui::Context) {
        let _ = ctx;
        let text = arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default();
        let pairs: Vec<(String, String)> = text
            .lines()
            .filter_map(|l| l.split_once('=').or_else(|| l.split_once('\t')))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .filter(|(k, _)| !k.is_empty() && !k.contains(' '))
            .collect();
        if pairs.is_empty() {
            return self.info("Pas de tags « clé=valeur » dans le presse-papiers");
        }
        self.op("Coller les tags", |e, sel| {
            if sel.is_empty() {
                return Err("rien de sélectionné".into());
            }
            for &p in sel {
                for (k, v) in &pairs {
                    e.set_tag(p, k, Some(v));
                }
            }
            Ok(())
        });
    }

    pub fn run(&mut self, ctx: &egui::Context, a: Action) {
        use Action::*;
        match a {
            NewLayer => {
                let n = self.layers.len() + 1;
                self.add_layer(format!("Calque {n}"), DataSet::new(), None, None);
            }
            Open => {
                if let Some(files) = rfd::FileDialog::new().add_filter("Données OSM", &["osm", "xml", "pbf", "gz", "bz2", "xz", "geojson", "json"]).pick_files() {
                    for f in files {
                        self.open(ctx, f, None);
                    }
                }
            }
            Save => self.save(false),
            SaveAs => self.save(true),
            CloseLayer => match self.active {
                Some(i) if self.layers[i].unsaved() => self.close_dialog = Some(i),
                Some(i) => self.close_layer(i),
                None => {}
            },
            Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Undo | Redo => {
                self.map.finish_draw();
                let Some(l) = self.layer_mut() else { return };
                let r = if a == Undo { l.ds.undo() } else { l.ds.redo() };
                let ds = &l.ds;
                l.sel.retain(|&p| ds.is_live(p));
                match r {
                    Some(name) => self.info(format!("{} : {name}", if a == Undo { "Annulé" } else { "Refait" })),
                    None => self.info(if a == Undo { "Rien à annuler" } else { "Rien à refaire" }),
                }
            }
            Copy => self.copy(ctx),
            Paste => self.paste(),
            PasteTags => self.paste_tags(ctx),
            Delete => self.op("Supprimer", ops::delete),
            SelectAll => {
                if let Some(l) = self.layer_mut() {
                    l.sel = l.ds.live_prims().collect();
                }
            }
            SelectNone => {
                if self.mode == Mode::Building && !self.map.building.is_empty() {
                    self.map.building.clear();
                } else if self.mode == Mode::Draw && self.map.drawing() {
                    self.map.finish_draw();
                } else if let Some(l) = self.layer_mut() {
                    l.sel.clear();
                }
            }
            ModeSelect => self.set_mode(Mode::Select),
            ModeDraw => self.set_mode(Mode::Draw),
            ModeZoom => self.set_mode(Mode::Zoom),
            ZoomIn => self.view.zoom_at(1, self.view.rect.center()),
            ZoomOut => self.view.zoom_at(-1, self.view.rect.center()),
            ZoomData => self.zoom_data(),
            ZoomSelection => self.zoom_selection(),
            Orthogonalize => self.op("Orthogonaliser", ops::orthogonalize),
            Circle => self.op("Aligner en cercle", ops::circle),
            AlignLine => self.op("Aligner en ligne", ops::align_line),
            Reverse => self.op("Inverser la way", ops::reverse),
            Split => self.op("Scinder la way", ops::split),
            Combine => self.op("Combiner les ways", ops::combine),
            MergeNodes => self.op("Fusionner les nœuds", ops::merge_nodes),
            JoinNode => {
                let tol = 6.0 * self.view.mpp();
                self.op("Joindre le nœud à la way", |e, s| ops::join_node_to_way(e, s, tol));
            }
            Unglue => self.op("Dégluer", ops::unglue),
            Simplify => self.op("Simplifier la way", |e, s| ops::simplify(e, s, 3.0)),
            PresetSearch => self.preset_search = Some(PaletteState::default()),
            Palette => self.palette = Some(PaletteState::default()),
            Shortcuts => self.show_shortcuts = !self.show_shortcuts,
            Perf => self.show_perf = !self.show_perf,
            Login => self.net.login(ctx),
            Logout => {
                self.net.logout();
                self.info("Déconnecté d'OSM");
            }
            Download => self.open_download(),
            DownloadNew => self.download(ctx, false),
            Upload => self.open_upload(ctx),
            other => {
                self.run_tool(other);
            }
        }
    }

    /// A data layer to draw in: the active one, or a new one.
    pub fn ensure_layer(&mut self) {
        if self.active.is_none() {
            let n = self.layers.len() + 1;
            self.add_layer(format!("Calque {n}"), DataSet::new(), None, None);
        }
    }

    pub fn apply_preset(&mut self, i: usize) {
        let item = self.presets.items[i].clone();
        self.op(&format!("Preset {}", item.name), |e, sel| {
            if sel.is_empty() {
                return Err("rien de sélectionné".into());
            }
            for &p in sel {
                for f in &item.fields {
                    match f {
                        presets::Field::Key { key, value } => e.set_tag(p, key, Some(value)),
                        presets::Field::Check { key, on, default_on: true, .. } if e.ds().tag(p, key).is_none() => e.set_tag(p, key, Some(on)),
                        _ => {}
                    }
                }
            }
            Ok(())
        });
        self.tags.forced_preset = Some(i);
    }

    fn item(&mut self, ui: &mut Ui, a: Action) {
        let sc = self.km.text(ui.ctx(), a);
        if ui.add(Button::new(a.label()).shortcut_text(sc)).clicked() {
            self.pending.push(a);
            ui.close();
        }
    }

    fn menus(&mut self, ui: &mut Ui) {
        use Action::*;
        ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
        ui.spacing_mut().item_spacing.x = 0.0;
        egui::MenuBar::new().ui(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
            ui.menu_button("Fichier", |ui| {
                for a in [NewLayer, Open, Save, SaveAs, CloseLayer] {
                    self.item(ui, a);
                }
                ui.separator();
                self.item(ui, Quit);
            });
            ui.menu_button("Édition", |ui| {
                for a in [Undo, Redo] {
                    self.item(ui, a);
                }
                ui.separator();
                for a in [Copy, Paste, PasteTags, Delete] {
                    self.item(ui, a);
                }
                ui.separator();
                self.item(ui, Palette);
            });
            ui.menu_button("Affichage", |ui| {
                for a in [ZoomIn, ZoomOut, ZoomData, ZoomSelection] {
                    self.item(ui, a);
                }
                ui.separator();
                let cur = crate::style::theme();
                for (t, label) in [(crate::style::Theme::Josm, "Style JOSM (édition)"), (crate::style::Theme::Carto, "Style carte OSM (aperçu)")] {
                    if ui.radio(cur == t, label).clicked() {
                        crate::style::set_theme(t);
                        ui.close();
                    }
                }
                ui.separator();
                self.item(ui, Perf);
            });
            ui.menu_button("Mode", |ui| {
                for a in [ModeSelect, ModeDraw, ModeZoom] {
                    self.item(ui, a);
                }
            });
            // same groups and order as JOSM's menus
            let soon = |ui: &mut Ui, label: &str| {
                ui.add_enabled(false, Button::new(label)).on_disabled_hover_text("À venir");
            };
            ui.menu_button("Outils", |ui| {
                for a in [Split, Combine] {
                    self.item(ui, a);
                }
                ui.separator();
                for a in [Reverse, Simplify] {
                    self.item(ui, a);
                }
                ui.separator();
                for a in [Circle, AlignLine, Distribute, Orthogonalize, Mirror] {
                    self.item(ui, a);
                }
                ui.separator();
                for a in [FollowLine, AddNode, MoveNode, CreateCircle] {
                    self.item(ui, a);
                }
                ui.separator();
                for a in [MergeNodes, JoinNode, MoveOntoWay, Disconnect, Unglue] {
                    self.item(ui, a);
                }
                ui.separator();
                soon(ui, "Joindre les zones qui se chevauchent");
                for a in [CreateMultipolygon, UpdateMultipolygon] {
                    self.item(ui, a);
                }
                ui.separator();
                self.item(ui, Validate);
            });
            ui.menu_button("Plus d'outils", |ui| {
                for a in [AddIntersections, SplitObject] {
                    self.item(ui, a);
                }
                soon(ui, "Aligner les nœuds de la way");
                for a in [Symmetry, SplitAdjacent] {
                    self.item(ui, a);
                }
                soon(ui, "Dégluer la relation");
                ui.separator();
                self.item(ui, ReplaceGeometry);
                soon(ui, "Remplacer l'appartenance");
                for a in [ExtractNode, PastePrevTags, AddSource] {
                    self.item(ui, a);
                }
                soon(ui, "Coller les relations");
                for a in [LatLonTool, CircleArc] {
                    self.item(ui, a);
                }
                ui.separator();
                self.item(ui, DrawBuildings);
                soon(ui, "Modes de dessin des bâtiments");
                for a in [Terrace, ReverseTerrace] {
                    self.item(ui, a);
                }
            });
            ui.menu_button("Données", |ui| {
                match self.net.user.clone() {
                    Some(u) => {
                        ui.weak(format!("Connecté : {u} ({})", self.net.server.name));
                        self.item(ui, Logout);
                    }
                    None => self.item(ui, Login),
                }
                ui.separator();
                for a in [Download, DownloadNew, Upload] {
                    self.item(ui, a);
                }
            });
            ui.menu_button("Sélection", |ui| {
                for a in [SelectAll, SelectNone] {
                    self.item(ui, a);
                }
            });
            ui.menu_button("Préréglages", |ui| {
                self.item(ui, PresetSearch);
                ui.separator();
                let menu = self.presets.menu.clone();
                self.preset_menu(ui, &menu);
            });
            ui.menu_button("Imagerie", |ui| self.imagery_menu(ui));
            ui.menu_button("Fenêtres", |ui| self.panels.toggles(ui));
            ui.menu_button("Aide", |ui| self.item(ui, Shortcuts));
        });
    }

    /// Shows the background, or hides it; the first time, Esri World Imagery.
    pub fn toggle_imagery(&mut self) {
        match self.imagery.active {
            Some(_) => self.imagery.visible = !self.imagery.visible,
            None => {
                self.imagery.active = self.imagery.sources.iter().position(|s| s.id == "esri");
                self.imagery.visible = true;
            }
        }
    }

    fn imagery_menu(&mut self, ui: &mut Ui) {
        let im = &mut self.imagery;
        if ui.add(Button::selectable(im.active.is_none(), "Aucune")).clicked() {
            im.active = None;
            ui.close();
        }
        for i in 0..im.sources.len() {
            if ui.add(Button::selectable(im.active == Some(i), &im.sources[i].name)).clicked() {
                im.active = Some(i);
                im.visible = true;
                ui.close();
            }
        }
        ui.separator();
        ui.add_enabled_ui(im.active.is_some(), |ui| {
            ui.checkbox(&mut im.visible, "Afficher");
            ui.horizontal(|ui| {
                ui.label("Opacité");
                let mut pct = (im.opacity * 100.0).round();
                if ui.add(egui::Slider::new(&mut pct, 10.0..=100.0).suffix(" %").step_by(5.0)).changed() {
                    im.opacity = pct / 100.0;
                }
            });
            if ui.button("Décalage de l'imagerie…").clicked() {
                self.offset_dialog = true;
                ui.close();
            }
        });
        ui.separator();
        if ui.button("Ajouter une source XYZ…").clicked() {
            self.custom_source = Some((String::new(), String::new(), "19".into()));
            ui.close();
        }
    }

    fn imagery_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as d, Head, Kind};
        if self.offset_dialog {
            let mut open = true;
            match self.imagery.active.and_then(|i| self.imagery.sources.get(i)).map(|s| (s.id.clone(), s.name.clone())) {
                Some((id, name)) => {
                    d::window(ctx, "Décalage de l'imagerie", 300.0, Head::new("Décalage de l'imagerie"), &mut open, |ui| {
                        let o = self.imagery.offsets.entry(id).or_insert([0.0, 0.0]);
                        d::body(ui, |ui| {
                            d::hint(ui, format!("{name}, en mètres"));
                            egui::Grid::new("offset").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                                for (label, v) in ["Est", "Nord"].into_iter().zip(o.iter_mut()) {
                                    d::label(ui, label);
                                    ui.add_sized([96.0, 22.0], egui::DragValue::new(v).speed(0.05).max_decimals(2).suffix(" m").custom_formatter(|x, _| format!("{x:.2}").replace('.', ",").replace('-', "−")));
                                    ui.end_row();
                                }
                            });
                            d::hint(ui, "Glisser sur une valeur pour l'ajuster, double-clic pour la saisir.");
                        });
                        d::footer(ui, |ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                if d::button(ui, "Remettre à zéro", Kind::Plain, true).clicked() {
                                    *o = [0.0, 0.0];
                                }
                            });
                        });
                    });
                }
                None => open = false,
            }
            self.offset_dialog = open;
        }
        if let Some((name, url, zoom)) = &mut self.custom_source {
            let (mut add, mut close) = (false, false);
            let (_, x) = d::modal(ctx, "custom_source", 400.0, Head::new("Ajouter une source de tuiles"), |ui| {
                let ok = d::body(ui, |ui| {
                    d::label(ui, "Nom");
                    ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
                    ui.add_space(4.0);
                    d::label(ui, "Adresse des tuiles");
                    ui.add(egui::TextEdit::singleline(url).font(egui::TextStyle::Monospace).hint_text("https://exemple.org/{z}/{x}/{y}.png").desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        d::hint(ui, "Variables :");
                        ui.label(RichText::new("{z} {x} {y}").monospace().color(d::HINT));
                        d::hint(ui, ",");
                        ui.label(RichText::new("{-y}").monospace().color(d::HINT));
                        d::hint(ui, "en TMS,");
                        ui.label(RichText::new("{switch:a,b,c}").monospace().color(d::HINT));
                    });
                    ui.add_space(4.0);
                    let z_ok = zoom.trim().parse::<u8>().is_ok_and(|z| z <= 24);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        d::label(ui, "Zoom maximum");
                        let r = ui.add(egui::TextEdit::singleline(zoom).desired_width(44.0));
                        if !z_ok {
                            d::mark_invalid(ui, &r);
                        }
                    });
                    ui.add_space(4.0);
                    d::hint(ui, "N'ajoutez que des sources dont la licence permet de cartographier pour OSM.");
                    !name.trim().is_empty() && url.starts_with("http") && url.contains("{z}") && url.contains("{x}") && (url.contains("{y}") || url.contains("{-y}")) && z_ok
                });
                d::footer(ui, |ui| {
                    close = d::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape));
                    add = d::button(ui, "Ajouter", Kind::Primary, ok).clicked();
                });
            });
            if add {
                let i = self.imagery.add_custom(name.trim(), url.trim(), zoom.trim().parse().unwrap_or(19));
                self.imagery.active = Some(i);
                self.imagery.visible = true;
            }
            if add || close || x {
                self.custom_source = None;
            }
        }
    }

    fn preset_menu(&mut self, ui: &mut Ui, menu: &[presets::Menu]) {
        for m in menu {
            match m {
                presets::Menu::Group(name, kids) => {
                    ui.menu_button(name, |ui| self.preset_menu(ui, kids));
                }
                presets::Menu::Item(i) => {
                    // room on the left for the preview of what the preset makes
                    let r = ui.button(format!("       {}", self.presets.items[*i].name));
                    crate::preview::paint(ui.painter(), egui::Rect::from_center_size(r.rect.left_center() + egui::vec2(15.0, 0.0), egui::vec2(16.0, 16.0)), &self.presets.items[*i]);
                    if r.clicked() {
                        self.apply_preset(*i);
                        ui.close();
                    }
                }
                presets::Menu::Separator => {
                    ui.separator();
                }
            }
        }
    }

    fn enabled(&self, a: Action) -> bool {
        match a {
            Action::Undo => self.layer().is_some_and(|l| !l.ds.undo_stack.is_empty()),
            Action::Redo => self.layer().is_some_and(|l| !l.ds.redo_stack.is_empty()),
            Action::Save => self.layer().is_some(),
            _ => true,
        }
    }

    /// Icon button that queues an action; the tooltip gives its name and shortcut.
    fn tool(&mut self, ui: &mut Ui, src: egui::ImageSource<'static>, a: Action, pressed: bool) {
        let tip = format!("{}  {}", a.label(), self.km.text(ui.ctx(), a));
        if crate::icons::button(ui, 28.0, src, tip.trim_end(), self.enabled(a), pressed).clicked() {
            self.pending.push(a);
        }
    }

    /// Toolbar groups as in the mock-up; tools that do not exist yet are shown disabled.
    fn toolbar(&mut self, ui: &mut Ui) {
        use crate::icons::icon;
        use Action::*;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            let sep = |ui: &mut Ui| {
                ui.add_space(6.0);
                let x = ui.cursor().left();
                let y = ui.max_rect().center().y;
                ui.painter().vline(x, (y - 14.0)..=(y + 14.0), egui::Stroke::new(1.0_f32, crate::theme::GROUP_SEP));
                ui.add_space(7.0);
            };
            for (src, a) in [(icon!("open"), Open), (icon!("save"), Save), (icon!("download"), Download), (icon!("upload"), Upload)] {
                self.tool(ui, src, a, false);
            }
            sep(ui);
            for (src, a) in [(icon!("undo"), Undo), (icon!("redo"), Redo)] {
                self.tool(ui, src, a, false);
            }
            sep(ui);
            for (src, a) in [(icon!("zoom-in"), ZoomIn), (icon!("zoom-fit"), ZoomSelection)] {
                self.tool(ui, src, a, false);
            }
            sep(ui);
            for (src, a) in [(icon!("combine-ways"), Combine), (icon!("split-way"), Split), (icon!("orthogonalize"), Orthogonalize), (icon!("circularize"), Circle)] {
                self.tool(ui, src, a, false);
            }
            sep(ui);
            self.tool(ui, icon!("search"), Palette, false);
            for (src, tip) in [(icon!("filter"), "Filtres (à venir)"), (icon!("relation"), "Éditeur de relations (à venir)")] {
                crate::icons::button(ui, 28.0, src, tip, false, false);
            }
            let shown = self.imagery.active_source().is_some();
            if crate::icons::button(ui, 28.0, icon!("imagery"), "Afficher / masquer l'imagerie", true, shown).clicked() {
                self.toggle_imagery();
            }
            crate::icons::button(ui, 28.0, icon!("validate"), "Valider (étape 7)", false, false);
        });
    }

    fn mode_palette(&mut self, ui: &mut Ui) {
        use crate::icons::icon;
        use Action::*;
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(4.0);
            self.tool(ui, icon!("select"), ModeSelect, self.mode == Mode::Select);
            crate::icons::button(ui, 28.0, icon!("lasso"), "Lasso (à venir)", false, false);
            self.tool(ui, icon!("draw-way"), ModeDraw, self.mode == Mode::Draw);
            self.tool(ui, icon!("zoom-in"), ModeZoom, self.mode == Mode::Zoom);
            self.tool(ui, icon!("draw-building"), DrawBuildings, self.mode == Mode::Building);
            self.tool(ui, icon!("delete"), Delete, false);
            crate::icons::button(ui, 28.0, icon!("measure"), "Mesurer (à venir)", false, false);
            self.tool(ui, icon!("split-way"), Split, false);
            self.tool(ui, icon!("orthogonalize"), Orthogonalize, false);
            self.tool(ui, icon!("circularize"), Circle, false);
        });
    }

    /// Fixed cells like JOSM's status bar, so nothing jumps when the pointer leaves the map.
    fn status(&mut self, ui: &mut Ui) {
        use crate::theme as t;
        let font = egui::FontId::proportional(11.0);
        let h = ui.available_height();
        let mut x = ui.max_rect().left();
        let y = ui.max_rect().y_range();
        let mut cell = |ui: &mut Ui, w: f32, text: &str, color: egui::Color32, line: bool| {
            let r = egui::Rect::from_x_y_ranges(x..=x + w, y);
            ui.painter().with_clip_rect(r.shrink2(egui::vec2(10.0, 0.0))).text(r.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, text, font.clone(), color);
            if line {
                ui.painter().vline(r.right() - 0.5, y.clone(), egui::Stroke::new(1.0_f32, t::BORDER));
            }
            x += w;
        };
        let (lat, lon) = match self.map.mouse.map(osm::to_latlon) {
            Some((a, b)) => (format!("lat {}", fr_coord(a)), format!("lon {}", fr_coord(b))),
            None => ("lat —".into(), "lon —".into()),
        };
        cell(ui, 104.0, &lat, t::STATUS_TEXT, true);
        cell(ui, 104.0, &lon, t::STATUS_TEXT, true);
        let cap = self.map.heading.map(|h| format!("cap {h:.0}°")).unwrap_or_else(|| "cap —".into());
        cell(ui, 64.0, &cap, t::STATUS_TEXT, true);
        let dist = self.map.measure.clone().unwrap_or_else(|| "dist. —".into());
        cell(ui, 132.0, &dist, t::STATUS_TEXT, true);
        let name = match (self.map.hover, self.layer()) {
            (Some(p), Some(l)) => l.ds.tag(p, "name").map(str::to_string).unwrap_or_else(|| self.map.hover_text.clone().unwrap_or_default()),
            _ => String::new(),
        };
        cell(ui, 190.0, &name, t::MENU_TEXT, true);
        let busy = !self.loading.is_empty() || self.net.busy.is_some();
        let (text, color) = if let Some(b) = &self.net.busy {
            (b.clone(), t::TEXT)
        } else if !self.loading.is_empty() {
            (format!("Chargement de {}…", self.loading.join(", ")), t::TEXT)
        } else if let Some((m, err)) = &self.msg {
            (m.clone(), if *err { t::ERROR } else { t::MENU_TEXT })
        } else {
            (self.mode.help().to_string(), t::STATUS_TEXT)
        };
        if busy {
            ui.put(egui::Rect::from_center_size(egui::pos2(x + 14.0, ui.max_rect().center().y), egui::vec2(12.0, 12.0)), egui::Spinner::new().size(12.0));
            x += 18.0;
        }
        let rest = ui.max_rect().right() - x;
        let galley = ui.painter().layout_job(egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(rest - 20.0),
            ..egui::text::LayoutJob::simple_singleline(text.clone(), font, color)
        });
        let r = egui::Rect::from_x_y_ranges(x..=ui.max_rect().right(), y);
        ui.painter().galley(egui::pos2(x + 10.0, r.center().y - galley.size().y / 2.0), galley, color);
        ui.interact(r, ui.id().with("status_msg"), egui::Sense::hover()).on_hover_text(text);
        let _ = h;
    }

    fn palette_ui(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.palette else { return };
        let q = p.query.to_lowercase();
        let mut hits: Vec<(String, String, Option<Action>, Option<usize>)> = ALL
            .iter()
            .filter(|a| a.label().to_lowercase().contains(&q))
            .map(|&a| (a.label().to_string(), self.km.text(ctx, a), Some(a), None))
            .collect();
        if q.len() >= 2 {
            hits.extend(self.presets.search(&q, None).into_iter().take(30).map(|i| (self.presets.items[i].name.clone(), crate::panels::group_path(&self.presets.items[i].group), None, Some(i))));
        }
        let mut run: Option<(Option<Action>, Option<usize>)> = None;
        let mut close = false;
        let p = self.palette.as_mut().unwrap();
        let presets = &self.presets;
        search_window(ctx, "Palette de commandes", &mut p.query, "Action ou preset…", |ui| {
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                p.pick = (p.pick + 1).min(hits.len().saturating_sub(1));
            }
            if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
                p.pick = p.pick.saturating_sub(1);
            }
            p.pick = p.pick.min(hits.len().saturating_sub(1));
            for (i, h) in hits.iter().enumerate() {
                let row = match (h.2, h.3) {
                    (Some(a), _) => Row::Action(action_icon(a)),
                    (_, Some(k)) => Row::Preset(&presets.items[k]),
                    _ => Row::Action(None),
                };
                if list_row(ui, i == p.pick, &h.0, &h.1, row).clicked() {
                    run = Some((h.2, h.3));
                }
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                if let Some(h) = hits.get(p.pick) {
                    run = Some((h.2, h.3));
                }
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if run.is_some() || close {
            self.palette = None;
        }
        match run {
            Some((Some(a), _)) => self.pending.push(a),
            Some((_, Some(i))) => self.apply_preset(i),
            _ => {}
        }
    }

    fn selection_target(&self) -> Option<presets::Target> {
        let l = self.layer()?;
        let p = *l.sel.first()?;
        Some(crate::panels::target(&l.ds, p))
    }

    fn preset_search_ui(&mut self, ctx: &egui::Context) {
        let Some(_) = &self.preset_search else { return };
        let t = self.selection_target();
        let q = self.preset_search.as_ref().unwrap().query.clone();
        let hits: Vec<usize> = if q.trim().is_empty() { Vec::new() } else { self.presets.search(&q, t).into_iter().take(60).collect() };
        let (mut apply, mut close) = (None, false);
        let p = self.preset_search.as_mut().unwrap();
        let presets = &self.presets;
        search_window(ctx, "Chercher un preset", &mut p.query, "Chercher un preset : nom, groupe ou clé=valeur", |ui| {
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                p.pick = (p.pick + 1).min(hits.len().saturating_sub(1));
            }
            if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
                p.pick = p.pick.saturating_sub(1);
            }
            for (k, &i) in hits.iter().enumerate() {
                let it = &presets.items[i];
                if list_row(ui, k == p.pick, &it.name, &crate::panels::group_path(&it.group), Row::Preset(it)).clicked() {
                    apply = Some(i);
                }
            }
            if hits.is_empty() && !q.trim().is_empty() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    crate::dialog::hint(ui, "Aucun preset");
                });
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                apply = hits.get(p.pick).copied();
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if let Some(i) = apply {
            self.preset_search = None;
            self.apply_preset(i);
        } else if close {
            self.preset_search = None;
        }
    }

    fn shortcuts_ui(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts {
            return;
        }
        let mut open = true;
        let km = &self.km;
        crate::dialog::window(ctx, "Raccourcis clavier", 380.0, crate::dialog::Head::new("Raccourcis clavier"), &mut open, |ui| {
            crate::dialog::body(ui, |ui| {
                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    let rows: Vec<[crate::dialog::Cell; 2]> = ALL
                        .iter()
                        .map(|&a| {
                            let keys: Vec<String> = km.binds.iter().filter(|b| b.1 == a).map(|b| ctx.format_shortcut(&b.0)).collect();
                            [crate::dialog::Cell::plain(a.label()), crate::dialog::Cell::mono(&keys.join(", "))]
                        })
                        .collect();
                    crate::dialog::table(ui, &[0.62, 0.38], None, &rows);
                });
                if let Some(p) = &km.path {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        crate::dialog::hint(ui, "Modifiables dans");
                        ui.label(RichText::new(p.display().to_string()).monospace().color(crate::dialog::HINT));
                        crate::dialog::hint(ui, "(ex. « Orthogonalize = Shift+Q »), relu au démarrage.");
                    });
                }
            });
        });
        self.show_shortcuts = open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as d, Head, Kind};
        if !self.recover.is_empty() {
            let mut choice = None;
            let n = self.recover.len();
            d::modal(ctx, "recover", 380.0, Head::new("Récupérer des données ?").no_close(), |ui| {
                d::body(ui, |ui| {
                    let what = if n == 1 { "1 calque non enregistré".to_string() } else { format!("{n} calques non enregistrés") };
                    ui.label(format!("La session précédente s'est arrêtée avec {what}. Une sauvegarde automatique existe."));
                    d::list_box(ui, |ui| {
                        for (i, p) in self.recover.iter().enumerate() {
                            let ago = std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|d| ago(d.as_secs())).unwrap_or_default();
                            d::row(ui, i == 0, None, &file_name(p), true, &ago);
                        }
                    });
                });
                d::footer(ui, |ui| {
                    if d::button(ui, "Restaurer", Kind::Primary, true).clicked() {
                        choice = Some(true);
                    }
                    d::spacer(ui, 80.0);
                    if d::button(ui, "Supprimer", Kind::Danger, true).on_hover_text("Efface ces sauvegardes : les modifications sont perdues").clicked() {
                        choice = Some(false);
                    }
                });
            });
            match choice {
                Some(true) => {
                    for p in std::mem::take(&mut self.recover) {
                        let uid = p.file_stem().map(|s| s.to_string_lossy().into_owned());
                        self.open(ctx, p, uid);
                    }
                }
                Some(false) => {
                    for p in std::mem::take(&mut self.recover) {
                        let _ = std::fs::remove_file(p);
                    }
                }
                None => {}
            }
        }
        if let Some(i) = self.close_dialog {
            let mut choice = None;
            let (_, x) = d::modal(ctx, "close_layer", 380.0, Head::new("Modifications non enregistrées"), |ui| {
                d::body(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (r, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                        crate::icons::paint(ui, crate::icons::icon!("warning"), r.center(), 24.0, crate::theme::WARN);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.label("Le calque ");
                            ui.label(RichText::new(&self.layers[i].name).color(d::STRONG));
                            ui.label(" a des modifications non enregistrées. Les enregistrer avant de le fermer ?");
                        });
                    });
                });
                d::footer(ui, |ui| {
                    if d::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(2);
                    }
                    if d::button(ui, "Enregistrer", Kind::Primary, true).clicked() {
                        choice = Some(0);
                    }
                    d::spacer(ui, 130.0);
                    if d::button(ui, "Ne pas enregistrer", Kind::Danger, true).clicked() {
                        choice = Some(1);
                    }
                });
            });
            if x {
                choice = Some(2);
            }
            match choice {
                Some(0) => {
                    self.close_dialog = None;
                    if self.save_layer(i, false) {
                        self.close_layer(i);
                    }
                }
                Some(1) => {
                    self.close_dialog = None;
                    self.close_layer(i);
                }
                Some(_) => self.close_dialog = None,
                None => {}
            }
        }
        if self.quit_dialog {
            let mut choice = None;
            let (_, x) = d::modal(ctx, "quit", 420.0, Head::new("Quitter rosm ?"), |ui| {
                d::body(ui, |ui| {
                    ui.label("Ces calques ont des modifications non enregistrées :");
                    d::list_box(ui, |ui| {
                        for (k, l) in self.layers.iter().filter(|l| l.unsaved()).enumerate() {
                            let c = l.ds.changes();
                            let n = c.create + c.modify + c.delete;
                            let note = if n > 0 { format!("{n} à envoyer") } else { String::new() };
                            d::row(ui, k == 0, Some(crate::icons::icon!("layers")), &l.name, false, &note);
                        }
                    });
                });
                d::footer(ui, |ui| {
                    if d::button(ui, "Annuler", Kind::Plain, true).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(2);
                    }
                    if d::button(ui, "Tout enregistrer", Kind::Primary, true).clicked() {
                        choice = Some(0);
                    }
                    d::spacer(ui, 150.0);
                    if d::button(ui, "Quitter sans enregistrer", Kind::Danger, true).clicked() {
                        choice = Some(1);
                    }
                });
            });
            if x {
                choice = Some(2);
            }
            match choice {
                Some(0) => {
                    self.quit_dialog = false;
                    let todo: Vec<usize> = (0..self.layers.len()).filter(|&i| self.layers[i].unsaved()).collect();
                    let all = todo.into_iter().all(|i| self.save_layer(i, false));
                    if all {
                        self.quit(ctx);
                    }
                }
                Some(1) => {
                    self.quit_dialog = false;
                    self.quit(ctx);
                }
                Some(_) => self.quit_dialog = false,
                None => {}
            }
        }
    }

    fn quit(&mut self, ctx: &egui::Context) {
        for l in &self.layers {
            self.drop_autosave(l);
        }
        self.may_close = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Automation for checks: select, run actions, screenshot, quit.
    fn automation(&mut self) {
        if self.started || !self.loading.is_empty() {
            return;
        }
        self.started = true;
        if let (Some(sel), Some(l)) = (self.args.select.clone(), self.layer_mut()) {
            for t in sel.split(',') {
                let (k, id) = t.split_at(1);
                let kind = match k {
                    "n" => Kind::Node,
                    "w" => Kind::Way,
                    _ => Kind::Rel,
                };
                if let Some(p) = id.parse().ok().and_then(|id| l.ds.by_id(kind, id)) {
                    l.sel.push(p);
                }
            }
        }
        if let Some((lat, lon, z)) = self.args.view {
            self.view.center = osm::to_merc(lat, lon);
            self.view.step = z * crate::view::STEPS_PER_LEVEL;
        }
        if let Some(id) = self.args.imagery.clone() {
            self.imagery.active = self.imagery.sources.iter().position(|s| s.id == id);
            self.imagery.visible = true;
        }
        if self.args.no_data {
            self.layers.iter_mut().for_each(|l| l.visible = false);
        }
        for a in std::mem::take(&mut self.args.exec) {
            match ALL.iter().find(|x| x.id() == a) {
                Some(&a) => self.pending.push(a),
                None => self.error(format!("--exec : action inconnue {a}")),
            }
        }
    }

    fn print_state(&self) {
        let msg = self.msg.as_ref().map(|m| m.0.as_str()).unwrap_or("");
        match self.layer() {
            Some(l) => {
                let sel: Vec<String> = l.sel.iter().map(|&p| format!("{}{}", &p.kind().name()[..1], l.ds.meta(p).id)).collect();
                let undo: Vec<&str> = l.ds.undo_stack.iter().map(|c| c.name.as_str()).collect();
                let live = l.ds.live_prims().count();
                let c = l.ds.changes();
                println!(
                    "DUMP mode={:?} layers={} sel=[{}] undo={:?} live={live} changes={}/{}/{} user={:?} recover={} msg={msg:?}",
                    self.mode,
                    self.layers.len(),
                    sel.join(","),
                    undo,
                    c.create,
                    c.modify,
                    c.delete,
                    self.net.user,
                    self.recover.len()
                );
                for &p in l.sel.iter().take(3) {
                    println!("  {} {:?}", crate::map::describe(&l.ds, &self.presets, p), l.ds.tag_pairs(p));
                }
            }
            None => println!("DUMP no layer, recover={} msg={msg:?}", self.recover.len()),
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.args.screenshot.clone() else { return };
        if !self.started || !self.pending.is_empty() || self.script.as_ref().is_some_and(|s| !s.done()) {
            ctx.request_repaint();
            return;
        }
        let shot = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
        });
        if let Some(img) = shot {
            image::save_buffer(&path, img.as_raw(), img.size[0] as u32, img.size[1] as u32, image::ExtendedColorType::Rgba8).expect("png");
            self.may_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !self.shot_requested {
            self.shot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let t0 = std::time::Instant::now();
        let ctx = ui.ctx().clone();
        self.receive();
        self.net_receive();
        self.imagery.receive(&ctx);
        self.automation();
        if ctx.input(|i| i.viewport().close_requested()) && !self.may_close {
            if self.layers.iter().any(|l| l.unsaved()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.quit_dialog = true;
            } else {
                for l in &self.layers {
                    self.drop_autosave(l);
                }
            }
        }
        let modal = self.net.modal_open() || self.dl.is_some() || self.tool_dialog.is_some() || self.quit_dialog || self.close_dialog.is_some() || !self.recover.is_empty();
        if !modal && !ctx.egui_wants_keyboard_input() && self.palette.is_none() && self.preset_search.is_none() {
            if let Some(a) = self.km.pressed(&ctx) {
                self.pending.push(a);
            }
            if self.mode == Mode::Draw && ctx.input(|i| i.key_pressed(Key::Enter)) {
                self.map.finish_draw();
            }
        }
        if let Some(rs) = frame.wgpu_render_state() {
            for l in &mut self.layers {
                l.gpu.sync(&mut l.ds, &rs.device);
            }
        }
        let title = match self.layer() {
            Some(l) => format!("rosm — {}{}", l.name, if l.unsaved() { " *" } else { "" }),
            None => "rosm".to_string(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        use crate::theme as t;
        let bar = |fill, x: i8, y: i8| egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(x, y));
        egui::Panel::top("menu").exact_size(24.0).show_separator_line(false).frame(bar(t::BAR, 4, 1)).show_inside(ui, |ui| self.menus(ui));
        egui::Panel::top("toolbar").exact_size(36.0).frame(bar(t::BAR, 6, 0)).show_inside(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").exact_size(24.0).frame(bar(t::STATUS, 0, 0)).show_inside(ui, |ui| self.status(ui));
        egui::Panel::left("modes").resizable(false).exact_size(36.0).frame(bar(t::BAR, 0, 0)).show_inside(ui, |ui| self.mode_palette(ui));
        use crate::panels::Dock;
        if self.panels.any(Dock::Left) {
            egui::Panel::left("panels-left").resizable(true).default_size(320.0).size_range(220.0..=600.0).frame(bar(t::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::column(self, ui, Dock::Left));
        }
        if self.panels.any(Dock::Right) {
            egui::Panel::right("panels").resizable(true).default_size(320.0).size_range(220.0..=600.0).frame(bar(t::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::column(self, ui, Dock::Right));
        }
        if self.panels.any(Dock::Bottom) {
            egui::Panel::bottom("panels-bottom").resizable(true).default_size(280.0).size_range(120.0..=900.0).frame(bar(t::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::bottom_band(self, ui));
        }
        crate::panels::detached(self, &ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| crate::map::map_ui(self, ui, frame));
        crate::panels::drop_overlay(self, &ctx);
        self.palette_ui(&ctx);
        self.preset_search_ui(&ctx);
        self.shortcuts_ui(&ctx);
        self.dialogs(&ctx);
        self.net_dialogs(&ctx);
        for a in std::mem::take(&mut self.pending) {
            self.run(&ctx, a);
        }
        if let Some(rs) = frame.wgpu_render_state() {
            // apply this frame's edits before the next paint
            let mut rebuilt = 0;
            for l in &mut self.layers {
                rebuilt += l.gpu.sync(&mut l.ds, &rs.device);
            }
            if rebuilt > 0 {
                ctx.request_repaint();
            }
            self.perf = (t0.elapsed().as_secs_f32() * 1000.0, rebuilt);
        }
        self.autosave(&ctx);
        if std::mem::take(&mut self.dump) {
            self.print_state();
        }
        self.imagery_dialogs(&ctx);
        self.download_dialog(&ctx);
        self.tool_dialogs(&ctx);
        self.track_selection();
        self.imagery.end_frame();
        self.screenshot(&ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let (true, Some(s)) = (self.started, &mut self.script) {
            self.dump |= s.feed(raw);
            ctx.request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("view", format!("{},{},{}", self.view.center[0], self.view.center[1], self.view.step));
        self.panels.store(storage);
        self.imagery.store(storage);
        storage.set_string("theme", if crate::style::theme() == crate::style::Theme::Carto { "carto" } else { "josm" }.into());
    }
}


/// "43,599 792": six decimals, French comma, digits grouped by three.
fn fr_coord(x: f64) -> String {
    let s = format!("{x:.6}");
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    format!("{int},{} {}", &frac[..3], &frac[3..])
}
