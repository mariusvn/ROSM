//! Work theme, taken from the design mock-up (Design canvas "Éditeur OSM — thème sombre"): blue-grey dark
//! neutrals, one blue for what is selected or pressed. The map's selection red stays map-only.
//! Segoe UI 12 px (SF on macOS), semibold for panel titles.

use egui::{epaint::Shadow, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals};

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Window background behind everything.
pub const APP_BG: Color32 = c(0x17191c);
/// Menu bar, toolbar, mode palette.
pub const BAR: Color32 = c(0x1d1f23);
/// Status bar (and native title bar in the mock-up).
pub const STATUS: Color32 = c(0x111315);
/// Right-hand column of panels.
pub const PANEL: Color32 = c(0x1b1d21);
/// Panel title strips.
pub const HEADER: Color32 = c(0x22252a);
pub const TABLE_HEAD: Color32 = c(0x202327);
pub const TABLE_HEAD_LINE: Color32 = c(0x353941);
pub const BORDER: Color32 = c(0x2b2e34);
/// Separator between toolbar groups.
pub const GROUP_SEP: Color32 = c(0x30343a);
pub const TEXT: Color32 = c(0xd3d7dc);
pub const MENU_TEXT: Color32 = c(0xc9cdd3);
pub const ICON: Color32 = c(0xc3c8cf);
pub const WEAK: Color32 = c(0x8f959e);
pub const STATUS_TEXT: Color32 = c(0x9aa0a8);
pub const DISABLED: Color32 = c(0x5c626a);
pub const HOVER: Color32 = c(0x2c3036);
pub const HOVER_BORDER: Color32 = c(0x3a3f46);
pub const PRESSED: Color32 = c(0x23262b);
/// Selected row, pressed tool.
pub const SEL_BG: Color32 = c(0x2a3a4f);
pub const SEL_BORDER: Color32 = c(0x3d5a7d);
pub const SEL_TEXT: Color32 = c(0xe6edf5);
pub const SEL_NOTE: Color32 = c(0x9fb4cc);
pub const SEL_ICON: Color32 = c(0x9cc3f0);
pub const ACCENT: Color32 = c(0x5d97dc);
pub const LINK: Color32 = c(0x7fb0ec);
pub const FOCUS: Color32 = c(0x6aa3e6);
pub const WARN: Color32 = c(0xe8b46a);
pub const ERROR: Color32 = c(0xee7a72);
pub const MAP_BG: Color32 = c(0x131518);
/// Text fields.
pub const FIELD: Color32 = c(0x15171a);

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn first_font(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let ui = first_font(&["C:\\Windows\\Fonts\\segoeui.ttf", "/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"]);
    let semi = first_font(&["C:\\Windows\\Fonts\\seguisb.ttf"]);
    let mono = first_font(&["C:\\Windows\\Fonts\\CascadiaMono.ttf", "C:\\Windows\\Fonts\\consola.ttf", "/System/Library/Fonts/SFNSMono.ttf", "/System/Library/Fonts/Menlo.ttc"]);
    if let Some(b) = ui {
        f.font_data.insert("ui".into(), FontData::from_owned(b).into());
        f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ui".into());
    }
    if let Some(b) = mono {
        f.font_data.insert("mono".into(), FontData::from_owned(b).into());
        f.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "mono".into());
    }
    // semibold falls back to the regular face where the system has no semibold file (macOS: SF is variable)
    let mut semi_fam = f.families[&FontFamily::Proportional].clone();
    if let Some(b) = semi {
        f.font_data.insert("semi".into(), FontData::from_owned(b).into());
        semi_fam.insert(0, "semi".into());
    }
    f.families.insert(FontFamily::Name("semibold".into()), semi_fam);
    f
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let mut v = Visuals::dark();
    v.panel_fill = APP_BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = c(0x1f2226);
    v.code_bg_color = HOVER;
    v.window_stroke = Stroke::new(1.0_f32, HOVER_BORDER);
    v.window_shadow = Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(110) };
    v.popup_shadow = Shadow { offset: [0, 3], blur: 8, spread: 0, color: Color32::from_black_alpha(100) };
    v.window_corner_radius = CornerRadius::same(3);
    v.menu_corner_radius = CornerRadius::same(3);
    v.hyperlink_color = LINK;
    v.error_fg_color = ERROR;
    v.warn_fg_color = WARN;
    v.selection.bg_fill = SEL_BG;
    v.selection.stroke = Stroke::new(1.0_f32, LINK);
    v.text_cursor.stroke = Stroke::new(1.5_f32, FOCUS);
    let r = CornerRadius::same(2);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.noninteractive.corner_radius = r;
    for (s, bg, stroke) in [
        (&mut w.inactive, c(0x25282d), c(0x363a41)),
        (&mut w.hovered, HOVER, HOVER_BORDER),
        (&mut w.active, PRESSED, HOVER_BORDER),
        (&mut w.open, HOVER, HOVER_BORDER),
    ] {
        s.bg_fill = bg;
        s.weak_bg_fill = bg;
        s.corner_radius = r;
        s.bg_stroke = Stroke::new(1.0_f32, stroke);
        s.expansion = 0.0;
    }
    w.inactive.fg_stroke = Stroke::new(1.0_f32, MENU_TEXT);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, c(0xdfe3e8));
    w.active.fg_stroke = Stroke::new(1.0_f32, c(0xdfe3e8));
    w.open.fg_stroke = Stroke::new(1.0_f32, c(0xdfe3e8));
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, semibold(14.0)),
            (TextStyle::Body, FontId::proportional(12.0)),
            (TextStyle::Button, FontId::proportional(12.0)),
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Monospace, FontId::monospace(11.5)),
        ]
        .into();
        // no fades or slides: a work tool reacts instantly
        s.animation_time = 0.0;
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(7.0, 2.0);
        s.spacing.interact_size.y = 22.0;
        s.spacing.menu_margin = egui::Margin::same(4);
        s.spacing.window_margin = egui::Margin::same(10);
    });
}
