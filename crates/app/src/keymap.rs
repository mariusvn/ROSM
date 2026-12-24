//! Actions, their JOSM shortcuts and the user keymap file (`keymap.txt`: `Orthogonalize = Q`).

use egui::{Key, KeyboardShortcut, Modifiers};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Action {
    NewLayer,
    Open,
    Save,
    SaveAs,
    CloseLayer,
    Quit,
    Undo,
    Redo,
    Copy,
    Paste,
    PasteTags,
    Delete,
    SelectAll,
    SelectNone,
    ModeSelect,
    ModeDraw,
    ModeZoom,
    ModeExtrude,
    ModeLasso,
    ModeMeasure,
    ModeImproveWay,
    MeasuredValues,
    ZoomIn,
    ZoomOut,
    ZoomData,
    ZoomSelection,
    Orthogonalize,
    Circle,
    FitCircle,
    AlignLine,
    Reverse,
    Split,
    Combine,
    MergeNodes,
    JoinNode,
    Unglue,
    Simplify,
    PresetSearch,
    Palette,
    Shortcuts,
    Perf,
    Login,
    Logout,
    Download,
    DownloadNew,
    DownloadObject,
    DownloadMembers,
    UpdateData,
    UpdateSelection,
    History,
    DownloadGps,
    DownloadNotes,
    NewNote,
    Upload,
    Distribute,
    Mirror,
    FollowLine,
    AddNode,
    MoveNode,
    CreateCircle,
    MoveOntoWay,
    Disconnect,
    CreateMultipolygon,
    UpdateMultipolygon,
    AddIntersections,
    SplitObject,
    Symmetry,
    SplitAdjacent,
    ReplaceGeometry,
    ExtractNode,
    PastePrevTags,
    AddSource,
    LatLonTool,
    CircleArc,
    DrawBuildings,
    DrawBuildingPart,
    Terrace,
    ReverseTerrace,
    LeanCalibrate,
    LeanMeasure,
    LeanToBase,
    JoinAreas,
    AlignWayNodes,
    UnglueRelation,
    ReplaceMembership,
    PasteRelations,
    BuildingShapeCircle,
    BuildingShapeRectangle,
    Validate,
    Quick3d,
    Search,
    Preferences,
    Wireframe,
    Filters,
}

use Action::*;

pub const ALL: &[Action] = &[
    NewLayer, Open, Save, SaveAs, CloseLayer, Quit, Undo, Redo, Copy, Paste, PasteTags, Delete, SelectAll, SelectNone, ModeSelect, ModeDraw,
    ModeZoom, ZoomIn, ZoomOut, ZoomData, ZoomSelection, Orthogonalize, Circle, FitCircle, AlignLine, Reverse, Split, Combine, MergeNodes, JoinNode,
    Unglue, Simplify, PresetSearch, Palette, Shortcuts, Perf, Login, Logout, Download, DownloadNew, DownloadObject, DownloadMembers, UpdateData, UpdateSelection, History, DownloadGps, DownloadNotes, NewNote, Upload,
    Distribute, Mirror, FollowLine, AddNode, MoveNode, CreateCircle, MoveOntoWay, Disconnect, CreateMultipolygon, UpdateMultipolygon, AddIntersections, SplitObject, Symmetry, SplitAdjacent, ReplaceGeometry, ExtractNode, PastePrevTags, AddSource, LatLonTool, CircleArc, DrawBuildings, DrawBuildingPart, Terrace, ReverseTerrace, LeanCalibrate, LeanMeasure, LeanToBase, JoinAreas, AlignWayNodes, UnglueRelation, ReplaceMembership, PasteRelations, BuildingShapeCircle, BuildingShapeRectangle, ModeLasso, ModeMeasure, MeasuredValues, Validate, Quick3d, ModeExtrude, Search, Preferences, Wireframe, ModeImproveWay, Filters,
];

