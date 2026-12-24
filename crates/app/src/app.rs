//! Main window: JOSM layout (menus, toolbar, mode palette on the left, map, panel column on the right,
//! status bar), layers, actions, files, autosave and dialogs.

use crate::keymap::{Action, Keymap, ALL};
use crate::map::MapState;
use crate::panels::{Panels, TagsState};
use crate::render::{LayerGpu, Map2d};
use crate::view::View;
use crate::Args;
use egui::{Button, Key, RichText, Ui};
use i18n::tr;
use osm::{ops, DataSet, Edit, Kind, Primitive};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

#[cfg(test)]
pub(crate) mod test_app;

pub struct Layer {
    pub uid: String,
    pub name: String,
    pub path: Option<PathBuf>,
    pub dataset: DataSet,
    pub selection: Vec<Primitive>,
    pub gpu: LayerGpu,
    /// `dataset.version` at the last save to file / autosave.
    pub saved: u64,
    pub autosaved: u64,
    pub visible: bool,
    /// Names of the imagery shown while this layer was edited since its last upload (the changeset's source).
    pub imagery_used: Vec<String>,
    /// `dataset.version` when `imagery_used` was last updated.
    pub imagery_checked_version: u64,
    /// `dataset.version` when `tie_new_layers` last looked for edits.
    pub(crate) server_checked_version: u64,
}

impl Layer {
    pub fn unsaved(&self) -> bool {
        self.dataset.version != self.saved
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Select,
    Draw,
    Zoom,
    Building,
    Extrude,
    /// Draw mode whose closed ways become building:part=yes.
    BuildingPart,
    /// Select mode whose area selection is a hand-drawn region (JOSM's Lasso Mode).
    Lasso,
    /// The measurement plugin's mode: clicks lay a path to measure.
    Measure,
    /// JOSM's Improve Way Accuracy: pick a way, then move, add (segment middles) or Ctrl+click to delete its nodes.
    ImproveWay,
}

impl Mode {
    pub fn help(self) -> &'static str {
        match self {
            Mode::Select | Mode::Lasso => tr!("Drag to move; Shift to add to the selection (Ctrl to toggle); Ctrl+Shift to rotate; Ctrl+Alt to scale; click again or Alt+click to cycle through stacked objects; drag on empty space to select an area"),
            Mode::Draw => tr!("Click to place a node; click the last node, Enter or Esc to finish; click the first node to close"),
            Mode::BuildingPart => tr!("Click to place a node; click the first node to close the building part; Esc to cancel"),
            Mode::Zoom => tr!("Drag a rectangle to zoom; click to zoom in, right-click to zoom out"),
            Mode::Building => tr!("Click a corner, click the other end of the front, then click for the depth; Esc to cancel"),
            Mode::Extrude => tr!("Drag a way segment to extrude it into a rectangle; Ctrl+drag to move the segment"),
            Mode::Measure => tr!("Click to add a point to the measurement path; right-click removes the last one"),
            Mode::ImproveWay => tr!("Click a way; then drag its nodes or the + of a segment, Ctrl+click a node to delete it"),
        }
    }
}

/// A file read on a background thread, sent back to the UI thread.
struct LoadedFile {
    /// File name, as pushed to `App::loading_files`.
    file_name: String,
    /// Where "Save" writes it back: `None` for recovered autosaves and formats other than plain .osm.
    save_path: Option<PathBuf>,
    /// Uid of the recovered layer, so that its autosave file keeps the same name.
    recovered_uid: Option<String>,
    /// The file that was read.
    path: PathBuf,
    result: Result<Loaded, String>,
}

enum Loaded {
    Data(DataSet),
    Gpx(crate::gpx::GpxLayer),
}

/// key=value (or key<Tab>value) lines of clipboard text.
fn clipboard_tags(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.split_once('=').or_else(|| line.split_once('\t')))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .filter(|(key, _)| !key.is_empty() && !key.contains(' '))
        .collect()
}

pub struct Clip {
    /// Position and tags of each copied node.
    nodes: Vec<([f64; 2], Vec<(String, String)>)>,
    /// Node indices into `nodes` and tags of each copied way.
    ways: Vec<(Vec<usize>, Vec<(String, String)>)>,
    center: [f64; 2],
    /// The tag text put on the system clipboard with the objects: other text there means tags were copied since.
    text: String,
    /// The copied objects themselves, for Paste Relations.
    pub(crate) copied: Vec<(osm::Kind, i64)>,
    /// Whose numbers those of `copied` are.
    pub(crate) server: Option<osm::ServerMark>,
}

/// Full-width list row: label, and a weak note aligned right.
enum Row<'a> {
    Action(Option<egui::ImageSource<'static>>),
    Preset(&'a presets::Item),
}

/// One 24 px row of the command palette or preset search: icon, name, group or shortcut on the right.
fn list_row(ui: &mut Ui, selected: bool, label: &str, note: &str, row: Row) -> egui::Response {
    use crate::theme;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
    let background = if selected { theme::SEL_BG } else if response.hovered() { theme::HOVER } else { egui::Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 0.0, background);
    let icon_rect = egui::Rect::from_center_size(rect.left_center() + egui::vec2(15.0, 0.0), egui::vec2(14.0, 14.0));
    let note_is_shortcut = match row {
        Row::Preset(item) => {
            crate::preview::paint(ui.painter(), icon_rect.expand(1.0), item);
            false
        }
        Row::Action(icon_source) => {
            if let Some(icon_source) = icon_source {
                crate::icons::paint(ui, icon_source, icon_rect.center(), 14.0, if selected { theme::SEL_ICON } else { theme::STATUS_TEXT });
            }
            true
        }
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    ui.painter().text(rect.left_center() + egui::vec2(30.0, 0.0), egui::Align2::LEFT_CENTER, label, font.clone(), if selected { theme::SEL_TEXT } else { theme::TEXT });
    let note_font = if note_is_shortcut { egui::FontId::monospace(11.5) } else { font };
    ui.painter().text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, note, note_font, if selected { theme::SEL_NOTE } else { crate::dialog::HINT });
    if selected {
        response.scroll_to_me(None);
    }
    response
}

/// Icon of an action, in the menus and the command palette; the same one as in the toolbar and mode palette.
fn action_icon(action: Action) -> Option<egui::ImageSource<'static>> {
    use crate::icons::icon;
    use Action::*;
    Some(match action {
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
        Circle | FitCircle => icon!("circularize"),
        ModeSelect => icon!("select"),
        ModeDraw => icon!("draw-way"),
        DrawBuildings => icon!("draw-building"),
        DrawBuildingPart => icon!("draw-building-part"),
        ModeExtrude => icon!("extrude"),
        ModeLasso => icon!("lasso"),
        ModeMeasure => icon!("measure"),
        ModeImproveWay => icon!("improve-way"),
        Filters => icon!("filter"),
        Search => icon!("search"),
        Preferences => icon!("preferences"),
        Delete => icon!("delete"),
        Validate => icon!("validate"),
        NewLayer => icon!("new-layer"),
        Copy => icon!("copy"),
        Paste => icon!("paste"),
        PasteTags => icon!("paste-tags"),
        SelectAll => icon!("select-all"),
        SelectNone => icon!("deselect"),
        ZoomOut => icon!("zoom-out"),
        Wireframe => icon!("wireframe"),
        Reverse => icon!("reverse-way"),
        Simplify => icon!("simplify"),
        MergeNodes => icon!("merge-nodes"),
        JoinNode => icon!("join-node-to-way"),
        Unglue => icon!("unglue"),
        Disconnect => icon!("detach"),
        AlignLine => icon!("align-line"),
        Distribute => icon!("distribute"),
        Mirror => icon!("mirror"),
        CreateMultipolygon => icon!("multipolygon"),
        AddNode => icon!("add-node"),
        MoveNode => icon!("move"),
        ExtractNode => icon!("extract-node"),
        DownloadNew => icon!("download-area"),
        UpdateData => icon!("refresh"),
        History => icon!("history"),
        DownloadGps => icon!("gpx-track"),
        NewNote => icon!("note"),
        Login | Logout => icon!("user"),
        Shortcuts => icon!("keyboard"),
        _ => return None,
    })
}

/// First cell of a menu line: the icon, or the same width left blank so that the names line up.
fn menu_icon(icon: Option<egui::ImageSource<'static>>) -> egui::Atom<'static> {
    use egui::AtomExt as _;
    let size = egui::Vec2::splat(14.0);
    match icon {
        Some(icon) => egui::Image::new(icon).tint(crate::theme::ICON).atom_size(size),
        None => egui::Atom::default().atom_size(size),
    }
}

/// "12 min ago", "3 h ago", "2 d ago".
fn time_ago(seconds: u64) -> String {
    match seconds {
        s if s < 3600 => tr!("{minutes} min ago", minutes = s / 60),
        s if s < 86400 => tr!("{hours} h ago", hours = s / 3600),
        s => tr!("{days} d ago", days = s / 86400),
    }
}

/// Command palette and preset search frame: a search line over a list, no title strip.
fn search_window(ctx: &egui::Context, window_id: &str, query: &mut String, hint: &str, list: impl FnOnce(&mut Ui)) {
    egui::Window::new(window_id).title_bar(false).resizable(false).collapsible(false).frame(crate::dialog::frame()).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 22.0), egui::Sense::hover());
                crate::icons::paint(ui, crate::icons::icon!("search"), icon_rect.center(), 16.0, crate::theme::WEAK);
                ui.add(egui::TextEdit::singleline(query).hint_text(hint).frame(egui::Frame::NONE).font(egui::FontId::proportional(13.0)).desired_width(f32::INFINITY)).request_focus();
            });
        });
        let search_line_rect = ui.min_rect();
        ui.painter().hline(search_line_rect.x_range(), search_line_rect.bottom() - 0.5, egui::Stroke::new(1.0_f32, crate::dialog::BOX_LINE));
        egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 4)).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(12.0 * 24.0).show(ui, list);
        });
    });
}

#[derive(Default)]
pub struct PaletteState {
    query: String,
    selected_index: usize,
}

/// What the custom imagery source dialog is editing.
struct CustomSourceForm {
    name: String,
    url: String,
    max_zoom: String,
}

