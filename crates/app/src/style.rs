//! Map style as code (replaces MapCSS): tags → colour, width, fill, dash, draw order.

use osm::{DataSet, Node, Tags, Way};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// RGBA packed for WGSL `unpack4x8unorm` (r in the low byte).
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16 | (a as u32) << 24
}

#[derive(Clone, Copy)]
pub struct WayStyle {
    pub color: u32,
    /// Width in points; negative: openstreetmap-carto pixels at z17, scaled with the zoom by the shader.
    pub width: f32,
    pub fill: Option<u32>,
    /// Dash length in points, 0 = solid; the gap after it (0: as long as the dash).
    pub dash: f32,
    pub gap: f32,
    /// Draw order: lower first.
    pub z: i8,
    /// Outline drawn under the line (roads), 0 = none; its full width, same units as `width`.
    pub casing: u32,
    pub casing_width: f32,
    /// Dashed casing (tunnels): dash length in points, 0 = solid; the gap is half of it.
    pub casing_dash: f32,
    /// Fill drawn as carto's intermittent water stripes.
    pub pattern: bool,
}

/// Packed RGBA (as given to the GPU) to an egui colour.
pub fn rgba_color(packed_rgba: u32) -> egui::Color32 {
    let [r, g, b, a] = packed_rgba.to_le_bytes();
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub const CASING: u32 = rgba(37, 40, 45, 255);

const fn solid_line(color: u32, width: f32, z: i8) -> WayStyle {
    WayStyle { color, width, fill: None, dash: 0.0, gap: 0.0, z, casing: 0, casing_width: 0.0, casing_dash: 0.0, pattern: false }
}

// --- themes -------------------------------------------------------------------------------------

/// JOSM: JOSM's own colours (from its elemstyles.mapcss) on a dark map, partial fill, every node shown.
/// Carto: the openstreetmap.org map look, to preview the result while mapping.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Josm,
    Carto,
}

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);
static WIREFRAME: AtomicBool = AtomicBool::new(false);

/// The theme the map is drawn with: wireframe is drawn on the JOSM theme, whatever style is chosen.
pub fn theme() -> Theme {
    if wireframe() { Theme::Josm } else { chosen_theme() }
}

/// The style picked in the View menu, kept while the wireframe view is on.
pub fn chosen_theme() -> Theme {
    if ACTIVE_THEME.load(Ordering::Relaxed) == 1 { Theme::Carto } else { Theme::Josm }
}

/// JOSM's Wireframe View: every way a thin line, no fill, no labels or icons.
pub fn wireframe() -> bool {
    WIREFRAME.load(Ordering::Relaxed)
}

pub fn set_wireframe(on: bool) {
    WIREFRAME.store(on, Ordering::Relaxed);
}

pub fn set_theme(theme: Theme) {
    ACTIVE_THEME.store(theme as u8, Ordering::Relaxed);
}

pub fn background() -> egui::Color32 {
    match theme() {
        Theme::Josm => crate::theme::MAP_BG,
        Theme::Carto => rgba_color(crate::carto_style::LAND),
    }
}

// --- rules (generated tables) -------------------------------------------------------------------

/// A tag test: (op, key, value). Ops, as in tools/import_josm_style.py: 0 k=v, 1 [k], 2 [!k], 3 k!=v,
/// 4 [k?] (yes/true/1), 5 [!k?], 6 [k?!] (no/false/0), 7 [!k?!].
pub struct Cond(pub u8, pub &'static str, pub &'static str);

#[derive(PartialEq, Eq)]
pub enum Kind {
    Way,
    /// Closed ways and multipolygons.
    Area,
}

/// One style rule; NaN or 0 properties are unset, later rules (`order`) override earlier ones.
pub struct Rule {
    pub key: &'static str,
    pub order: u32,
    pub kind: Kind,
    pub closed: bool,
    pub conds: &'static [Cond],
    pub color: u32,
    pub width: f32,
    pub fill: u32,
    pub dash: f32,
    pub gap: f32,
    pub z: f32,
    pub casing_width: f32,
    pub casing: u32,
}

fn condition_holds(condition: &Cond, tags: &[(&str, &str)]) -> bool {
    let tag_value = tags.iter().find(|tag| tag.0 == condition.1).map(|tag| tag.1);
    let truthy = tag_value.is_some_and(|value| matches!(value, "yes" | "true" | "1"));
    let falsy = tag_value.is_some_and(|value| matches!(value, "no" | "false" | "0"));
    match condition.0 {
        0 => tag_value == Some(condition.2),
        1 => tag_value.is_some(),
        2 => tag_value.is_none(),
        3 => tag_value != Some(condition.2),
        4 => truthy,
        5 => !truthy,
        6 => falsy,
        _ => !falsy,
    }
}