impl Action {
    /// The action's name in the active interface language.
    pub fn label(self) -> &'static str {
        i18n::translate(match self {
            NewLayer => "New Layer",
            Open => "Open…",
            Save => "Save",
            SaveAs => "Save As…",
            CloseLayer => "Close Layer",
            Quit => "Exit",
            Undo => "Undo",
            Redo => "Redo",
            Copy => "Copy",
            Paste => "Paste",
            PasteTags => "Paste Tags",
            Delete => "Delete",
            SelectAll => "Select All",
            SelectNone => "Unselect All",
            ModeSelect => "Select Mode",
            ModeDraw => "Draw Mode",
            ModeZoom => "Zoom Mode",
            ModeExtrude => "Extrude Mode",
            ModeLasso => "Lasso Mode",
            ModeMeasure => "Measurement Mode",
            ModeImproveWay => "Improve Way Accuracy",
            MeasuredValues => "Measured values",
            ZoomIn => "Zoom In",
            ZoomOut => "Zoom Out",
            ZoomData => "Zoom to Data",
            ZoomSelection => "Zoom to Selection",
            Orthogonalize => "Orthogonalize Shape",
            Circle => "Align Nodes in Circle",
            FitCircle => "Fit Nodes to Circle",
            AlignLine => "Align Nodes in Line",
            Reverse => "Reverse Way",
            Split => "Split Way",
            Combine => "Combine Way",
            MergeNodes => "Merge Nodes",
            JoinNode => "Join Node to Way",
            Unglue => "Unglue Ways",
            Simplify => "Simplify Way",
            PresetSearch => "Search Preset…",
            Palette => "Command Palette…",
            Shortcuts => "Keyboard Shortcuts",
            Perf => "Performance Measurements",
            Login => "Log in…",
            Logout => "Log out",
            Download => "Download…",
            DownloadNew => "Download Visible Area",
            DownloadObject => "Download Object…",
            DownloadMembers => "Download Members",
            UpdateData => "Update Data",
            UpdateSelection => "Update Selection",
            History => "History",
            DownloadGps => "Download GPS Traces",
            DownloadNotes => "Download Notes",
            NewNote => "New Note…",
            Upload => "Upload Data…",
            Distribute => "Distribute Nodes",
            Mirror => "Mirror",
            FollowLine => "Follow Line",
            AddNode => "Add Node…",
            MoveNode => "Move Node…",
            CreateCircle => "Create Circle",
            MoveOntoWay => "Move Node onto Way",
            Disconnect => "Disconnect Node from Way",
            CreateMultipolygon => "Create Multipolygon",
            UpdateMultipolygon => "Update Multipolygon",
            AddIntersections => "Add Nodes at Intersections",
            SplitObject => "Split Object",
            Symmetry => "Symmetry",
            SplitAdjacent => "Split Adjacent Ways",
            ReplaceGeometry => "Replace Geometry",
            ExtractNode => "Extract Node",
            PastePrevTags => "Paste Tags from Previous Selection",
            AddSource => "Add Source Tag",
            LatLonTool => "Lat/Lon Tool…",
            CircleArc => "Circle Arc",
            DrawBuildings => "Draw Buildings",
            DrawBuildingPart => "Draw Building Part",
            Terrace => "Terrace a Building…",
            ReverseTerrace => "Reverse Terrace",
            LeanCalibrate => "Calibrate Roof Lean",
            LeanMeasure => "Height from Roof Lean",
            LeanToBase => "Move Roof Outline to Base",
            JoinAreas => "Join overlapping Areas",
            AlignWayNodes => "Align Way Nodes",
            UnglueRelation => "Unglue Relation",
            ReplaceMembership => "Replace Membership",
            PasteRelations => "Paste Relations",
            BuildingShapeCircle => "Set building shape to circle",
            BuildingShapeRectangle => "Set building shape to rectangle",
            Validate => "Validate Layer",
            Quick3d => "Quick 3D Entry",
            Search => "Search…",
            Preferences => "Preferences…",
            Wireframe => "Wireframe View",
            Filters => "Filters",
        })
    }

    /// Name used in keymap.txt.
    pub fn id(self) -> String {
        format!("{self:?}")
    }
}