pub struct App {
    pub layers: Vec<Layer>,
    pub active: Option<usize>,
    /// GPX files, shown under the data.
    pub gpx_layers: Vec<crate::gpx::GpxLayer>,
    pub notes: crate::notes::Notes,
    pub view: View,
    pub mode: Mode,
    pub map2d: Option<Map2d>,
    pub render_state: Option<egui_wgpu::RenderState>,
    pub view3d: crate::view3d::View3d,
    pub editor3d: crate::building3d::Editor,
    /// The 3D building edit mode, while it is on.
    pub edit3d: Option<crate::edit3d::Session>,
    pub keymap: Keymap,
    pub presets: presets::Presets,
    pub panels: Panels,
    pub map: MapState,
    pub tags: TagsState,
    pub pending: Vec<Action>,
    /// Status bar message and whether it is an error.
    status_message: Option<(String, bool)>,
    /// Names of the files being read on background threads.
    pub(crate) loading_files: Vec<String>,
    loaded_sender: Sender<LoadedFile>,
    loaded_receiver: Receiver<LoadedFile>,
    command_palette: Option<PaletteState>,
    pub preset_search: Option<PaletteState>,
    show_shortcuts: bool,
    pub(crate) clipboard: Option<Clip>,
    autosave_dir: Option<PathBuf>,
    pub(crate) last_autosave: f64,
    /// Autosave files left by a previous session, offered for recovery at start.
    pub(crate) autosaves_to_recover: Vec<PathBuf>,
    /// Held while the app runs (see `new`); dropping it releases the lock.
    _instance_lock: Option<std::fs::File>,
    quit_dialog_open: bool,
    /// Layer whose "unsaved changes" dialog is open.
    close_layer_dialog: Option<usize>,
    /// The user confirmed quitting: the next close request is not intercepted.
    close_confirmed: bool,
    args: Args,
    automation_started: bool,
    screenshot_requested: bool,
    uid_counter: u64,
    script: Option<crate::script::Script>,
    dump_requested: bool,
    pub show_perf: bool,
    pub imagery: crate::imagery::Imagery,
    pub download_dialog_state: Option<crate::download::DownloadDialog>,
    pub download_object_state: Option<crate::download::DownloadObjectDialog>,
    pub tool_dialog: Option<crate::tools_ui::ToolDialog>,
    pub relation_editor: Option<crate::relations::RelationEditor>,
    pub history: Option<crate::net::HistoryWindow>,
    /// Validation issues the user chose to ignore (`Issue::ignore_key`), kept between sessions.
    pub ignored_issues: Vec<String>,
    pub filters: Vec<crate::filters::Filter>,
    /// Filters that did not parse, by index, with the error.
    pub filter_errors: Vec<(usize, String)>,
    /// Level shown by the level filter; None: every level.
    pub level_filter: Option<String>,
    /// Names of the presets pinned to the toolbar.
    pub favourite_presets: Vec<String>,
    /// Levels of the active layer for the level filter: layer uid, data version, levels.
    pub levels_cache: Option<(String, u64, Vec<String>)>,
    pub symbol_cache: crate::labels::SymbolCache,
    /// How far the shown imagery shifts roofs from their base, once calibrated; saved with the settings.
    pub lean: Option<crate::lean::Lean>,
    /// The two clicks of a roof lean measure, while they are being made.
    pub lean_pick: Option<crate::lean::Picking>,
    /// Colour key (building:colour, roof:colour) the next map click takes from the imagery.
    pub colour_pick: Option<&'static str>,
    /// Last Ctrl+F query, offered again.
    pub last_search: String,
    pub preferences_open: bool,
    pub preferences_section: crate::preferences::Section,
    pub remote: crate::remote::Remote,
    /// Preference, saved with the settings.
    pub remote_control_enabled: bool,
    pub validation: Option<crate::validation::Results>,
    /// Current and previous non-empty selections (layer uid, objects), for "paste tags from previous selection".
    pub sel_now: Option<(String, Vec<Primitive>)>,
    pub sel_prev: Option<(String, Vec<Primitive>)>,
    imagery_offset_dialog_open: bool,
    custom_source_form: Option<CustomSourceForm>,
    pub imagery_index: crate::imagery_sources::ImageryIndex,
    pub wmts_form: Option<crate::imagery_sources::WmtsForm>,
    /// Language saved in the settings, applied at the next start.
    pub(crate) language_at_next_start: i18n::Language,
    /// OSM server saved in the settings: the one rosm starts with.
    pub(crate) server_choice: crate::connection::ServerChoice,
    /// The same, unless another one was accepted for this run or the saved one cannot be read (then openstreetmap.org).
    /// ROSM_SERVER wins over both.
    pub(crate) choice_in_use: crate::connection::ServerChoice,
    pub(crate) server_form: Option<crate::connection::ServerForm>,
    pub(crate) connection_request: Option<crate::connection::ConnectionRequest>,
    /// Download dialog bookmarks: name, [min lon, min lat, max lon, max lat].
    pub(crate) download_bookmarks: Vec<(String, [f64; 4])>,
    /// Points of the measurement path (Mercator metres), kept across modes until reset, as the plugin's layer.
    pub measurement_path: Vec<[f64; 2]>,
    /// Draw Buildings makes circles (two clicks: a diameter) instead of rectangles, as buildings_tools.
    pub building_circle: bool,
    pub net: crate::net::Net,
    /// Last frame: (CPU time of our update in ms, tiles rebuilt).
    pub perf: (f32, usize),
    /// Window title last sent to the system.
    window_title: String,
    /// The start-up splash, while it is shown.
    pub(crate) splash: Option<crate::splash::Splash>,
    /// "Show at startup", saved with the settings.
    pub(crate) splash_at_start: bool,
    /// Newest first, saved with the settings.
    pub(crate) recent_files: Vec<crate::splash::RecentFile>,
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string())
}

/// Writes through a temporary file, so a crash mid-write never leaves a truncated file.
fn write_atomic(path: &Path, data: &str) -> std::io::Result<()> {
    let temporary_path = path.with_extension("osm.tmp");
    let mut file = std::fs::File::create(&temporary_path)?;
    std::io::Write::write_all(&mut file, data.as_bytes())?;
    // on disk before the rename: a power cut must not leave an empty file in place of the good one
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temporary_path, path)
}