/// The rules of `table` that match, in cascade order. Tables are sorted on the key of their first test.
fn matching_rules(table: &'static [Rule], tags: &[(&str, &str)], closed: bool) -> Vec<&'static Rule> {
    let mut matches = Vec::new();
    for &(key, _) in tags {
        let first_with_key = table.partition_point(|rule| rule.key < key);
        for rule in table[first_with_key..].iter().take_while(|rule| rule.key == key) {
            if (rule.kind == Kind::Area || rule.closed) && !closed {
                continue;
            }
            if rule.conds.iter().all(|condition| condition_holds(condition, tags)) {
                matches.push(rule);
            }
        }
    }
    matches.sort_by_key(|rule| rule.order);
    matches
}

/// The properties a list of rules sets, later ones winning.
#[derive(Default)]
struct Cascade {
    color: u32,
    width: Option<f32>,
    fill: u32,
    dash: Option<f32>,
    gap: Option<f32>,
    z: Option<f32>,
    casing: u32,
    casing_width: Option<f32>,
}

fn cascade(rules: &[&Rule]) -> Cascade {
    let mut cascade = Cascade::default();
    let set_value = |value: f32| (!value.is_nan()).then_some(value);
    for rule in rules {
        if rule.color != 0 {
            cascade.color = rule.color;
        }
        if rule.fill != 0 {
            cascade.fill = rule.fill;
        }
        if rule.casing != 0 {
            cascade.casing = rule.casing;
        }
        cascade.width = set_value(rule.width).or(cascade.width);
        if let Some(dash) = set_value(rule.dash) {
            cascade.dash = Some(dash);
            cascade.gap = set_value(rule.gap);
        }
        cascade.z = set_value(rule.z).or(cascade.z);
        cascade.casing_width = set_value(rule.casing_width).or(cascade.casing_width);
    }
    cascade
}

fn with_alpha(packed_rgba: u32, alpha: u8) -> u32 {
    let [r, g, b, _] = packed_rgba.to_le_bytes();
    rgba(r, g, b, alpha)
}

pub fn way_style(dataset: &DataSet, way: &Way) -> WayStyle {
    tags_style(dataset, &way.tags, way.is_closed())
}

/// Style of a multipolygon relation: its area fill, if its tags describe one.
pub fn multipolygon_fill(dataset: &DataSet, tags: &Tags) -> Option<WayStyle> {
    let area_style = tags_style(dataset, tags, true);
    area_style.fill.is_some().then_some(area_style)
}

pub fn tags_style(dataset: &DataSet, tags: &Tags, closed: bool) -> WayStyle {
    let strings = &dataset.strings;
    kv_style(tags.0.iter().map(|&(key, value)| (strings.str(key), strings.str(value))), closed)
}

/// Style from plain key/value pairs (also used for preset previews).
pub fn kv_style<'a>(tags: impl Iterator<Item = (&'a str, &'a str)>, closed: bool) -> WayStyle {
    let tags: Vec<(&str, &str)> = tags.filter(|tag| tag.0 != "type").collect();
    let closed = closed && !tags.iter().any(|tag| *tag == ("area", "no"));
    if wireframe() {
        return if tags.is_empty() { solid_line(rgba(120, 120, 125, 255), 1.0, 26) } else { solid_line(rgba(170, 170, 170, 255), 1.0, 27) };
    }
    match theme() {
        Theme::Josm => josm_way_style(&tags, closed),
        Theme::Carto => carto_way_style(&tags, closed),
    }
}

fn josm_way_style(tags: &[(&str, &str)], closed: bool) -> WayStyle {
    let cascade = cascade(&matching_rules(crate::josm_style::RULES, tags, closed));
    let is_building = tags.iter().any(|tag| tag.0 == "building" || tag.0 == "building:part");
    if cascade.fill != 0 && closed {
        // see-through, so imagery and what lies under stay visible; the outline is the fill colour
        let outline = if cascade.color != 0 { cascade.color } else { with_alpha(cascade.fill, 200) };
        let z = if is_building { 20 } else { 10 };
        return WayStyle { fill: Some(with_alpha(cascade.fill, 80)), dash: cascade.dash.unwrap_or(0.0), gap: cascade.gap.unwrap_or(0.0), ..solid_line(outline, cascade.width.unwrap_or(1.0), z) };
    }
    if cascade.color != 0 {
        let z = (30.0 + cascade.z.unwrap_or(0.0) * 50.0).clamp(26.0, 120.0) as i8;
        let mut way_style = WayStyle { dash: cascade.dash.unwrap_or(0.0), gap: cascade.gap.unwrap_or(0.0), ..solid_line(cascade.color, cascade.width.unwrap_or(1.0), z) };
        // a dark edge keeps the road network readable over fills and footways
        if tags.iter().any(|tag| tag.0 == "highway") && way_style.width >= 2.0 && way_style.dash == 0.0 {
            way_style.casing = CASING;
            way_style.casing_width = way_style.width + 2.0;
        } else if cascade.casing != 0 {
            way_style.casing = cascade.casing;
            way_style.casing_width = way_style.width + 2.0 * cascade.casing_width.unwrap_or(1.0);
        }
        return way_style;
    }
    if tags.is_empty() {
        solid_line(rgba(120, 120, 125, 255), 1.0, 26)
    } else {
        solid_line(rgba(150, 150, 150, 255), 1.2, 27)
    }
}