fn shortcut(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

/// JOSM's default bindings (Ctrl is Cmd on macOS), adapted to the Mac there.
fn defaults() -> Vec<(KeyboardShortcut, Action)> {
    let mut bindings = josm_defaults();
    if cfg!(target_os = "macos") {
        adapt_to_mac(&mut bindings);
    }
    bindings
}

/// What JOSM's bindings lack on a Mac: a laptop has no Delete key and its F keys need fn, and macOS keeps Cmd+H to
/// hide the program. The other JOSM keys stay. Added ones come first: menus show the first key of an action.
fn adapt_to_mac(bindings: &mut Vec<(KeyboardShortcut, Action)>) {
    let (cmd, cmd_shift) = (Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT);
    bindings.retain(|binding| binding.1 != History);
    let mac_bindings = [
        (shortcut(Modifiers::NONE, Key::Backspace), Delete),
        (shortcut(cmd_shift, Key::H), History),
        (shortcut(cmd, Key::Comma), Preferences),
        (shortcut(cmd, Key::P), PresetSearch),
        (shortcut(cmd, Key::Questionmark), Shortcuts),
    ];
    bindings.splice(0..0, mac_bindings);
}

/// `text` with the modifier names of this machine's keyboard: "Ctrl+Alt" reads "Cmd+Option" on a Mac.
pub fn with_local_key_names(text: &str) -> String {
    if cfg!(target_os = "macos") { with_mac_key_names(text) } else { text.to_string() }
}

fn with_mac_key_names(text: &str) -> String {
    text.replace("Ctrl", "Cmd").replace("Alt+", "Option+").replace("+Alt", "+Option")
}

fn josm_defaults() -> Vec<(KeyboardShortcut, Action)> {
    let (none, ctrl, shift, alt) = (Modifiers::NONE, Modifiers::COMMAND, Modifiers::SHIFT, Modifiers::ALT);
    let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
    vec![
        (shortcut(ctrl, Key::N), NewLayer),
        (shortcut(ctrl, Key::O), Open),
        (shortcut(ctrl, Key::S), Save),
        (shortcut(ctrl_shift, Key::S), SaveAs),
        (shortcut(ctrl, Key::Q), Quit),
        (shortcut(ctrl, Key::Z), Undo),
        (shortcut(ctrl, Key::Y), Redo),
        (shortcut(ctrl_shift, Key::Z), Redo),
        (shortcut(ctrl, Key::C), Copy),
        (shortcut(ctrl, Key::V), Paste),
        (shortcut(ctrl_shift, Key::V), PasteTags),
        (shortcut(none, Key::Delete), Delete),
        (shortcut(ctrl, Key::A), SelectAll),
        (shortcut(none, Key::Escape), SelectNone),
        (shortcut(none, Key::S), ModeSelect),
        (shortcut(none, Key::A), ModeDraw),
        (shortcut(none, Key::Z), ModeZoom),
        (shortcut(none, Key::X), ModeExtrude),
        (shortcut(ctrl, Key::F), Search),
        (shortcut(none, Key::Plus), ZoomIn),
        (shortcut(none, Key::Equals), ZoomIn),
        (shortcut(none, Key::Minus), ZoomOut),
        (shortcut(none, Key::Num1), ZoomData),
        (shortcut(none, Key::Num3), ZoomSelection),
        (shortcut(none, Key::Q), Orthogonalize),
        (shortcut(none, Key::O), Circle),
        (shortcut(alt, Key::O), FitCircle),
        (shortcut(none, Key::L), AlignLine),
        (shortcut(none, Key::R), Reverse),
        (shortcut(none, Key::P), Split),
        (shortcut(none, Key::C), Combine),
        (shortcut(none, Key::M), MergeNodes),
        (shortcut(none, Key::J), JoinNode),
        (shortcut(none, Key::G), Unglue),
        (shortcut(shift, Key::Y), Simplify),
        (shortcut(none, Key::F3), PresetSearch),
        (shortcut(ctrl, Key::K), Palette),
        (shortcut(none, Key::F1), Shortcuts),
        (shortcut(none, Key::F12), Perf),
        (shortcut(ctrl, Key::W), Wireframe),
        (shortcut(none, Key::W), ModeImproveWay),
        (shortcut(ctrl_shift, Key::F), Filters),
        (shortcut(ctrl_shift, Key::ArrowDown), Download),
        (shortcut(ctrl_shift, Key::ArrowUp), Upload),
        (shortcut(ctrl_shift, Key::O), DownloadObject),
        (shortcut(ctrl, Key::U), UpdateData),
        (shortcut(ctrl | alt, Key::U), UpdateSelection),
        (shortcut(ctrl, Key::H), History),
        (shortcut(shift, Key::B), Distribute),
        (shortcut(shift, Key::M), Mirror),
        (shortcut(none, Key::F), FollowLine),
        (shortcut(shift, Key::D), AddNode),
        (shortcut(shift, Key::O), CreateCircle),
        (shortcut(none, Key::N), MoveOntoWay),
        (shortcut(alt, Key::J), Disconnect),
        (shortcut(ctrl, Key::B), CreateMultipolygon),
        (shortcut(ctrl_shift, Key::B), UpdateMultipolygon),
        (shortcut(shift, Key::I), AddIntersections),
        (shortcut(alt, Key::X), SplitObject),
        (shortcut(alt | shift, Key::S), Symmetry),
        (shortcut(ctrl | alt | shift, Key::P), SplitAdjacent),
        (shortcut(ctrl_shift, Key::G), ReplaceGeometry),
        (shortcut(alt | shift, Key::J), ExtractNode),
        (shortcut(shift, Key::R), PastePrevTags),
        (shortcut(ctrl_shift, Key::L), LatLonTool),
        (shortcut(shift, Key::C), CircleArc),
        (shortcut(none, Key::B), DrawBuildings),
        (shortcut(alt, Key::B), DrawBuildingPart),
        (shortcut(shift, Key::T), Terrace),
        (shortcut(ctrl | alt | shift, Key::V), ReverseTerrace),
        (shortcut(shift, Key::V), Validate),
        (shortcut(shift, Key::J), JoinAreas),
        (shortcut(shift, Key::L), AlignWayNodes),
        (shortcut(alt | shift, Key::G), UnglueRelation),
        (shortcut(alt, Key::Z), BuildingShapeCircle),
        (shortcut(alt, Key::R), BuildingShapeRectangle),
        (shortcut(ctrl_shift, Key::U), MeasuredValues),
        (shortcut(alt | shift, Key::B), Quick3d),
    ]
}

/// "Ctrl+Shift+V", "F3": modifiers and key names as written in keymap.txt.
pub fn parse_shortcut(text: &str) -> Option<KeyboardShortcut> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+').map(str::trim) {
        match part.to_lowercase().as_str() {
            "ctrl" | "cmd" | "command" => modifiers = modifiers | Modifiers::COMMAND,
            "shift" => modifiers = modifiers | Modifiers::SHIFT,
            "alt" | "option" => modifiers = modifiers | Modifiers::ALT,
            _ => key = Some(Key::from_name(part).or_else(|| Key::from_name(&part.to_uppercase()))?),
        }
    }
    Some(KeyboardShortcut::new(modifiers, key?))
}

