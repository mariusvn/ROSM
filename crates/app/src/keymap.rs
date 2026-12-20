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
    ZoomIn,
    ZoomOut,
    ZoomData,
    ZoomSelection,
    Orthogonalize,
    Circle,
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
    Terrace,
    ReverseTerrace,
    Validate,
    Quick3d,
}

use Action::*;

pub const ALL: &[Action] = &[
    NewLayer, Open, Save, SaveAs, CloseLayer, Quit, Undo, Redo, Copy, Paste, PasteTags, Delete, SelectAll, SelectNone, ModeSelect, ModeDraw,
    ModeZoom, ZoomIn, ZoomOut, ZoomData, ZoomSelection, Orthogonalize, Circle, AlignLine, Reverse, Split, Combine, MergeNodes, JoinNode,
    Unglue, Simplify, PresetSearch, Palette, Shortcuts, Perf, Login, Logout, Download, DownloadNew, Upload,
    Distribute, Mirror, FollowLine, AddNode, MoveNode, CreateCircle, MoveOntoWay, Disconnect, CreateMultipolygon, UpdateMultipolygon, AddIntersections, SplitObject, Symmetry, SplitAdjacent, ReplaceGeometry, ExtractNode, PastePrevTags, AddSource, LatLonTool, CircleArc, DrawBuildings, Terrace, ReverseTerrace, Validate, Quick3d,
];

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            NewLayer => "Nouveau calque",
            Open => "Ouvrir…",
            Save => "Enregistrer",
            SaveAs => "Enregistrer sous…",
            CloseLayer => "Fermer le calque",
            Quit => "Quitter",
            Undo => "Annuler",
            Redo => "Refaire",
            Copy => "Copier",
            Paste => "Coller",
            PasteTags => "Coller les tags",
            Delete => "Supprimer",
            SelectAll => "Tout sélectionner",
            SelectNone => "Désélectionner",
            ModeSelect => "Mode sélection",
            ModeDraw => "Mode dessin",
            ModeZoom => "Mode zoom",
            ZoomIn => "Zoom avant",
            ZoomOut => "Zoom arrière",
            ZoomData => "Zoom sur les données",
            ZoomSelection => "Zoom sur la sélection",
            Orthogonalize => "Orthogonaliser",
            Circle => "Aligner en cercle",
            AlignLine => "Aligner en ligne",
            Reverse => "Inverser la way",
            Split => "Scinder la way",
            Combine => "Combiner les ways",
            MergeNodes => "Fusionner les nœuds",
            JoinNode => "Joindre le nœud à la way",
            Unglue => "Dégluer",
            Simplify => "Simplifier la way",
            PresetSearch => "Chercher un preset…",
            Palette => "Palette de commandes…",
            Shortcuts => "Raccourcis clavier",
            Perf => "Mesures de performance",
            Login => "Se connecter à OSM…",
            Logout => "Se déconnecter",
            Download => "Télécharger…",
            DownloadNew => "Télécharger la zone affichée",
            Upload => "Envoyer les modifications…",
            Distribute => "Répartir les nœuds",
            Mirror => "Miroir",
            FollowLine => "Suivre la ligne",
            AddNode => "Ajouter un nœud…",
            MoveNode => "Déplacer le nœud…",
            CreateCircle => "Créer un cercle",
            MoveOntoWay => "Déplacer le nœud sur la way",
            Disconnect => "Détacher le nœud de la way",
            CreateMultipolygon => "Créer un multipolygone",
            UpdateMultipolygon => "Mettre à jour le multipolygone",
            AddIntersections => "Ajouter des nœuds aux intersections",
            SplitObject => "Scinder l'objet",
            Symmetry => "Symétrie",
            SplitAdjacent => "Scinder les ways adjacentes",
            ReplaceGeometry => "Remplacer la géométrie",
            ExtractNode => "Extraire le nœud",
            PastePrevTags => "Coller les tags de la sélection précédente",
            AddSource => "Ajouter le tag source",
            LatLonTool => "Outil lat/lon…",
            CircleArc => "Arc de cercle",
            DrawBuildings => "Dessiner des bâtiments",
            Terrace => "Découper en maisons mitoyennes…",
            ReverseTerrace => "Inverser les numéros des maisons",
            Validate => "Valider le calque",
            Quick3d => "Saisie rapide 3D",
        }
    }

    /// Name used in keymap.txt.
    pub fn id(self) -> String {
        format!("{self:?}")
    }
}