fn carto_way_style(tags: &[(&str, &str)], closed: bool) -> WayStyle {
    let cascade = cascade(&matching_rules(crate::carto_style::RULES, tags, closed));
    if cascade.fill != 0 && closed && tags.contains(&("intermittent", "yes")) {
        // carto stripes intermittent water: 2 pixels of water every 4, what lies under shows between
        return WayStyle { fill: Some(cascade.fill), pattern: true, ..solid_line(0, 0.0, 16) };
    }
    if cascade.fill != 0 && closed {
        let z = 10 + ((cascade.z.unwrap_or(-0.9) + 1.0) * 10.0) as i8;
        return WayStyle { fill: Some(cascade.fill), ..solid_line(cascade.color, cascade.width.unwrap_or(0.0), z) };
    }
    if cascade.color != 0 {
        let z = (30.0 + cascade.z.unwrap_or(0.0) * 100.0).clamp(15.0, 120.0) as i8;
        let mut way_style = WayStyle { dash: cascade.dash.unwrap_or(0.0), gap: cascade.gap.unwrap_or(0.0), ..solid_line(cascade.color, cascade.width.unwrap_or(1.0), z) };
        if cascade.casing != 0 {
            way_style.casing = cascade.casing;
            way_style.casing_width = cascade.casing_width.unwrap_or(way_style.width);
        }
        // tunnels: paler fill, casing dashed 4,2 (drawn over buildings, as carto's tunnels layer is)
        if tags.iter().any(|tag| tag.0 == "tunnel" && matches!(tag.1, "yes" | "culvert")) {
            let [r, g, b, a] = way_style.color.to_le_bytes();
            way_style.color = if (r, g, b) == (255, 255, 255) {
                rgba(242, 242, 242, a)
            } else {
                let lighten_by_a_fifth = |channel: u8| channel + ((255 - channel as u32) / 5) as u8;
                rgba(lighten_by_a_fifth(r), lighten_by_a_fifth(g), lighten_by_a_fifth(b), a)
            };
            if tags.iter().any(|tag| tag.0 == "waterway") {
                way_style.color = rgba(0xf3, 0xf7, 0xf7, 255);
                way_style.dash = 4.0;
                way_style.gap = 2.0;
            }
            way_style.casing_dash = 4.0;
        }
        return way_style;
    }
    // what openstreetmap.org does not draw stays invisible here
    solid_line(0, 0.0, 0)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Square = 0,
    Circle = 1,
}

pub struct NodeStyle {
    pub color: u32,
    /// Side or diameter in points.
    pub size: f32,
    pub shape: Shape,
    /// Hidden when zoomed out further than this (Mercator metres per point).
    pub max_mercator_metres_per_point: f32,
}

pub fn node_style(node: &Node, used_by_way_count: u16) -> NodeStyle {
    if theme() == Theme::Carto {
        // no vertices or points on the preview map; points show by their icons
        return NodeStyle { color: 0, size: 0.0, shape: Shape::Square, max_mercator_metres_per_point: -1.0 };
    }
    if !node.tags.is_empty() {
        NodeStyle { color: rgba(95, 143, 208, 255), size: 5.0, shape: Shape::Circle, max_mercator_metres_per_point: 4.0 }
    } else if used_by_way_count >= 2 {
        NodeStyle { color: rgba(216, 195, 74, 255), size: 4.0, shape: Shape::Square, max_mercator_metres_per_point: 0.8 }
    } else if used_by_way_count == 1 {
        NodeStyle { color: rgba(150, 140, 100, 255), size: 3.0, shape: Shape::Square, max_mercator_metres_per_point: 0.3 }
    } else {
        NodeStyle { color: rgba(255, 120, 60, 255), size: 5.0, shape: Shape::Square, max_mercator_metres_per_point: 4.0 }
    }
}

pub const SEL: egui::Color32 = egui::Color32::from_rgb(229, 72, 77);
pub const HOVER: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