pub struct Keymap {
    pub bindings: Vec<(KeyboardShortcut, Action)>,
    pub path: Option<std::path::PathBuf>,
    pub errors: Vec<String>,
}

impl Keymap {
    /// Defaults, overridden by `<config>/rosm/keymap.txt` if it exists.
    pub fn load() -> Keymap {
        let path = dirs::config_dir().map(|config_dir| config_dir.join("rosm").join("keymap.txt"));
        let mut keymap = Keymap { bindings: defaults(), path: path.clone(), errors: Vec::new() };
        if let Some(text) = path.and_then(|path| std::fs::read_to_string(path).ok()) {
            keymap.apply(&text);
        }
        keymap.sort();
        keymap
    }

    fn apply(&mut self, text: &str) {
        for (line_index, line) in text.lines().enumerate() {
            let line_number = line_index + 1;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((action_id, shortcut_list)) = line.split_once('=') else {
                self.errors.push(i18n::tr!("line {line}: “action = keys” expected", line = line_number));
                continue;
            };
            let Some(action) = ALL.iter().copied().find(|candidate| candidate.id().eq_ignore_ascii_case(action_id.trim())) else {
                self.errors.push(i18n::tr!("line {line}: unknown action “{action}”", line = line_number, action = action_id.trim()));
                continue;
            };
            self.bindings.retain(|binding| binding.1 != action);
            for shortcut_text in shortcut_list.split(',').filter(|shortcut_text| !shortcut_text.trim().is_empty()) {
                match parse_shortcut(shortcut_text) {
                    Some(shortcut) => {
                        self.bindings.retain(|binding| binding.0 != shortcut);
                        self.bindings.push((shortcut, action));
                    }
                    None => self.errors.push(i18n::tr!("line {line}: unknown key “{key}”", line = line_number, key = shortcut_text.trim())),
                }
            }
        }
    }