fn sc(m: Modifiers, k: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(m, k)
}

/// JOSM's default bindings (Ctrl is Cmd on macOS).
fn defaults() -> Vec<(KeyboardShortcut, Action)> {
    let (n, c, s, a) = (Modifiers::NONE, Modifiers::COMMAND, Modifiers::SHIFT, Modifiers::ALT);
    let cs = Modifiers::COMMAND | Modifiers::SHIFT;
    vec![
        (sc(c, Key::N), NewLayer),
        (sc(c, Key::O), Open),
        (sc(c, Key::S), Save),
        (sc(cs, Key::S), SaveAs),
        (sc(c, Key::Q), Quit),
        (sc(c, Key::Z), Undo),
        (sc(c, Key::Y), Redo),
        (sc(cs, Key::Z), Redo),
        (sc(c, Key::C), Copy),
        (sc(c, Key::V), Paste),
        (sc(cs, Key::V), PasteTags),
        (sc(n, Key::Delete), Delete),
        (sc(c, Key::A), SelectAll),
        (sc(n, Key::Escape), SelectNone),
        (sc(n, Key::S), ModeSelect),
        (sc(n, Key::A), ModeDraw),
        (sc(n, Key::Z), ModeZoom),
        (sc(n, Key::Plus), ZoomIn),
        (sc(n, Key::Equals), ZoomIn),
        (sc(n, Key::Minus), ZoomOut),
        (sc(n, Key::Num1), ZoomData),
        (sc(n, Key::Num3), ZoomSelection),
        (sc(n, Key::Q), Orthogonalize),
        (sc(n, Key::O), Circle),
        (sc(n, Key::L), AlignLine),
        (sc(n, Key::R), Reverse),
        (sc(n, Key::P), Split),
        (sc(n, Key::C), Combine),
        (sc(n, Key::M), MergeNodes),
        (sc(n, Key::J), JoinNode),
        (sc(n, Key::G), Unglue),
        (sc(s, Key::Y), Simplify),
        (sc(n, Key::F3), PresetSearch),
        (sc(c, Key::K), Palette),
        (sc(n, Key::F1), Shortcuts),
        (sc(n, Key::F12), Perf),
        (sc(cs, Key::ArrowDown), Download),
        (sc(cs, Key::ArrowUp), Upload),
        (sc(s, Key::B), Distribute),
        (sc(s, Key::M), Mirror),
        (sc(n, Key::F), FollowLine),
        (sc(s, Key::D), AddNode),
        (sc(s, Key::O), CreateCircle),
        (sc(n, Key::N), MoveOntoWay),
        (sc(a, Key::J), Disconnect),
        (sc(c, Key::B), CreateMultipolygon),
        (sc(cs, Key::B), UpdateMultipolygon),
        (sc(s, Key::I), AddIntersections),
        (sc(a, Key::X), SplitObject),
        (sc(a | s, Key::S), Symmetry),
        (sc(c | a | s, Key::P), SplitAdjacent),
        (sc(cs, Key::G), ReplaceGeometry),
        (sc(a | s, Key::J), ExtractNode),
        (sc(s, Key::R), PastePrevTags),
        (sc(cs, Key::L), LatLonTool),
        (sc(s, Key::C), CircleArc),
        (sc(n, Key::B), DrawBuildings),
        (sc(s, Key::T), Terrace),
        (sc(c | a | s, Key::V), ReverseTerrace),
        (sc(s, Key::V), Validate),
        (sc(a | s, Key::B), Quick3d),
    ]
}