impl App {
    pub fn new(cc: &eframe::CreationContext, args: Args) -> Self {
        // before any UI text is produced; a `--lang` flag already set it in main, and the first call wins.
        // Screenshot runs ignore the saved language so automated checks stay in English.
        let saved_language = cc
            .storage
            .filter(|_| args.screenshot.is_none())
            .and_then(|storage| storage.get_string("language"))
            .and_then(|code| i18n::Language::from_code(&code));
        if let Some(language) = saved_language {
            i18n::set_language(language);
        }
        crate::theme::apply(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let map2d = cc.wgpu_render_state.as_ref().map(Map2d::new);
        let presets = presets::Presets::parse(include_str!("../../../data/defaultpresets.xml")).unwrap_or_else(|e| {
            log::error!("presets: {e}");
            Default::default()
        });
        let saved_server = cc.storage.filter(|_| args.screenshot.is_none()).and_then(|storage| storage.get_string("osm_server"));
        let server_choice = crate::connection::ServerChoice::from_setting(&saved_server.unwrap_or_default(), api::token::load);
        let unusable_server = server_choice.server().err();
        let choice_in_use = if unusable_server.is_some() { Default::default() } else { server_choice.clone() };
        let net = crate::net::Net::new(&cc.egui_ctx, args.screenshot.is_some() || args.script.is_some(), &choice_in_use);
        let (loaded_sender, loaded_receiver) = channel();
        // screenshot runs leave no layer of theirs for the user to recover
        let autosave_dir = dirs::data_dir().filter(|_| args.screenshot.is_none()).map(|data_dir| data_dir.join("rosm").join("autosave"));
        // the first instance holds this lock for its whole life; a second one must not offer (and delete)
        // the autosaves of the first, which may still be running
        let instance_lock = dirs::data_dir().and_then(|data_dir| {
            std::fs::create_dir_all(data_dir.join("rosm")).ok()?;
            std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(data_dir.join("rosm").join("instance.lock")).ok()
        });
        let is_only_instance = instance_lock.as_ref().is_none_or(|lock_file| lock_file.try_lock().is_ok());
        let autosaves_to_recover: Vec<PathBuf> = autosave_dir
            .as_ref()
            .filter(|_| is_only_instance)
            .and_then(|dir| std::fs::read_dir(dir).ok())
            .map(|entries| entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|extension| extension == "osm")).collect())
            .unwrap_or_default();
        let mut app = App {
            layers: Vec::new(),
            active: None,
            gpx_layers: Vec::new(),
            notes: Default::default(),
            view: View::default(),
            mode: Mode::Select,
            map2d,
            render_state: cc.wgpu_render_state.clone(),
            view3d: Default::default(),
            editor3d: Default::default(),
            edit3d: None,
            keymap: Keymap::load(),
            presets,
            panels: Panels::default(),
            map: MapState::default(),
            tags: TagsState::default(),
            pending: Vec::new(),
            status_message: None,
            loading_files: Vec::new(),
            loaded_sender,
            loaded_receiver,
            command_palette: None,
            preset_search: None,
            show_shortcuts: false,
            clipboard: None,
            autosave_dir,
            last_autosave: 0.0,
            autosaves_to_recover: if args.screenshot.is_some() { Vec::new() } else { autosaves_to_recover },
            _instance_lock: instance_lock,
            quit_dialog_open: false,
            close_layer_dialog: None,
            close_confirmed: false,
            args,
            automation_started: false,
            screenshot_requested: false,
            uid_counter: 0,
            script: None,
            dump_requested: false,
            show_perf: false,
            imagery: Default::default(),
            download_dialog_state: None,
            download_object_state: None,
            tool_dialog: None,
            relation_editor: None,
            history: None,
            ignored_issues: Vec::new(),
            filters: Vec::new(),
            filter_errors: Vec::new(),
            level_filter: None,
            favourite_presets: Vec::new(),
            levels_cache: None,
            symbol_cache: Default::default(),
            lean: None,
            lean_pick: None,
            colour_pick: None,
            imagery_index: Default::default(),
            wmts_form: None,
            last_search: String::new(),
            preferences_open: false,
            preferences_section: Default::default(),
            remote: crate::remote::Remote::new(),
            remote_control_enabled: false,
            validation: None,
            sel_now: None,
            sel_prev: None,
            imagery_offset_dialog_open: false,
            custom_source_form: None,
            language_at_next_start: saved_language.unwrap_or_else(i18n::language),
            server_choice,
            choice_in_use,
            server_form: None,
            connection_request: None,
            download_bookmarks: Vec::new(),
            building_circle: false,
            measurement_path: Vec::new(),
            net,
            perf: (0.0, 0),
            window_title: String::new(),
            splash: None,
            splash_at_start: true,
            recent_files: Vec::new(),
        };
        if let Some(script_source) = app.args.script.take() {
            match crate::script::Script::parse(&script_source) {
                Ok(script) => app.script = Some(script),
                Err(e) => {
                    eprintln!("--script: {e}");
                    std::process::exit(2);
                }
            }
        }
        if app.args.screenshot.is_none() {
            if let Some(storage) = cc.storage {
                app.panels.restore(storage);
                app.splash_at_start = storage.get_string("splash").as_deref() != Some("off");
                app.building_circle = storage.get_string("building_shape").as_deref() == Some("circle");
                app.lean = storage.get_string("roof_lean").and_then(|setting| crate::lean::Lean::from_setting(&setting));
                app.recent_files = crate::splash::recent_files_from_string(&storage.get_string("recent_files").unwrap_or_default());
                app.ignored_issues = storage.get_string("ignored_issues").unwrap_or_default().lines().map(str::to_string).collect();
                app.filters = App::filters_from_string(&storage.get_string("filters").unwrap_or_default());
                app.favourite_presets = storage.get_string("favourite_presets").unwrap_or_default().lines().map(str::to_string).collect();
                app.download_bookmarks = crate::download::bookmarks_from_string(&storage.get_string("download_bookmarks").unwrap_or_default());
                app.apply_filters();
                app.net.auto_source = storage.get_string("auto_source").as_deref() != Some("off");
                if storage.get_string("remote_control").as_deref() == Some("on") && app.script.is_none() {
                    app.set_remote_control(&cc.egui_ctx, true);
                }
                app.imagery.restore(storage);
                if storage.get_string("theme").as_deref() == Some("carto") {
                    crate::style::set_theme(crate::style::Theme::Carto);
                }
                crate::style::set_wireframe(storage.get_string("wireframe").as_deref() == Some("on"));
                if let Some(saved_view) = storage.get_string("view") {
                    let values: Vec<f64> = saved_view.split(',').filter_map(|value| value.parse().ok()).collect();
                    if let [x, y, step] = values[..] {
                        app.view.center = [x, y];
                        app.view.zoom_step = step.clamp(0.0, crate::view::MAX_STEP as f64);
                    }
                }
            }
        }
        if !app.keymap.errors.is_empty() {
            app.error(tr!("keymap.txt: {errors}", errors = app.keymap.errors.join("; ")));
        }
        if let Some(error) = unusable_server.filter(|_| !app.net.server_is_fixed) {
            app.error(tr!("rosm works on openstreetmap.org: the private server of the preferences cannot be used ({error})", error = format!("{error:#}")));
        }
        let automated = app.args.screenshot.is_some() || app.script.is_some();
        if !automated || app.args.splash {
            app.splash = Some(crate::splash::Splash::new(app.args.files.len(), app.splash_at_start || app.args.splash));
        }
        for path in std::mem::take(&mut app.args.files) {
            app.open(&cc.egui_ctx, path, None);
        }
        app
    }

    pub fn info(&mut self, message: impl Into<String>) {
        self.status_message = Some((message.into(), false));
    }

    pub fn error(&mut self, message: impl Into<String>) {
        self.status_message = Some((message.into(), true));
    }

    pub fn layer(&self) -> Option<&Layer> {
        self.active.map(|i| &self.layers[i])
    }

    pub fn layer_mut(&mut self) -> Option<&mut Layer> {
        self.active.map(|i| &mut self.layers[i])
    }

    fn new_uid(&mut self) -> String {
        self.uid_counter += 1;
        let unix_millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|elapsed| elapsed.as_millis()).unwrap_or(0);
        format!("{unix_millis}-{}", self.uid_counter)
    }

    pub fn add_layer(&mut self, name: String, dataset: DataSet, path: Option<PathBuf>, uid: Option<String>) {
        let uid = uid.unwrap_or_else(|| self.new_uid());
        let version = dataset.version;
        if dataset.missing_refs > 0 {
            self.error(tr!("{layer}: {count} nodes missing from the file were skipped: this layer cannot be uploaded", layer = name, count = dataset.missing_refs));
        }
        self.layers.push(Layer { uid, name, path, dataset, selection: Vec::new(), gpu: LayerGpu::default(), saved: version, autosaved: version, visible: true, imagery_used: Vec::new(), imagery_checked_version: version, server_checked_version: version });
        self.active = Some(self.layers.len() - 1);
    }

    /// Opens the autosaves left by the previous session as layers.
    pub fn restore_autosaves(&mut self, ctx: &egui::Context) {
        for path in std::mem::take(&mut self.autosaves_to_recover) {
            let uid = path.file_stem().map(|stem| stem.to_string_lossy().into_owned());
            self.open(ctx, path, uid);
        }
    }

    pub fn open(&mut self, ctx: &egui::Context, path: PathBuf, uid: Option<String>) {
        let file_name = file_name(&path);
        self.loading_files.push(file_name.clone());
        let (loaded_sender, ctx) = (self.loaded_sender.clone(), ctx.clone());
        // a large .pbf is read only inside the view, when the view is small enough (same limit as the API)
        let visible = self.view.visible();
        let ((south, west), (north, east)) = (osm::mercator_to_latlon([visible[0], visible[1]]), osm::mercator_to_latlon([visible[2], visible[3]]));
        let read_area = (self.view.rect.width() > 0.0 && (east - west) * (north - south) <= 0.25).then_some([west, south, east, north]);
        std::thread::spawn(move || {
            let is_gpx = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("gpx"));
            let result = if is_gpx { crate::gpx::read(&path).map(Loaded::Gpx) } else { osm::read_file(&path, read_area).map(Loaded::Data) }.map_err(|e| format!("{e:#}"));
            // only a plain .osm is saved back to the file it came from; others go through "Save As"
            let is_plain_osm = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("osm"));
            let save_path = if uid.is_some() { None } else { is_plain_osm.then(|| path.clone()) };
            let _ = loaded_sender.send(LoadedFile { file_name, save_path, recovered_uid: uid, path, result });
            ctx.request_repaint();
        });
    }

    fn receive(&mut self) {
        while let Ok(loaded) = self.loaded_receiver.try_recv() {
            if let Some(i) = self.loading_files.iter().position(|name| *name == loaded.file_name) {
                self.loading_files.remove(i);
            } else {
                self.loading_files.pop();
            }
            let layer_name = if loaded.recovered_uid.is_some() { tr!("Recovered {name}", name = loaded.file_name) } else { loaded.file_name };
            match loaded.result {
                Ok(Loaded::Gpx(gpx_layer)) => {
                    // zoomed to like a first data layer; later ones by a click on their row
                    if let (true, Some(bbox)) = (self.layers.is_empty() && self.gpx_layers.is_empty(), gpx_layer.bbox()) {
                        self.view.fit(bbox);
                    }
                    self.info(tr!("{file}: {count} GPS points", file = layer_name, count = i18n::group_digits(gpx_layer.point_count() as i64)));
                    self.gpx_layers.push(gpx_layer);
                }
                Ok(Loaded::Data(dataset)) => {
                    let recovered = loaded.recovered_uid.is_some();
                    if !recovered {
                        crate::splash::remember(&mut self.recent_files, &loaded.path, crate::splash::unix_now());
                    }
                    self.add_layer(layer_name, dataset, loaded.save_path, loaded.recovered_uid);
                    if self.layers.len() == 1 {
                        self.zoom_data();
                    }
                    if recovered {
                        // recovered data is not saved anywhere yet
                        self.layers.last_mut().unwrap().saved = u64::MAX;
                    }
                }
                Err(e) => self.error(tr!("Could not open {file}: {error}", file = layer_name, error = e)),
            }
        }
    }

    fn save(&mut self, ask_path: bool) {
        let Some(i) = self.active else { return self.error(tr!("No layer to save")) };
        self.save_layer(i, ask_path);
    }

    fn save_layer(&mut self, layer_index: usize, ask_path: bool) -> bool {
        self.tie_new_layers();
        let layer = &self.layers[layer_index];
        let path = match (&layer.path, ask_path) {
            (Some(path), false) => path.clone(),
            _ => match rfd::FileDialog::new().add_filter("OpenStreetMap", &["osm"]).set_file_name(format!("{}.osm", layer.name.trim_end_matches(".osm"))).save_file() {
                Some(path) => path,
                None => return false,
            },
        };
        match write_atomic(&path, &osm::write_osm(&layer.dataset)) {
            Ok(()) => {
                let layer = &mut self.layers[layer_index];
                layer.saved = layer.dataset.version;
                layer.name = file_name(&path);
                layer.path = Some(path.clone());
                crate::splash::remember(&mut self.recent_files, &path, crate::splash::unix_now());
                self.info(tr!("Saved: {path}", path = path.display()));
                true
            }
            Err(e) => {
                self.error(tr!("Could not save {path}: {error}", path = path.display(), error = e));
                false
            }
        }
    }

    fn autosave_path(&self, layer: &Layer) -> Option<PathBuf> {
        self.autosave_dir.as_ref().map(|dir| dir.join(format!("{}.osm", layer.uid)))
    }

    /// Writes changed layers to the autosave folder, only while the user is not dragging or typing.
    fn autosave(&mut self, ctx: &egui::Context) {
        // ROSM_AUTOSAVE_SECS overrides the 60 s period (tests)
        let period_seconds: f64 = std::env::var("ROSM_AUTOSAVE_SECS").ok().and_then(|value| value.parse().ok()).unwrap_or(60.0);
        let now = ctx.input(|input| input.time);
        let any_layer_changed = self.layers.iter().any(|layer| layer.dataset.version != layer.autosaved);
        if !any_layer_changed {
            self.last_autosave = now;
            return;
        }
        if now - self.last_autosave < period_seconds {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(period_seconds - (now - self.last_autosave) + 0.1));
            return;
        }
        if ctx.input(|input| input.pointer.any_down()) || ctx.egui_wants_keyboard_input() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
            return;
        }
        self.last_autosave = now;
        let Some(dir) = self.autosave_dir.clone() else { return };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            return self.error(tr!("Autosave failed: {error}", error = e));
        }
        for i in 0..self.layers.len() {
            if self.layers[i].dataset.version == self.layers[i].autosaved {
                continue;
            }
            let path = self.autosave_path(&self.layers[i]).unwrap();
            match write_atomic(&path, &osm::write_osm(&self.layers[i].dataset)) {
                Ok(()) => self.layers[i].autosaved = self.layers[i].dataset.version,
                Err(e) => self.error(tr!("Autosave failed: {error}", error = e)),
            }
        }
    }

    fn drop_autosave(&self, layer: &Layer) {
        if let Some(path) = self.autosave_path(layer) {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Merges the layer `source` into `target` and closes `source` (JOSM's "Merge layer").
    pub fn merge_layer(&mut self, source: usize, target: usize) {
        let (source_origin, target_origin) = (self.layers[source].dataset.origin(), self.layers[target].dataset.origin());
        if !crate::connection::may_mix(source_origin, target_origin) {
            let refusal = tr!(
                "These layers cannot be merged: one comes from {source}, the other from {target}",
                source = crate::connection::origin_name(source_origin),
                target = crate::connection::origin_name(target_origin)
            );
            return self.error(refusal);
        }
        let mark = crate::connection::mark_once_mixed(source_origin, target_origin);
        let source_layer = self.layers.remove(source);
        let target = if target > source { target - 1 } else { target };
        let target_layer = &mut self.layers[target];
        let report = target_layer.dataset.merge_layer(&source_layer.dataset);
        target_layer.dataset.server = mark.or(target_layer.dataset.server.take());
        for imagery in source_layer.imagery_used.iter() {
            if !target_layer.imagery_used.contains(imagery) {
                target_layer.imagery_used.push(imagery.clone());
            }
        }
        let message = tr!("Merged “{source}” into “{target}”: {added} added, {updated} updated", source = source_layer.name, target = target_layer.name, added = report.added, updated = report.updated);
        self.drop_autosave(&source_layer);
        self.active = Some(target);
        self.map.reset();
        if report.kept_mine > 0 {
            self.error(tr!("{message}; {count} objects edited in both layers kept as in “{target}”", message = message, count = report.kept_mine, target = self.layers[target].name));
        } else {
            self.info(message);
        }
    }

    fn close_layer(&mut self, layer_index: usize) {
        let layer = self.layers.remove(layer_index);
        self.drop_autosave(&layer);
        self.active = if self.layers.is_empty() { None } else { Some(self.active.unwrap_or(0).min(self.layers.len() - 1)) };
        self.map.reset();
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.map.finish_draw();
        self.mode = mode;
    }

    pub fn zoom_data(&mut self) {
        let Some(layer) = self.layer() else { return };
        let data_bbox = osm::bbox(layer.dataset.nodes.iter().filter(|node| !node.meta.deleted).map(|node| node.pos)).or_else(|| layer.dataset.bounds.first().copied());
        if let Some(data_bbox) = data_bbox {
            self.view.fit(data_bbox);
        }
    }

    pub fn zoom_selection(&mut self) {
        let Some(layer) = self.layer() else { return };
        let selection_bbox = layer.selection.iter().filter_map(|&prim| layer.dataset.prim_bbox(prim)).reduce(osm::union);
        match selection_bbox {
            Some(selection_bbox) => {
                self.view.fit(selection_bbox);
                self.view.zoom_step = self.view.zoom_step.min((19 * crate::view::STEPS_PER_LEVEL) as f64);
            }
            None => self.info(tr!("Nothing selected")),
        }
    }

    /// Runs an editing action as one undo step; a failed action leaves the data untouched.
    pub fn op(&mut self, name: &str, f: impl FnOnce(&mut Edit, &[Primitive]) -> ops::EditResult) {
        let Some(layer) = self.layer_mut() else { return self.error(tr!("No active layer")) };
        let selection = layer.selection.clone();
        let mut edit = layer.dataset.edit();
        match f(&mut edit, &selection) {
            Ok(()) => {
                edit.commit(name);
                let layer = self.layer_mut().unwrap();
                let dataset = &layer.dataset;
                layer.selection.retain(|&prim| dataset.is_live(prim));
                self.info(name.to_string());
            }
            Err(message) => {
                edit.rollback();
                self.error(tr!("{action}: {error}", action = name, error = message));
            }
        }
    }

    fn copy(&mut self, ctx: &egui::Context) {
        // a selected row of the tag table: its tag, which Ctrl+V then pastes onto another selection (JOSM)
        if let Some(tag_lines) = self.tags.selected_tags() {
            let tag_count = tag_lines.lines().count();
            ctx.copy_text(tag_lines.clone());
            // one clipboard, like JOSM: Ctrl+V now pastes these tags
            self.clipboard = None;
            return self.info(if tag_count == 1 { tr!("Copied {tag}", tag = tag_lines) } else { tr!("{count} tags copied", count = tag_count) });
        }
        let Some(layer) = self.layer() else { return };
        let dataset = &layer.dataset;
        let mut nodes: Vec<u32> = Vec::new();
        let mut ways: Vec<u32> = Vec::new();
        for &prim in &layer.selection {
            match prim {
                Primitive::Node(node) => nodes.push(node),
                Primitive::Way(way) => {
                    ways.push(way);
                    nodes.extend(&dataset.ways[way as usize].nodes);
                }
                Primitive::Relation(_) => {}
            }
        }
        nodes.sort_unstable();
        nodes.dedup();
        if nodes.is_empty() {
            return self.info(tr!("Nothing to copy"));
        }
        let index_in_clip = |node: u32| nodes.binary_search(&node).unwrap();
        let mut tag_lines: Vec<String> = layer.selection.iter().flat_map(|&prim| dataset.tag_pairs(prim)).map(|(key, value)| format!("{key}={value}")).collect();
        tag_lines.dedup();
        let clip = Clip {
            nodes: nodes.iter().map(|&node| (dataset.nodes[node as usize].pos, dataset.tag_pairs(Primitive::Node(node)))).collect(),
            ways: ways.iter().map(|&way| (dataset.ways[way as usize].nodes.iter().map(|&node| index_in_clip(node)).collect(), dataset.tag_pairs(Primitive::Way(way)))).collect(),
            center: {
                let nodes_bbox = osm::bbox(nodes.iter().map(|&node| dataset.nodes[node as usize].pos)).unwrap();
                [(nodes_bbox[0] + nodes_bbox[2]) / 2.0, (nodes_bbox[1] + nodes_bbox[3]) / 2.0]
            },
            text: tag_lines.join("\n"),
            copied: layer.selection.iter().map(|&prim| (prim.kind(), dataset.meta(prim).id)).collect(),
            server: dataset.server.clone(),
        };
        // tags as text on the system clipboard, so they paste anywhere (and back with Ctrl+Shift+V)
        ctx.copy_text(clip.text.clone());
        let copied_count = layer.selection.len();
        self.clipboard = Some(clip);
        self.info(if copied_count == 1 { tr!("1 object copied").to_string() } else { tr!("{count} objects copied", count = copied_count) });
    }

    fn paste(&mut self, ctx: &egui::Context) {
        // like JOSM: tags copied since the objects (a row of the tag table, text from elsewhere) are pasted as tags
        let system_text = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()).unwrap_or_default();
        let has_selection = self.layer().is_some_and(|layer| !layer.selection.is_empty());
        if has_selection && self.clipboard.as_ref().is_none_or(|clip| clip.text != system_text) && !clipboard_tags(&system_text).is_empty() {
            return self.paste_tags(ctx);
        }
        let Some(copied_from) = self.clipboard.as_ref().map(|clip| clip.server.clone()) else { return self.info(tr!("The clipboard is empty")) };
        if !self.may_paste(copied_from) {
            return;
        }
        let Some(clip) = &self.clipboard else { return };
        let target = self.map.mouse.unwrap_or(self.view.center);
        let (dx, dy) = (target[0] - clip.center[0], target[1] - clip.center[1]);
        let clip_nodes = clip.nodes.clone();
        let clip_ways = clip.ways.clone();
        let Some(layer) = self.layer_mut() else { return };
        let mut edit = layer.dataset.edit();
        let new_node_ids: Vec<u32> = clip_nodes
            .iter()
            .map(|(pos, tags)| {
                let tags = edit.intern_tags(tags);
                edit.add_node([pos[0] + dx, pos[1] + dy], tags)
            })
            .collect();
        let mut new_selection: Vec<Primitive> = Vec::new();
        for (node_indices, tags) in &clip_ways {
            let tags = edit.intern_tags(tags);
            new_selection.push(Primitive::Way(edit.add_way(node_indices.iter().map(|&i| new_node_ids[i]).collect(), tags)));
        }
        if new_selection.is_empty() {
            new_selection = new_node_ids.iter().map(|&node| Primitive::Node(node)).collect();
        }
        edit.commit(tr!("Paste"));
        layer.selection = new_selection;
    }

    fn paste_tags(&mut self, ctx: &egui::Context) {
        let _ = ctx;
        let text = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()).unwrap_or_default();
        let tag_pairs = clipboard_tags(&text);
        if tag_pairs.is_empty() {
            return self.info(tr!("No key=value tags on the clipboard"));
        }
        self.op(tr!("Paste Tags"), |edit, selection| {
            if selection.is_empty() {
                return Err(tr!("nothing selected").into());
            }
            for &prim in selection {
                for (key, value) in &tag_pairs {
                    edit.set_tag(prim, key, Some(value));
                }
            }
            Ok(())
        });
    }

    pub fn run(&mut self, ctx: &egui::Context, action: Action) {
        use Action::*;
        match action {
            NewLayer => {
                let layer_number = self.layers.len() + 1;
                self.add_layer(tr!("Layer {number}", number = layer_number), DataSet::new(), None, None);
            }
            Open => {
                if let Some(paths) = rfd::FileDialog::new().add_filter(tr!("OSM data, GPX tracks"), &["osm", "xml", "pbf", "gz", "bz2", "xz", "geojson", "json", "gpx"]).pick_files() {
                    for path in paths {
                        self.open(ctx, path, None);
                    }
                }
            }
            Save => self.save(false),
            SaveAs => self.save(true),
            CloseLayer => match self.active {
                Some(i) if self.layers[i].unsaved() => self.close_layer_dialog = Some(i),
                Some(i) => self.close_layer(i),
                None => {}
            },
            Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Undo | Redo => {
                self.map.finish_draw();
                let Some(layer) = self.layer_mut() else { return };
                let undone_or_redone = if action == Undo { layer.dataset.undo() } else { layer.dataset.redo() };
                let dataset = &layer.dataset;
                layer.selection.retain(|&prim| dataset.is_live(prim));
                match undone_or_redone {
                    Some(name) if action == Undo => self.info(tr!("Undone: {action}", action = name)),
                    Some(name) => self.info(tr!("Redone: {action}", action = name)),
                    None => self.info(if action == Undo { tr!("Nothing to undo") } else { tr!("Nothing to redo") }),
                }
            }
            Copy => self.copy(ctx),
            Paste => self.paste(ctx),
            PasteTags => self.paste_tags(ctx),
            Delete => self.op(tr!("Delete"), ops::delete),
            SelectAll => {
                if let Some(layer) = self.layer_mut() {
                    layer.selection = layer.dataset.live_prims().collect();
                }
            }
            SelectNone => {
                if self.mode == Mode::Building && !self.map.building.is_empty() {
                    self.map.building.clear();
                } else if matches!(self.mode, Mode::Draw | Mode::BuildingPart) && self.map.drawing() {
                    self.map.finish_draw();
                } else if let Some(layer) = self.layer_mut() {
                    layer.selection.clear();
                }
            }
            ModeSelect => self.set_mode(Mode::Select),
            ModeDraw => self.set_mode(Mode::Draw),
            ModeZoom => self.set_mode(Mode::Zoom),
            ModeExtrude => self.set_mode(Mode::Extrude),
            ModeImproveWay => self.set_mode(Mode::ImproveWay),
            Filters => self.panels.toggle(crate::panels::PanelId::Filters),
            ModeLasso => self.set_mode(Mode::Lasso),
            ModeMeasure => self.set_mode(Mode::Measure),
            MeasuredValues => self.panels.toggle(crate::panels::PanelId::Measurement),
            ZoomIn => self.view.zoom_at(1, self.view.rect.center()),
            ZoomOut => self.view.zoom_at(-1, self.view.rect.center()),
            ZoomData => self.zoom_data(),
            ZoomSelection => self.zoom_selection(),
            Orthogonalize => self.op(tr!("Orthogonalize Shape"), ops::orthogonalize),
            Circle => self.op(tr!("Align Nodes in Circle"), ops::circle),
            FitCircle => self.op(tr!("Fit Nodes to Circle"), ops::fit_circle),
            AlignLine => self.op(tr!("Align Nodes in Line"), ops::align_line),
            Reverse => self.op(tr!("Reverse Ways"), ops::reverse),
            Split => self.op(tr!("Split Way"), ops::split),
            Combine => self.op(tr!("Combine Way"), ops::combine),
            MergeNodes => self.op(tr!("Merge Nodes"), ops::merge_nodes),
            JoinNode => {
                // 6 screen pixels, in projected metres
                let snap_tolerance = 6.0 * self.view.mercator_metres_per_point();
                self.op(tr!("Join Node to Way"), |edit, selection| ops::join_node_to_way(edit, selection, snap_tolerance));
            }
            Unglue => self.op_select_new(tr!("Unglue Ways"), ops::unglue),
            Simplify => self.op(tr!("Simplify Way"), |edit, selection| ops::simplify(edit, selection, 3.0)),
            PresetSearch => self.preset_search = Some(PaletteState::default()),
            Palette => self.command_palette = Some(PaletteState::default()),
            Shortcuts => self.show_shortcuts = !self.show_shortcuts,
            Perf => self.show_perf = !self.show_perf,
            Wireframe => crate::style::set_wireframe(!crate::style::wireframe()),
            Login => self.net.login(ctx),
            Logout => {
                self.net.logout();
                self.info(tr!("Logged out of {server}", server = self.net.server.name));
            }
            Download => self.open_download(),
            DownloadObject => self.open_download_object(),
            DownloadMembers => self.download_members(ctx),
            UpdateData => self.update_data(ctx),
            UpdateSelection => self.update_selection(ctx),
            History => self.open_history(ctx),
            DownloadGps => self.download_gps_traces(ctx),
            DownloadNotes => self.download_notes(ctx),
            NewNote => self.start_new_note(),
            LeanCalibrate => self.start_lean_calibration(),
            LeanMeasure => self.start_lean_measure(),
            LeanToBase => self.move_roof_outlines_to_base(),
            DownloadNew => self.download(ctx, false),
            Upload => self.open_upload(ctx),
            Preferences => self.preferences_open = true,
            other => {
                self.run_tool(other);
            }
        }
    }

    /// A data layer to draw in: the active one, or a new one.
    pub fn ensure_layer(&mut self) {
        if self.active.is_none() {
            let layer_number = self.layers.len() + 1;
            self.add_layer(tr!("Layer {number}", number = layer_number), DataSet::new(), None, None);
        }
    }

    /// The presets of the server in use, instead of those of the previous one.
    pub(crate) fn set_server_presets(&mut self, server_presets: presets::Presets) {
        self.presets.set_server_presets(server_presets);
        self.tags.presets_changed();
    }

    pub fn apply_preset(&mut self, preset_index: usize) {
        let item = self.presets.items[preset_index].clone();
        self.op(&tr!("Preset {name}", name = item.name), |edit, selection| {
            if selection.is_empty() {
                return Err(tr!("nothing selected").into());
            }
            for &prim in selection {
                for field in &item.fields {
                    match field {
                        presets::Field::Key { key, value } => edit.set_tag(prim, key, Some(value)),
                        presets::Field::Check { key, on, default_on: true, .. } if edit.dataset().tag(prim, key).is_none() => edit.set_tag(prim, key, Some(on)),
                        _ => {}
                    }
                }
            }
            Ok(())
        });
        self.tags.forced_preset = Some(preset_index);
    }

    /// A menu line: the action's icon, name and shortcut.
    fn menu_item(&mut self, ui: &mut Ui, action: Action) {
        self.menu_item_selected(ui, action, false);
    }

    /// `selected`: a setting that is on (wireframe, the building shape in use).
    fn menu_item_selected(&mut self, ui: &mut Ui, action: Action, selected: bool) {
        let shortcut = self.keymap.text(ui.ctx(), action);
        if ui.add(Button::new((menu_icon(action_icon(action)), action.label())).selected(selected).shortcut_text(shortcut)).clicked() {
            self.pending.push(action);
            ui.close();
        }
    }

    fn menu_items(&mut self, ui: &mut Ui, actions: &[Action]) {
        for &action in actions {
            self.menu_item(ui, action);
        }
    }

    /// Submenu of actions, its title lined up with the menu lines around it.
    fn submenu(&mut self, ui: &mut Ui, title: &str, actions: &[Action]) {
        ui.menu_button((menu_icon(None), title), |ui| self.menu_items(ui, actions));
    }

    /// Each menu starts with what is used most; the rarer tools sit in submenus named after what they act on.
    fn menus(&mut self, ui: &mut Ui) {
        use Action::*;
        ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
        ui.spacing_mut().item_spacing.x = 0.0;
        egui::MenuBar::new().ui(ui, |ui| {
            let mut menu_titles: Vec<egui::Response> = Vec::new();
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
            menu_titles.push(ui.menu_button(tr!("File"), |ui| {
                self.menu_items(ui, &[NewLayer, Open, Save, SaveAs, CloseLayer]);
                ui.separator();
                self.menu_item(ui, Quit);
            }).response);
            menu_titles.push(ui.menu_button(tr!("Edit"), |ui| {
                self.menu_items(ui, &[Undo, Redo]);
                ui.separator();
                self.menu_items(ui, &[Copy, Paste, PasteTags, PastePrevTags, PasteRelations, Delete]);
                ui.separator();
                self.menu_items(ui, &[SelectAll, SelectNone, Search]);
                ui.separator();
                self.menu_item(ui, Palette);
                ui.separator();
                self.menu_item(ui, Preferences);
            }).response);
            menu_titles.push(ui.menu_button(tr!("View"), |ui| {
                self.menu_items(ui, &[ZoomIn, ZoomOut, ZoomData, ZoomSelection]);
                ui.separator();
                let current_theme = crate::style::chosen_theme();
                for (theme, label) in [(crate::style::Theme::Josm, tr!("JOSM style (editing)")), (crate::style::Theme::Carto, tr!("OSM map style (preview)"))] {
                    if ui.radio(current_theme == theme, label).clicked() {
                        crate::style::set_theme(theme);
                        ui.close();
                    }
                }
                self.menu_item_selected(ui, Wireframe, crate::style::wireframe());
                ui.separator();
                ui.menu_button((menu_icon(None), tr!("Windows")), |ui| self.panels.toggles(ui));
            }).response);
            menu_titles.push(ui.menu_button(tr!("Mode"), |ui| {
                self.menu_items(ui, &[ModeSelect, ModeLasso, ModeDraw, ModeZoom, ModeExtrude, ModeImproveWay, ModeMeasure]);
            }).response);
            menu_titles.push(ui.menu_button(tr!("Tools"), |ui| {
                self.menu_items(ui, &[Split, Combine, Reverse, Simplify]);
                ui.separator();
                self.menu_items(ui, &[MergeNodes, JoinNode, Unglue, Disconnect]);
                ui.separator();
                self.menu_items(ui, &[Orthogonalize, Circle, FitCircle, AlignLine, Distribute, Mirror]);
                ui.separator();
                self.menu_items(ui, &[JoinAreas, CreateMultipolygon, UpdateMultipolygon]);
                ui.separator();
                self.submenu(ui, tr!("Nodes"), &[AddNode, MoveNode, MoveOntoWay, ExtractNode, AddIntersections, AlignWayNodes, LatLonTool]);
                self.submenu(ui, tr!("Ways"), &[FollowLine, CreateCircle, CircleArc, SplitObject, SplitAdjacent, Symmetry, ReplaceGeometry]);
                self.submenu(ui, tr!("Tags and relations"), &[AddSource, UnglueRelation, ReplaceMembership]);
                ui.separator();
                self.menu_item(ui, Validate);
            }).response);
            menu_titles.push(ui.menu_button(tr!("Buildings"), |ui| {
                self.menu_items(ui, &[DrawBuildings, DrawBuildingPart]);
                for (action, circle) in [(BuildingShapeRectangle, false), (BuildingShapeCircle, true)] {
                    self.menu_item_selected(ui, action, self.building_circle == circle);
                }
                ui.separator();
                self.menu_items(ui, &[Terrace, ReverseTerrace]);
                ui.separator();
                self.menu_item(ui, Quick3d);
                ui.separator();
                self.menu_items(ui, &[LeanCalibrate, LeanMeasure, LeanToBase]);
            }).response);
            menu_titles.push(ui.menu_button(tr!("Data"), |ui| {
                self.menu_items(ui, &[Download, DownloadNew, DownloadObject, DownloadMembers]);
                ui.separator();
                self.menu_items(ui, &[UpdateData, UpdateSelection, Upload]);
                ui.separator();
                self.menu_item(ui, History);
                ui.separator();
                self.menu_items(ui, &[DownloadGps, DownloadNotes, NewNote]);
                ui.separator();
                match self.net.user.clone() {
                    Some(user) => {
                        ui.weak(tr!("Logged in: {user} ({server})", user = user, server = self.net.server.name));
                        self.menu_item(ui, Logout);
                    }
                    None => self.menu_item(ui, Login),
                }
            }).response);
            menu_titles.push(ui.menu_button(tr!("Presets"), |ui| {
                self.menu_item(ui, PresetSearch);
                ui.separator();
                let menu = self.presets.menu.clone();
                self.preset_menu(ui, &menu);
            }).response);
            menu_titles.push(ui.menu_button(tr!("Imagery"), |ui| self.imagery_menu(ui)).response);
            menu_titles.push(ui.menu_button(tr!("Help"), |ui| {
                self.menu_item(ui, Shortcuts);
                ui.separator();
                self.menu_item(ui, Perf);
            }).response);
            // as in Windows menu bars: while one menu is open, hovering another title opens that one instead
            let menu_ids: Vec<egui::Id> = menu_titles.iter().map(egui::Popup::default_response_id).collect();
            if menu_ids.iter().any(|&id| egui::Popup::is_id_open(ui.ctx(), id)) {
                for (title, &id) in menu_titles.iter().zip(&menu_ids) {
                    if title.hovered() && !egui::Popup::is_id_open(ui.ctx(), id) {
                        egui::Popup::open_id(ui.ctx(), id);
                        ui.ctx().request_repaint();
                    }
                }
            }
        });
    }

    /// Shows the background, or hides it; the first time, Esri World Imagery.
    pub fn toggle_imagery(&mut self) {
        match self.imagery.active {
            Some(_) => self.imagery.visible = !self.imagery.visible,
            None => {
                self.imagery.active = self.imagery.sources.iter().position(|source| source.id == "esri");
                self.imagery.visible = true;
            }
        }
    }

    fn imagery_menu(&mut self, ui: &mut Ui) {
        let imagery = &mut self.imagery;
        if ui.add(Button::selectable(imagery.active.is_none(), tr!("None"))).clicked() {
            imagery.active = None;
            ui.close();
        }
        for i in 0..imagery.sources.len() {
            if ui.add(Button::selectable(imagery.active == Some(i), &imagery.sources[i].name)).clicked() {
                imagery.active = Some(i);
                imagery.visible = true;
                ui.close();
            }
        }
        ui.separator();
        ui.add_enabled_ui(imagery.active.is_some(), |ui| {
            ui.checkbox(&mut imagery.visible, tr!("Show"));
            ui.horizontal(|ui| {
                ui.label(tr!("Opacity"));
                let mut opacity_percent = (imagery.opacity * 100.0).round();
                if ui.add(egui::Slider::new(&mut opacity_percent, 10.0..=100.0).suffix(" %").step_by(5.0)).changed() {
                    imagery.opacity = opacity_percent / 100.0;
                }
            });
            if ui.button(tr!("Imagery offset…")).clicked() {
                self.imagery_offset_dialog_open = true;
                ui.close();
            }
        });
        ui.separator();
        ui.menu_button(tr!("Imagery for this area"), |ui| self.imagery_area_menu(ui));
        if ui.button(tr!("Add XYZ or WMS source…")).clicked() {
            self.custom_source_form = Some(CustomSourceForm { name: String::new(), url: String::new(), max_zoom: "19".into() });
            ui.close();
        }
        if ui.button(tr!("Add WMTS source…")).clicked() {
            self.open_wmts_form();
            ui.close();
        }
    }

    fn imagery_dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader, ButtonKind};
        if self.imagery_offset_dialog_open {
            let mut open = true;
            match self.imagery.active.and_then(|i| self.imagery.sources.get(i)).map(|source| (source.id.clone(), source.name.clone())) {
                Some((source_id, source_name)) => {
                    dialog::window(ctx, "imagery_offset", 300.0, DialogHeader::new(tr!("Imagery offset")), &mut open, |ui| {
                        // east and north offset in metres
                        let offset = self.imagery.offsets.entry(source_id).or_insert([0.0, 0.0]);
                        dialog::body(ui, |ui| {
                            dialog::hint(ui, tr!("{source}, in metres", source = source_name));
                            egui::Grid::new("offset").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                                for (label, metres) in [tr!("East"), tr!("North")].into_iter().zip(offset.iter_mut()) {
                                    dialog::label(ui, label);
                                    ui.add_sized(
                                        [96.0, 22.0],
                                        egui::DragValue::new(metres).speed(0.05).max_decimals(2).suffix(" m").custom_formatter(|value, _| i18n::format_decimal(value, 2).replace('-', "−")),
                                    );
                                    ui.end_row();
                                }
                            });
                            dialog::hint(ui, tr!("Drag a value to adjust it, double-click to type it."));
                        });
                        dialog::footer(ui, |ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                if dialog::button(ui, tr!("Reset"), ButtonKind::Plain, true).clicked() {
                                    *offset = [0.0, 0.0];
                                }
                            });
                        });
                    });
                }
                None => open = false,
            }
            self.imagery_offset_dialog_open = open;
        }
        if let Some(form) = &mut self.custom_source_form {
            let (mut add_clicked, mut cancel_clicked) = (false, false);
            let (_, close_clicked) = dialog::modal(ctx, "custom_source", 400.0, DialogHeader::new(tr!("Add tile source")), |ui| {
                let form_valid = dialog::body(ui, |ui| {
                    dialog::label(ui, tr!("Name"));
                    ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(f32::INFINITY));
                    ui.add_space(4.0);
                    dialog::label(ui, tr!("Tile URL"));
                    ui.add(egui::TextEdit::singleline(&mut form.url).font(egui::TextStyle::Monospace).hint_text("https://example.org/{z}/{x}/{y}.png").desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        dialog::hint(ui, tr!("Variables:"));
                        ui.label(RichText::new("{z} {x} {y}").monospace().color(dialog::HINT));
                        dialog::hint(ui, ",");
                        ui.label(RichText::new("{-y}").monospace().color(dialog::HINT));
                        dialog::hint(ui, tr!("in TMS,"));
                        ui.label(RichText::new("{switch:a,b,c}").monospace().color(dialog::HINT));
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        dialog::hint(ui, tr!("WMS:"));
                        ui.label(RichText::new("{bbox} {proj} {width} {height}").monospace().color(dialog::HINT));
                        dialog::hint(ui, tr!("(EPSG:3857)"));
                    });
                    ui.add_space(4.0);
                    let max_zoom_valid = form.max_zoom.trim().parse::<u8>().is_ok_and(|zoom| zoom <= 24);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        dialog::label(ui, tr!("Maximum zoom"));
                        let response = ui.add(egui::TextEdit::singleline(&mut form.max_zoom).desired_width(44.0));
                        if !max_zoom_valid {
                            dialog::mark_invalid(ui, &response);
                        }
                    });
                    ui.add_space(4.0);
                    dialog::hint(ui, tr!("Only add sources whose licence allows mapping for OSM."));
                    !form.name.trim().is_empty() && crate::imagery_sources::is_tile_address(form.url.trim()) && max_zoom_valid
                });
                dialog::footer(ui, |ui| {
                    cancel_clicked = dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|input| input.key_pressed(Key::Escape));
                    add_clicked = dialog::button(ui, tr!("Add"), ButtonKind::Primary, form_valid).clicked();
                });
            });
            if add_clicked {
                let source_index = self.imagery.add_custom(form.name.trim(), form.url.trim(), form.max_zoom.trim().parse().unwrap_or(19));
                self.imagery.active = Some(source_index);
                self.imagery.visible = true;
            }
            if add_clicked || cancel_clicked || close_clicked {
                self.custom_source_form = None;
            }
        }
    }

    fn preset_menu(&mut self, ui: &mut Ui, menu: &[presets::Menu]) {
        for entry in menu {
            match entry {
                presets::Menu::Group(name, children) => {
                    ui.menu_button(name, |ui| self.preset_menu(ui, children));
                }
                presets::Menu::Item(preset_index) => {
                    // room on the left for the preview of what the preset makes
                    let response = ui.button(format!("       {}", self.presets.items[*preset_index].name));
                    crate::preview::paint(ui.painter(), egui::Rect::from_center_size(response.rect.left_center() + egui::vec2(15.0, 0.0), egui::vec2(16.0, 16.0)), &self.presets.items[*preset_index]);
                    if response.clicked() {
                        self.apply_preset(*preset_index);
                        ui.close();
                    }
                    let name = self.presets.items[*preset_index].name.clone();
                    response.on_hover_text(tr!("Right-click: pin to the toolbar")).context_menu(|ui| {
                        let pinned = self.favourite_presets.contains(&name);
                        if ui.button(if pinned { tr!("Remove from the toolbar") } else { tr!("Pin to the toolbar") }).clicked() {
                            if pinned {
                                self.favourite_presets.retain(|favourite| *favourite != name);
                            } else {
                                self.favourite_presets.push(name.clone());
                            }
                            ui.close();
                        }
                    });
                }
                presets::Menu::Separator => {
                    ui.separator();
                }
            }
        }
    }

    /// Presets pinned to the toolbar (right-click a preset in the Presets menu), drawn as their preview.
    fn favourite_presets_bar(&mut self, ui: &mut Ui, group_separator: &dyn Fn(&mut Ui)) {
        let favourites: Vec<(usize, String)> =
            self.favourite_presets.iter().filter_map(|name| self.presets.items.iter().position(|item| &item.name == name).map(|index| (index, name.clone()))).collect();
        if favourites.is_empty() {
            return;
        }
        group_separator(ui);
        for (preset_index, name) in favourites {
            let response = crate::icons::button(ui, 28.0, crate::icons::icon!("preset"), &name, true, false);
            // the preview over the generic icon: what the preset makes
            ui.painter().rect_filled(response.rect.shrink(4.0), 2.0, crate::theme::BAR);
            crate::preview::paint(ui.painter(), egui::Rect::from_center_size(response.rect.center(), egui::vec2(18.0, 18.0)), &self.presets.items[preset_index]);
            if response.clicked() {
                self.apply_preset(preset_index);
            }
            response.context_menu(|ui| {
                if ui.button(tr!("Remove from the toolbar")).clicked() {
                    self.favourite_presets.retain(|favourite| *favourite != name);
                    ui.close();
                }
            });
        }
    }

    fn enabled(&self, action: Action) -> bool {
        match action {
            Action::Undo => self.layer().is_some_and(|layer| !layer.dataset.undo_stack.is_empty()),
            Action::Redo => self.layer().is_some_and(|layer| !layer.dataset.redo_stack.is_empty()),
            Action::Save => self.layer().is_some(),
            _ => true,
        }
    }

    /// Icon button that queues an action; the tooltip gives its name and shortcut.
    fn tool_button(&mut self, ui: &mut Ui, icon_source: egui::ImageSource<'static>, action: Action, pressed: bool) {
        let tooltip = format!("{}  {}", action.label(), self.keymap.text(ui.ctx(), action));
        if crate::icons::button(ui, 28.0, icon_source, tooltip.trim_end(), self.enabled(action), pressed).clicked() {
            self.pending.push(action);
        }
    }

    /// Toolbar groups as in the mock-up; tools that do not exist yet are shown disabled.
    fn toolbar(&mut self, ui: &mut Ui) {
        use crate::icons::icon;
        use Action::*;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            let group_separator = |ui: &mut Ui| {
                ui.add_space(6.0);
                let x = ui.cursor().left();
                let y = ui.max_rect().center().y;
                ui.painter().vline(x, (y - 14.0)..=(y + 14.0), egui::Stroke::new(1.0_f32, crate::theme::GROUP_SEP));
                ui.add_space(7.0);
            };
            for (icon_source, action) in [(icon!("open"), Open), (icon!("save"), Save), (icon!("download"), Download), (icon!("upload"), Upload)] {
                self.tool_button(ui, icon_source, action, false);
            }
            group_separator(ui);
            for (icon_source, action) in [(icon!("undo"), Undo), (icon!("redo"), Redo)] {
                self.tool_button(ui, icon_source, action, false);
            }
            group_separator(ui);
            for (icon_source, action) in [(icon!("zoom-in"), ZoomIn), (icon!("zoom-fit"), ZoomSelection)] {
                self.tool_button(ui, icon_source, action, false);
            }
            group_separator(ui);
            for (icon_source, action) in [(icon!("combine-ways"), Combine), (icon!("split-way"), Split), (icon!("orthogonalize"), Orthogonalize), (icon!("circularize"), Circle)] {
                self.tool_button(ui, icon_source, action, false);
            }
            group_separator(ui);
            self.tool_button(ui, icon!("search"), Palette, false);
            self.tool_button(ui, icon!("filter"), Filters, !self.filters.is_empty() || self.level_filter.is_some());
            crate::icons::button(ui, 28.0, icon!("relation"), tr!("Relation editor (coming soon)"), false, false);
            let imagery_shown = self.imagery.active_source().is_some();
            if crate::icons::button(ui, 28.0, icon!("imagery"), tr!("Show / hide imagery"), true, imagery_shown).clicked() {
                self.toggle_imagery();
            }
            self.tool_button(ui, icon!("validate"), Validate, false);
            self.favourite_presets_bar(ui, &group_separator);
        });
    }

    fn mode_palette(&mut self, ui: &mut Ui) {
        use crate::icons::icon;
        use Action::*;
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(4.0);
            self.tool_button(ui, icon!("select"), ModeSelect, self.mode == Mode::Select);
            self.tool_button(ui, icon!("lasso"), ModeLasso, self.mode == Mode::Lasso);
            self.tool_button(ui, icon!("draw-way"), ModeDraw, self.mode == Mode::Draw);
            self.tool_button(ui, icon!("zoom-in"), ModeZoom, self.mode == Mode::Zoom);
            self.tool_button(ui, icon!("draw-building"), DrawBuildings, self.mode == Mode::Building);
            self.tool_button(ui, icon!("draw-building-part"), DrawBuildingPart, self.mode == Mode::BuildingPart);
            self.tool_button(ui, icon!("extrude"), ModeExtrude, self.mode == Mode::Extrude);
            self.tool_button(ui, icon!("improve-way"), ModeImproveWay, self.mode == Mode::ImproveWay);
            self.tool_button(ui, icon!("delete"), Delete, false);
            self.tool_button(ui, icon!("measure"), ModeMeasure, self.mode == Mode::Measure);
            self.tool_button(ui, icon!("split-way"), Split, false);
            self.tool_button(ui, icon!("orthogonalize"), Orthogonalize, false);
            self.tool_button(ui, icon!("circularize"), Circle, false);
        });
    }

    /// Fixed cells like JOSM's status bar, so nothing jumps when the pointer leaves the map.
    fn status_bar(&mut self, ui: &mut Ui) {
        use crate::theme;
        let font = egui::FontId::proportional(11.0);
        let mut cell_left = ui.max_rect().left();
        let bar_y_range = ui.max_rect().y_range();
        let mut cell = |ui: &mut Ui, width: f32, text: &str, color: egui::Color32, right_border: bool| {
            let cell_rect = egui::Rect::from_x_y_ranges(cell_left..=cell_left + width, bar_y_range);
            ui.painter().with_clip_rect(cell_rect.shrink2(egui::vec2(10.0, 0.0))).text(cell_rect.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, text, font.clone(), color);
            if right_border {
                ui.painter().vline(cell_rect.right() - 0.5, bar_y_range.clone(), egui::Stroke::new(1.0_f32, theme::BORDER));
            }
            cell_left += width;
        };
        let (latitude_text, longitude_text) = match self.map.mouse.map(osm::mercator_to_latlon) {
            Some((latitude, longitude)) => (format!("lat {}", format_coordinate(latitude)), format!("lon {}", format_coordinate(longitude))),
            None => ("lat —".into(), "lon —".into()),
        };
        cell(ui, 104.0, &latitude_text, theme::STATUS_TEXT, true);
        cell(ui, 104.0, &longitude_text, theme::STATUS_TEXT, true);
        let heading_text = self.map.heading.map(|heading| tr!("heading {degrees}°", degrees = format!("{heading:.0}"))).unwrap_or_else(|| tr!("heading —").into());
        cell(ui, 84.0, &heading_text, theme::STATUS_TEXT, true);
        let distance_text = self.map.measure.clone().unwrap_or_else(|| tr!("dist. —").into());
        cell(ui, 132.0, &distance_text, theme::STATUS_TEXT, true);
        let hovered_name = match (self.map.hover, self.layer()) {
            (Some(prim), Some(layer)) => layer.dataset.tag(prim, "name").map(str::to_string).unwrap_or_else(|| self.map.hover_text.clone().unwrap_or_default()),
            _ => String::new(),
        };
        cell(ui, 190.0, &hovered_name, theme::MENU_TEXT, true);
        let busy = !self.loading_files.is_empty() || self.net.busy.is_some();
        let (text, color) = if let Some(busy_text) = &self.net.busy {
            (busy_text.clone(), theme::TEXT)
        } else if !self.loading_files.is_empty() {
            (tr!("Loading {files}…", files = self.loading_files.join(", ")), theme::TEXT)
        } else if let Some((message, is_error)) = &self.status_message {
            (message.clone(), if *is_error { theme::ERROR } else { theme::MENU_TEXT })
        } else {
            let help = if self.mode == Mode::Building && self.building_circle {
                tr!("Click one side of the circle, then the opposite side; Esc to cancel")
            } else {
                self.mode.help()
            };
            (crate::keymap::with_local_key_names(help), theme::STATUS_TEXT)
        };
        if busy {
            ui.put(egui::Rect::from_center_size(egui::pos2(cell_left + 14.0, ui.max_rect().center().y), egui::vec2(12.0, 12.0)), egui::Spinner::new().size(12.0));
            cell_left += 18.0;
        }
        let remaining_width = ui.max_rect().right() - cell_left;
        let galley = ui.painter().layout_job(egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(remaining_width - 20.0),
            ..egui::text::LayoutJob::simple_singleline(text.clone(), font, color)
        });
        let message_rect = egui::Rect::from_x_y_ranges(cell_left..=ui.max_rect().right(), bar_y_range);
        ui.painter().galley(egui::pos2(cell_left + 10.0, message_rect.center().y - galley.size().y / 2.0), galley, color);
        ui.interact(message_rect, ui.id().with("status_msg"), egui::Sense::hover()).on_hover_text(text);
    }

    fn command_palette_ui(&mut self, ctx: &egui::Context) {
        let Some(palette) = &mut self.command_palette else { return };
        let query = palette.query.to_lowercase();
        // (label, note on the right, action to run, preset to apply)
        let mut hits: Vec<(String, String, Option<Action>, Option<usize>)> = ALL
            .iter()
            .filter(|action| action.label().to_lowercase().contains(&query))
            .map(|&action| (action.label().to_string(), self.keymap.text(ctx, action), Some(action), None))
            .collect();
        if query.len() >= 2 {
            hits.extend(self.presets.search(&query, None).into_iter().take(30).map(|i| (self.presets.items[i].name.clone(), crate::panels::group_path(&self.presets.items[i].group), None, Some(i))));
        }
        let mut chosen: Option<(Option<Action>, Option<usize>)> = None;
        let mut close = false;
        let palette = self.command_palette.as_mut().unwrap();
        let presets = &self.presets;
        search_window(ctx, "command_palette", &mut palette.query, tr!("Action or preset…"), |ui| {
            if ui.input(|input| input.key_pressed(Key::ArrowDown)) {
                palette.selected_index = (palette.selected_index + 1).min(hits.len().saturating_sub(1));
            }
            if ui.input(|input| input.key_pressed(Key::ArrowUp)) {
                palette.selected_index = palette.selected_index.saturating_sub(1);
            }
            palette.selected_index = palette.selected_index.min(hits.len().saturating_sub(1));
            for (i, hit) in hits.iter().enumerate() {
                let row = match (hit.2, hit.3) {
                    (Some(action), _) => Row::Action(action_icon(action)),
                    (_, Some(preset_index)) => Row::Preset(&presets.items[preset_index]),
                    _ => Row::Action(None),
                };
                if list_row(ui, i == palette.selected_index, &hit.0, &hit.1, row).clicked() {
                    chosen = Some((hit.2, hit.3));
                }
            }
            if ui.input(|input| input.key_pressed(Key::Enter)) {
                if let Some(hit) = hits.get(palette.selected_index) {
                    chosen = Some((hit.2, hit.3));
                }
            }
            if ui.input(|input| input.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if chosen.is_some() || close {
            self.command_palette = None;
        }
        match chosen {
            Some((Some(action), _)) => self.pending.push(action),
            Some((_, Some(preset_index))) => self.apply_preset(preset_index),
            _ => {}
        }
    }

    fn selection_target(&self) -> Option<presets::Target> {
        let layer = self.layer()?;
        let first_selected = *layer.selection.first()?;
        Some(crate::panels::target(&layer.dataset, first_selected))
    }

    fn preset_search_ui(&mut self, ctx: &egui::Context) {
        let Some(_) = &self.preset_search else { return };
        let target = self.selection_target();
        let query = self.preset_search.as_ref().unwrap().query.clone();
        let hits: Vec<usize> = if query.trim().is_empty() { Vec::new() } else { self.presets.search(&query, target).into_iter().take(60).collect() };
        let (mut preset_to_apply, mut close) = (None, false);
        let search = self.preset_search.as_mut().unwrap();
        let presets = &self.presets;
        search_window(ctx, "preset_search", &mut search.query, tr!("Search presets: name, group or key=value"), |ui| {
            if ui.input(|input| input.key_pressed(Key::ArrowDown)) {
                search.selected_index = (search.selected_index + 1).min(hits.len().saturating_sub(1));
            }
            if ui.input(|input| input.key_pressed(Key::ArrowUp)) {
                search.selected_index = search.selected_index.saturating_sub(1);
            }
            for (row_index, &preset_index) in hits.iter().enumerate() {
                let item = &presets.items[preset_index];
                if list_row(ui, row_index == search.selected_index, &item.name, &crate::panels::group_path(&item.group), Row::Preset(item)).clicked() {
                    preset_to_apply = Some(preset_index);
                }
            }
            if hits.is_empty() && !query.trim().is_empty() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    crate::dialog::hint(ui, tr!("No preset"));
                });
            }
            if ui.input(|input| input.key_pressed(Key::Enter)) {
                preset_to_apply = hits.get(search.selected_index).copied();
            }
            if ui.input(|input| input.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if let Some(preset_index) = preset_to_apply {
            self.preset_search = None;
            self.apply_preset(preset_index);
        } else if close {
            self.preset_search = None;
        }
    }

    fn shortcuts_ui(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts {
            return;
        }
        let mut open = true;
        let keymap = &self.keymap;
        crate::dialog::window(ctx, "keyboard_shortcuts", 380.0, crate::dialog::DialogHeader::new(tr!("Keyboard Shortcuts")), &mut open, |ui| {
            crate::dialog::body(ui, |ui| {
                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    let rows: Vec<[crate::dialog::Cell; 2]> = ALL
                        .iter()
                        .map(|&action| {
                            let shortcuts: Vec<String> = keymap.bindings.iter().filter(|bind| bind.1 == action).map(|bind| ctx.format_shortcut(&bind.0)).collect();
                            [crate::dialog::Cell::plain(action.label()), crate::dialog::Cell::mono(&shortcuts.join(", "))]
                        })
                        .collect();
                    crate::dialog::table(ui, &[0.62, 0.38], None, &rows);
                });
                if let Some(keymap_path) = &keymap.path {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        crate::dialog::hint(ui, tr!("Editable in"));
                        ui.label(RichText::new(keymap_path.display().to_string()).monospace().color(crate::dialog::HINT));
                        crate::dialog::hint(ui, tr!("(e.g. “Orthogonalize = Shift+Q”), read at startup."));
                    });
                }
            });
        });
        self.show_shortcuts = open && !ctx.input(|input| input.key_pressed(Key::Escape));
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        use crate::dialog::{self as dialog, DialogHeader, ButtonKind};
        // while the splash is up, its "Recover last session" offers them; this dialog asks once it is gone
        if !self.autosaves_to_recover.is_empty() && self.splash.is_none() {
            let mut restore_chosen = None;
            let autosave_count = self.autosaves_to_recover.len();
            dialog::modal(ctx, "recover", 380.0, DialogHeader::new(tr!("Recover data?")).no_close(), |ui| {
                dialog::body(ui, |ui| {
                    let unsaved_layers = if autosave_count == 1 { tr!("1 unsaved layer").to_string() } else { tr!("{count} unsaved layers", count = autosave_count) };
                    ui.label(tr!("The previous session ended with {layers}. An autosave exists.", layers = unsaved_layers));
                    dialog::list_box(ui, |ui| {
                        for (i, path) in self.autosaves_to_recover.iter().enumerate() {
                            let age = std::fs::metadata(path).and_then(|metadata| metadata.modified()).ok().and_then(|modified| modified.elapsed().ok()).map(|elapsed| time_ago(elapsed.as_secs())).unwrap_or_default();
                            dialog::row(ui, i == 0, None, &file_name(path), true, &age);
                        }
                    });
                });
                dialog::footer(ui, |ui| {
                    if dialog::button(ui, tr!("Restore"), ButtonKind::Primary, true).clicked() {
                        restore_chosen = Some(true);
                    }
                    dialog::spacer(ui, 80.0);
                    if dialog::button(ui, tr!("Delete"), ButtonKind::Danger, true).on_hover_text(tr!("Erases these backups: the changes are lost")).clicked() {
                        restore_chosen = Some(false);
                    }
                });
            });
            match restore_chosen {
                Some(true) => self.restore_autosaves(ctx),
                Some(false) => {
                    for path in std::mem::take(&mut self.autosaves_to_recover) {
                        let _ = std::fs::remove_file(path);
                    }
                }
                None => {}
            }
        }
        // choices of the "unsaved changes" and "quit" dialogs
        const SAVE: u8 = 0;
        const DISCARD: u8 = 1;
        const CANCEL: u8 = 2;
        if let Some(layer_index) = self.close_layer_dialog {
            let mut choice = None;
            let (_, close_clicked) = dialog::modal(ctx, "close_layer", 380.0, DialogHeader::new(tr!("Unsaved changes")), |ui| {
                dialog::body(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                        crate::icons::paint(ui, crate::icons::icon!("warning"), icon_rect.center(), 24.0, crate::theme::WARN);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.label(tr!("The layer "));
                            ui.label(RichText::new(&self.layers[layer_index].name).color(dialog::STRONG));
                            ui.label(tr!(" has unsaved changes. Save them before closing it?"));
                        });
                    });
                });
                dialog::footer(ui, |ui| {
                    if dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|input| input.key_pressed(Key::Escape)) {
                        choice = Some(CANCEL);
                    }
                    if dialog::button(ui, tr!("Save"), ButtonKind::Primary, true).clicked() {
                        choice = Some(SAVE);
                    }
                    dialog::spacer(ui, 130.0);
                    if dialog::button(ui, tr!("Don't save"), ButtonKind::Danger, true).clicked() {
                        choice = Some(DISCARD);
                    }
                });
            });
            if close_clicked {
                choice = Some(CANCEL);
            }
            match choice {
                Some(SAVE) => {
                    self.close_layer_dialog = None;
                    if self.save_layer(layer_index, false) {
                        self.close_layer(layer_index);
                    }
                }
                Some(DISCARD) => {
                    self.close_layer_dialog = None;
                    self.close_layer(layer_index);
                }
                Some(_) => self.close_layer_dialog = None,
                None => {}
            }
        }
        if self.quit_dialog_open {
            let mut choice = None;
            let (_, close_clicked) = dialog::modal(ctx, "quit", 420.0, DialogHeader::new(tr!("Quit rosm?")), |ui| {
                dialog::body(ui, |ui| {
                    ui.label(tr!("These layers have unsaved changes:"));
                    dialog::list_box(ui, |ui| {
                        for (row_index, layer) in self.layers.iter().filter(|layer| layer.unsaved()).enumerate() {
                            let changes = layer.dataset.changes();
                            let change_count = changes.create + changes.modify + changes.delete;
                            let note = if change_count > 0 { tr!("{count} to upload", count = change_count) } else { String::new() };
                            dialog::row(ui, row_index == 0, Some(crate::icons::icon!("layers")), &layer.name, false, &note);
                        }
                    });
                });
                dialog::footer(ui, |ui| {
                    if dialog::button(ui, tr!("Cancel"), ButtonKind::Plain, true).clicked() || ui.input(|input| input.key_pressed(Key::Escape)) {
                        choice = Some(CANCEL);
                    }
                    if dialog::button(ui, tr!("Save all"), ButtonKind::Primary, true).clicked() {
                        choice = Some(SAVE);
                    }
                    dialog::spacer(ui, 150.0);
                    if dialog::button(ui, tr!("Quit without saving"), ButtonKind::Danger, true).clicked() {
                        choice = Some(DISCARD);
                    }
                });
            });
            if close_clicked {
                choice = Some(CANCEL);
            }
            match choice {
                Some(SAVE) => {
                    self.quit_dialog_open = false;
                    let unsaved_layers: Vec<usize> = (0..self.layers.len()).filter(|&i| self.layers[i].unsaved()).collect();
                    let all_saved = unsaved_layers.into_iter().all(|i| self.save_layer(i, false));
                    if all_saved {
                        self.quit(ctx);
                    }
                }
                Some(DISCARD) => {
                    self.quit_dialog_open = false;
                    self.quit(ctx);
                }
                Some(_) => self.quit_dialog_open = false,
                None => {}
            }
        }
    }

    fn quit(&mut self, ctx: &egui::Context) {
        for layer in &self.layers {
            self.drop_autosave(layer);
        }
        self.close_confirmed = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Automation for checks: select, run actions, screenshot, quit.
    fn automation(&mut self) {
        if self.automation_started || !self.loading_files.is_empty() {
            return;
        }
        self.automation_started = true;
        if let (Some(selection_spec), Some(layer)) = (self.args.select.clone(), self.layer_mut()) {
            for object_ref in selection_spec.split(',') {
                let (kind_letter, id) = object_ref.split_at(1);
                let kind = match kind_letter {
                    "n" => Kind::Node,
                    "w" => Kind::Way,
                    _ => Kind::Relation,
                };
                if let Some(prim) = id.parse().ok().and_then(|id| layer.dataset.by_id(kind, id)) {
                    layer.selection.push(prim);
                }
            }
        }
        if let Some((lat, lon, zoom)) = self.args.view {
            self.view.center = osm::latlon_to_mercator(lat, lon);
            self.view.zoom_step = (zoom * crate::view::STEPS_PER_LEVEL) as f64;
        }
        if let Some(source_id) = self.args.imagery.clone() {
            self.imagery.active = self.imagery.sources.iter().position(|source| source.id == source_id);
            self.imagery.visible = true;
        }
        if self.args.no_data {
            self.layers.iter_mut().for_each(|layer| layer.visible = false);
        }
        for action_id in std::mem::take(&mut self.args.exec) {
            match ALL.iter().find(|action| action.id() == action_id) {
                Some(&action) => self.pending.push(action),
                None => self.error(format!("--exec: unknown action {action_id}")),
            }
        }
    }

    fn print_state(&self) {
        let message = self.status_message.as_ref().map(|(message, _)| message.as_str()).unwrap_or("");
        match self.layer() {
            Some(layer) => {
                let selection: Vec<String> = layer.selection.iter().map(|&prim| format!("{}{}", &prim.kind().name()[..1], layer.dataset.meta(prim).id)).collect();
                let undo_names: Vec<&str> = layer.dataset.undo_stack.iter().map(|change| change.name.as_str()).collect();
                let live_count = layer.dataset.live_prims().count();
                let changes = layer.dataset.changes();
                println!(
                    "DUMP mode={:?} layers={} selection=[{}] undo={:?} live={live_count} changes={}/{}/{} user={:?} recover={} msg={message:?}",
                    self.mode,
                    self.layers.len(),
                    selection.join(","),
                    undo_names,
                    changes.create,
                    changes.modify,
                    changes.delete,
                    self.net.user,
                    self.autosaves_to_recover.len()
                );
                for &prim in layer.selection.iter().take(3) {
                    println!("  {} {:?}", crate::map::describe(&layer.dataset, &self.presets, prim), layer.dataset.tag_pairs(prim));
                }
            }
            None => println!("DUMP no layer, recover={} msg={message:?}", self.autosaves_to_recover.len()),
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.args.screenshot.clone() else { return };
        if !self.automation_started || !self.pending.is_empty() || self.script.as_ref().is_some_and(|script| !script.done()) {
            ctx.request_repaint();
            return;
        }
        let screenshot_image = ctx.input(|input| {
            input.raw.events.iter().find_map(|event| if let egui::Event::Screenshot { image, .. } = event { Some(image.clone()) } else { None })
        });
        if let Some(image) = screenshot_image {
            image::save_buffer(&path, image.as_raw(), image.size[0] as u32, image.size[1] as u32, image::ExtendedColorType::Rgba8).expect("png");
            self.close_confirmed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let frame_start = std::time::Instant::now();
        let ctx = ui.ctx().clone();
        if crate::START_MAXIMIZED.swap(false, std::sync::atomic::Ordering::Relaxed) {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Maximized(true));
        }
        #[cfg(target_os = "macos")]
        if let Some(window) = frame.winit_window() {
            crate::mac::set_up(window, &ctx);
            crate::mac::use_option_as_modifier(window, ctx.egui_wants_keyboard_input());
        }
        self.receive();
        self.net_receive(&ctx);
        self.remote_receive(&ctx);
        self.imagery.receive(&ctx);
        self.automation();
        if ctx.input(|input| input.viewport().close_requested()) && !self.close_confirmed {
            if self.layers.iter().any(|layer| layer.unsaved()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.quit_dialog_open = true;
            } else {
                for layer in &self.layers {
                    self.drop_autosave(layer);
                }
            }
        }
        let modal_open = self.net.modal_open()
            || self.download_dialog_state.is_some()
            || self.download_object_state.is_some()
            || self.wmts_form.is_some()
            || self.tool_dialog.is_some()
            || self.preferences_open
            || self.connection_request.is_some()
            || self.quit_dialog_open
            || self.close_layer_dialog.is_some()
            || (!self.autosaves_to_recover.is_empty() && self.splash.is_none());
        if !modal_open && !ctx.egui_wants_keyboard_input() && self.command_palette.is_none() && self.preset_search.is_none() {
            crate::edit3d::take_keys(self, &ctx);
            if let Some(action) = self.keymap.pressed(&ctx) {
                self.pending.push(action);
            }
            // egui-winit turns Ctrl+C and Ctrl+V (Shift+Ctrl+V too) into Copy and Paste events, never key presses
            let clipboard_action = ctx.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Copy => Some(Action::Copy),
                    egui::Event::Paste(_) => Some(if input.modifiers.shift { Action::PasteTags } else { Action::Paste }),
                    _ => None,
                })
            });
            if let Some(action) = clipboard_action {
                self.pending.push(action);
            }
            if matches!(self.mode, Mode::Draw | Mode::BuildingPart) && ctx.input(|input| input.key_pressed(Key::Enter)) {
                self.map.finish_draw();
            }
        }
        if let Some(render_state) = frame.wgpu_render_state() {
            for layer in &mut self.layers {
                layer.gpu.sync(&mut layer.dataset, &render_state.device);
            }
        }
        let window_title = match self.layer() {
            Some(layer) => format!("rosm — {}{}", layer.name, if layer.unsaved() { " *" } else { "" }),
            None => "rosm".to_string(),
        };
        if window_title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(window_title.clone()));
            self.window_title = window_title;
        }
        use crate::theme;
        let bar_frame = |fill, margin_x: i8, margin_y: i8| egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(margin_x, margin_y));
        egui::Panel::top("menu").exact_size(24.0).show_separator_line(false).frame(bar_frame(theme::BAR, 4, 1)).show_inside(ui, |ui| self.menus(ui));
        egui::Panel::top("toolbar").exact_size(36.0).frame(bar_frame(theme::BAR, 6, 0)).show_inside(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").exact_size(24.0).frame(bar_frame(theme::STATUS, 0, 0)).show_inside(ui, |ui| self.status_bar(ui));
        egui::Panel::left("modes").resizable(false).exact_size(36.0).frame(bar_frame(theme::BAR, 0, 0)).show_inside(ui, |ui| self.mode_palette(ui));
        use crate::panels::Dock;
        if self.panels.any(Dock::Left) {
            egui::Panel::left("panels-left").resizable(true).default_size(320.0).size_range(220.0..=600.0).frame(bar_frame(theme::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::column(self, ui, Dock::Left));
        }
        if self.panels.any(Dock::Right) {
            egui::Panel::right("panels").resizable(true).default_size(320.0).size_range(220.0..=600.0).frame(bar_frame(theme::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::column(self, ui, Dock::Right));
        }
        if self.panels.any(Dock::Bottom) {
            egui::Panel::bottom("panels-bottom").resizable(true).default_size(280.0).size_range(120.0..=900.0).frame(bar_frame(theme::PANEL, 0, 0)).show_inside(ui, |ui| crate::panels::bottom_band(self, ui));
        }
        crate::panels::detached(self, &ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| {
            if self.edit3d.is_some() {
                crate::edit3d::viewport(self, ui);
            } else {
                crate::map::map_ui(self, ui);
            }
        });
        crate::panels::drop_overlay(self, &ctx);
        self.command_palette_ui(&ctx);
        self.preset_search_ui(&ctx);
        self.shortcuts_ui(&ctx);
        self.dialogs(&ctx);
        self.net_dialogs(&ctx);
        crate::splash::splash_ui(self, &ctx);
        for action in std::mem::take(&mut self.pending) {
            self.run(&ctx, action);
        }
        if let Some(render_state) = frame.wgpu_render_state() {
            // apply this frame's edits before the next paint
            let mut rebuilt_tiles = 0;
            for layer in &mut self.layers {
                rebuilt_tiles += layer.gpu.sync(&mut layer.dataset, &render_state.device);
            }
            if rebuilt_tiles > 0 {
                ctx.request_repaint();
            }
            self.perf = (frame_start.elapsed().as_secs_f32() * 1000.0, rebuilt_tiles);
        }
        self.tie_new_layers();
        self.autosave(&ctx);
        if std::mem::take(&mut self.dump_requested) {
            self.print_state();
        }
        self.imagery_dialogs(&ctx);
        self.wmts_dialog(&ctx);
        self.download_dialog(&ctx);
        self.download_object_dialog(&ctx);
        self.tool_dialogs(&ctx);
        self.relation_editor_ui(&ctx);
        self.history_ui(&ctx);
        self.notes_ui(&ctx);
        self.preferences_ui(&ctx);
        self.connection_dialog(&ctx);
        self.track_selection();
        self.track_imagery_used();
        self.imagery.end_frame();
        crate::navigation::end_frame();
        self.screenshot(&ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let (true, Some(script)) = (self.automation_started, &mut self.script) {
            self.dump_requested |= script.feed(raw);
            ctx.request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("view", format!("{},{},{}", self.view.center[0], self.view.center[1], self.view.zoom_step));
        self.panels.store(storage);
        self.imagery.store(storage);
        storage.set_string("wireframe", if crate::style::wireframe() { "on" } else { "off" }.into());
        storage.set_string("theme", if crate::style::chosen_theme() == crate::style::Theme::Carto { "carto" } else { "josm" }.into());
        storage.set_string("language", self.language_at_next_start.code().into());
        storage.set_string("building_shape", if self.building_circle { "circle" } else { "rectangle" }.into());
        storage.set_string("roof_lean", self.lean.as_ref().map(crate::lean::Lean::to_setting).unwrap_or_default());
        storage.set_string("splash", if self.splash_at_start { "on" } else { "off" }.into());
        storage.set_string("auto_source", if self.net.auto_source { "on" } else { "off" }.into());
        storage.set_string("remote_control", if self.remote_control_enabled { "on" } else { "off" }.into());
        storage.set_string("recent_files", crate::splash::recent_files_to_string(&self.recent_files));
        storage.set_string("ignored_issues", self.ignored_issues.join("\n"));
        storage.set_string("filters", self.filters_to_string());
        storage.set_string("favourite_presets", self.favourite_presets.join("\n"));
        storage.set_string("download_bookmarks", crate::download::bookmarks_to_string(&self.download_bookmarks));
        storage.set_string("osm_server", self.server_choice.to_setting());
    }
}

/// Six decimals: "43.599792" in English, "43,599 792" in French.
fn format_coordinate(degrees: f64) -> String {
    let text = i18n::format_decimal(degrees, 6);
    if i18n::language() == i18n::Language::English {
        return text;
    }
    // French groups decimals by three: "43,599 792"
    let (whole_and_separator, decimals) = text.split_at(text.len() - 6);
    format!("{whole_and_separator}{} {}", &decimals[..3], &decimals[3..])
}