    /// Most modifiers first, so Ctrl+Shift+V is not taken by Ctrl+V.
    fn sort(&mut self) {
        self.bindings.sort_by_key(|binding| {
            let modifiers = binding.0.modifiers;
            std::cmp::Reverse(modifiers.ctrl as u8 + modifiers.command as u8 + modifiers.shift as u8 + modifiers.alt as u8)
        });
    }

    pub fn shortcut(&self, action: Action) -> Option<KeyboardShortcut> {
        self.bindings.iter().find(|binding| binding.1 == action).map(|binding| binding.0)
    }

    /// The action's shortcut as shown in menus, or "" if it has none.
    pub fn text(&self, ctx: &egui::Context, action: Action) -> String {
        self.shortcut(action).map(|shortcut| ctx.format_shortcut(&shortcut)).unwrap_or_default()
    }

    /// The action whose shortcut was pressed this frame (consumed).
    pub fn pressed(&self, ctx: &egui::Context) -> Option<Action> {
        ctx.input_mut(|input| {
            for (shortcut, action) in &self.bindings {
                // letters need exact modifiers ("M" must not fire on Shift+M); symbols like "+" often need Shift
                let key_name = shortcut.logical_key.name();
                let is_letter = key_name.len() == 1 && key_name.chars().all(|character| character.is_ascii_alphabetic());
                let modifiers_match = if is_letter { input.modifiers.matches_exact(shortcut.modifiers) } else { input.modifiers.matches_logically(shortcut.modifiers) };
                if modifiers_match && input.consume_key(shortcut.modifiers, shortcut.logical_key) {
                    return Some(*action);
                }
            }
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_overrides() {
        assert_eq!(parse_shortcut("Ctrl+Shift+V"), Some(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::V)));
        assert_eq!(parse_shortcut("F3"), Some(KeyboardShortcut::new(Modifiers::NONE, Key::F3)));
        let mut keymap = Keymap { bindings: defaults(), path: None, errors: vec![] };
        keymap.apply("Orthogonalize = Shift+Q\nnope = X\nSplit = Ctrl+Bogus");
        assert_eq!(keymap.shortcut(Orthogonalize), parse_shortcut("Shift+Q"));
        assert_eq!(keymap.errors.len(), 2);
    }

    #[test]
    fn mac_keys_are_free_and_shown_first() {
        let mut bindings = josm_defaults();
        adapt_to_mac(&mut bindings);
        for (i, (keys, action)) in bindings.iter().enumerate() {
            assert!(bindings[..i].iter().all(|(other_keys, _)| other_keys != keys), "{action:?}: {keys:?} is already taken");
        }
        // kept by macOS: hide, minimise, next window, log out
        for keys in ["Cmd+H", "Cmd+Alt+H", "Cmd+M", "Cmd+Backtick", "Cmd+Shift+Q"] {
            assert!(!bindings.iter().any(|binding| binding.0 == parse_shortcut(keys).unwrap()), "{keys} never reaches rosm");
        }
        let mut keymap = Keymap { bindings, path: None, errors: vec![] };
        keymap.sort();
        assert_eq!(keymap.shortcut(Delete), parse_shortcut("Backspace"));
        // every action with a function key also has one without: F keys need fn on a laptop
        let is_function_key = |keys: &KeyboardShortcut| keys.logical_key.name().len() > 1 && keys.logical_key.name().starts_with('F');
        for (_, action) in keymap.bindings.iter().filter(|binding| is_function_key(&binding.0) && binding.1 != Perf) {
            assert!(!is_function_key(&keymap.shortcut(*action).unwrap()), "{action:?}");
        }
    }

    #[test]
    fn hints_name_mac_keys() {
        assert_eq!(with_mac_key_names("Ctrl+Alt to scale, Alt+click, Altitude (Ctrl to toggle)"), "Cmd+Option to scale, Option+click, Altitude (Cmd to toggle)");
    }
}