pub fn parse_shortcut(s: &str) -> Option<KeyboardShortcut> {
    let mut m = Modifiers::NONE;
    let mut key = None;
    for part in s.split('+').map(str::trim) {
        match part.to_lowercase().as_str() {
            "ctrl" | "cmd" | "command" => m = m | Modifiers::COMMAND,
            "shift" => m = m | Modifiers::SHIFT,
            "alt" | "option" => m = m | Modifiers::ALT,
            _ => key = Some(Key::from_name(part).or_else(|| Key::from_name(&part.to_uppercase()))?),
        }
    }
    Some(KeyboardShortcut::new(m, key?))
}

pub struct Keymap {
    pub binds: Vec<(KeyboardShortcut, Action)>,
    pub path: Option<std::path::PathBuf>,
    pub errors: Vec<String>,
}

impl Keymap {
    /// Defaults, overridden by `<config>/rosm/keymap.txt` if it exists.
    pub fn load() -> Keymap {
        let path = dirs::config_dir().map(|d| d.join("rosm").join("keymap.txt"));
        let mut km = Keymap { binds: defaults(), path: path.clone(), errors: Vec::new() };
        if let Some(text) = path.and_then(|p| std::fs::read_to_string(p).ok()) {
            km.apply(&text);
        }
        km.sort();
        km
    }

    fn apply(&mut self, text: &str) {
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((a, k)) = line.split_once('=') else {
                self.errors.push(format!("ligne {}: « action = touches » attendu", i + 1));
                continue;
            };
            let Some(action) = ALL.iter().copied().find(|x| x.id().eq_ignore_ascii_case(a.trim())) else {
                self.errors.push(format!("ligne {}: action inconnue « {} »", i + 1, a.trim()));
                continue;
            };
            self.binds.retain(|b| b.1 != action);
            for k in k.split(',').filter(|k| !k.trim().is_empty()) {
                match parse_shortcut(k) {
                    Some(s) => {
                        self.binds.retain(|b| b.0 != s);
                        self.binds.push((s, action));
                    }
                    None => self.errors.push(format!("ligne {}: touche inconnue « {} »", i + 1, k.trim())),
                }
            }
        }
    }

    /// Most modifiers first, so Ctrl+Shift+V is not taken by Ctrl+V.
    fn sort(&mut self) {
        self.binds.sort_by_key(|b| std::cmp::Reverse(b.0.modifiers.ctrl as u8 + b.0.modifiers.command as u8 + b.0.modifiers.shift as u8 + b.0.modifiers.alt as u8));
    }

    pub fn shortcut(&self, a: Action) -> Option<KeyboardShortcut> {
        self.binds.iter().find(|b| b.1 == a).map(|b| b.0)
    }

    pub fn text(&self, ctx: &egui::Context, a: Action) -> String {
        self.shortcut(a).map(|s| ctx.format_shortcut(&s)).unwrap_or_default()
    }

    /// The action whose shortcut was pressed this frame (consumed).
    pub fn pressed(&self, ctx: &egui::Context) -> Option<Action> {
        ctx.input_mut(|i| {
            for (s, a) in &self.binds {
                // letters need exact modifiers ("M" must not fire on Shift+M); symbols like "+" often need Shift
                let letter = s.logical_key.name().len() == 1 && s.logical_key.name().chars().all(|c| c.is_ascii_alphabetic());
                let mods_ok = if letter { i.modifiers.matches_exact(s.modifiers) } else { i.modifiers.matches_logically(s.modifiers) };
                if mods_ok && i.consume_key(s.modifiers, s.logical_key) {
                    return Some(*a);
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
        let mut km = Keymap { binds: defaults(), path: None, errors: vec![] };
        km.apply("Orthogonalize = Shift+Q\nnope = X\nSplit = Ctrl+Bogus");
        assert_eq!(km.shortcut(Orthogonalize), parse_shortcut("Shift+Q"));
        assert_eq!(km.errors.len(), 2);
    }
}
