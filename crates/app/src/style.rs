//! Map style as code (replaces MapCSS): tags → colour, width, fill, dash, draw order.

use osm::{DataSet, Node, Tags, Way};
use std::sync::atomic::{AtomicU8, Ordering};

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
pub fn rgba_color(c: u32) -> egui::Color32 {
    let [r, g, b, a] = c.to_le_bytes();
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub const CASING: u32 = rgba(37, 40, 45, 255);

const fn line(color: u32, width: f32, z: i8) -> WayStyle {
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

static THEME: AtomicU8 = AtomicU8::new(0);

pub fn theme() -> Theme {
    if THEME.load(Ordering::Relaxed) == 1 { Theme::Carto } else { Theme::Josm }
}

pub fn set_theme(t: Theme) {
    THEME.store(t as u8, Ordering::Relaxed);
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

fn test(c: &Cond, tags: &[(&str, &str)]) -> bool {
    let v = tags.iter().find(|t| t.0 == c.1).map(|t| t.1);
    let truthy = v.is_some_and(|v| matches!(v, "yes" | "true" | "1"));
    let falsy = v.is_some_and(|v| matches!(v, "no" | "false" | "0"));
    match c.0 {
        0 => v == Some(c.2),
        1 => v.is_some(),
        2 => v.is_none(),
        3 => v != Some(c.2),
        4 => truthy,
        5 => !truthy,
        6 => falsy,
        _ => !falsy,
    }
}

/// The rules of `table` that match, in cascade order. Tables are sorted on the key of their first test.
fn matched(table: &'static [Rule], tags: &[(&str, &str)], closed: bool) -> Vec<&'static Rule> {
    let mut out = Vec::new();
    for &(k, _) in tags {
        let lo = table.partition_point(|r| r.key < k);
        for r in table[lo..].iter().take_while(|r| r.key == k) {
            if (r.kind == Kind::Area || r.closed) && !closed {
                continue;
            }
            if r.conds.iter().all(|c| test(c, tags)) {
                out.push(r);
            }
        }
    }
    out.sort_by_key(|r| r.order);
    out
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
    let mut c = Cascade::default();
    let num = |x: f32| (!x.is_nan()).then_some(x);
    for r in rules {
        if r.color != 0 {
            c.color = r.color;
        }
        if r.fill != 0 {
            c.fill = r.fill;
        }
        if r.casing != 0 {
            c.casing = r.casing;
        }
        c.width = num(r.width).or(c.width);
        if let Some(d) = num(r.dash) {
            c.dash = Some(d);
            c.gap = num(r.gap);
        }
        c.z = num(r.z).or(c.z);
        c.casing_width = num(r.casing_width).or(c.casing_width);
    }
    c
}

fn with_alpha(c: u32, a: u8) -> u32 {
    let [r, g, b, _] = c.to_le_bytes();
    rgba(r, g, b, a)
}

pub fn way_style(ds: &DataSet, w: &Way) -> WayStyle {
    tags_style(ds, &w.tags, w.is_closed())
}

/// Style of a multipolygon relation: its area fill, if its tags describe one.
pub fn multipolygon_fill(ds: &DataSet, tags: &Tags) -> Option<WayStyle> {
    let st = tags_style(ds, tags, true);
    st.fill.is_some().then_some(st)
}

pub fn tags_style(ds: &DataSet, tags: &Tags, closed: bool) -> WayStyle {
    let s = &ds.strings;
    kv_style(tags.0.iter().map(|&(k, v)| (s.str(k), s.str(v))), closed)
}

/// Style from plain key/value pairs (also used for preset previews).
pub fn kv_style<'a>(tags: impl Iterator<Item = (&'a str, &'a str)>, closed: bool) -> WayStyle {
    let tags: Vec<(&str, &str)> = tags.filter(|t| t.0 != "type").collect();
    // area=no makes a closed way a line
    let closed = closed && !tags.iter().any(|t| *t == ("area", "no"));
    match theme() {
        Theme::Josm => josm(&tags, closed),
        Theme::Carto => carto(&tags, closed),
    }
}

fn josm(tags: &[(&str, &str)], closed: bool) -> WayStyle {
    let c = cascade(&matched(crate::josm_style::RULES, tags, closed));
    let building = tags.iter().any(|t| t.0 == "building" || t.0 == "building:part");
    if c.fill != 0 && closed {
        // see-through, so imagery and what lies under stay visible; the outline is the fill colour
        let outline = if c.color != 0 { c.color } else { with_alpha(c.fill, 200) };
        let z = if building { 20 } else { 10 };
        return WayStyle { fill: Some(with_alpha(c.fill, 80)), dash: c.dash.unwrap_or(0.0), gap: c.gap.unwrap_or(0.0), ..line(outline, c.width.unwrap_or(1.0), z) };
    }
    if c.color != 0 {
        let z = (30.0 + c.z.unwrap_or(0.0) * 50.0).clamp(26.0, 120.0) as i8;
        let mut st = WayStyle { dash: c.dash.unwrap_or(0.0), gap: c.gap.unwrap_or(0.0), ..line(c.color, c.width.unwrap_or(1.0), z) };
        // a dark edge keeps the road network readable over fills and footways
        if tags.iter().any(|t| t.0 == "highway") && st.width >= 2.0 && st.dash == 0.0 {
            st.casing = CASING;
            st.casing_width = st.width + 2.0;
        } else if c.casing != 0 {
            st.casing = c.casing;
            st.casing_width = st.width + 2.0 * c.casing_width.unwrap_or(1.0);
        }
        return st;
    }
    if tags.is_empty() {
        line(rgba(120, 120, 125, 255), 1.0, 26)
    } else {
        line(rgba(150, 150, 150, 255), 1.2, 27)
    }
}

fn carto(tags: &[(&str, &str)], closed: bool) -> WayStyle {
    let c = cascade(&matched(crate::carto_style::RULES, tags, closed));
    if c.fill != 0 && closed && tags.contains(&("intermittent", "yes")) {
        // carto stripes intermittent water: 2 pixels of water every 4, what lies under shows between
        return WayStyle { fill: Some(c.fill), pattern: true, ..line(0, 0.0, 16) };
    }
    if c.fill != 0 && closed {
        let z = 10 + ((c.z.unwrap_or(-0.9) + 1.0) * 10.0) as i8;
        return WayStyle { fill: Some(c.fill), ..line(c.color, c.width.unwrap_or(0.0), z) };
    }
    if c.color != 0 {
        let z = (30.0 + c.z.unwrap_or(0.0) * 100.0).clamp(15.0, 120.0) as i8;
        let mut st = WayStyle { dash: c.dash.unwrap_or(0.0), gap: c.gap.unwrap_or(0.0), ..line(c.color, c.width.unwrap_or(1.0), z) };
        if c.casing != 0 {
            st.casing = c.casing;
            st.casing_width = c.casing_width.unwrap_or(st.width);
        }
        // tunnels: paler fill, casing dashed 4,2 (drawn over buildings, as carto's tunnels layer is)
        if tags.iter().any(|t| t.0 == "tunnel" && matches!(t.1, "yes" | "culvert")) {
            let [r, g, b, a] = st.color.to_le_bytes();
            st.color = if (r, g, b) == (255, 255, 255) {
                rgba(242, 242, 242, a)
            } else {
                let up = |x: u8| x + ((255 - x as u32) / 5) as u8;
                rgba(up(r), up(g), up(b), a)
            };
            if tags.iter().any(|t| t.0 == "waterway") {
                st.color = rgba(0xf3, 0xf7, 0xf7, 255);
                st.dash = 4.0;
                st.gap = 2.0;
            }
            st.casing_dash = 4.0;
        }
        return st;
    }
    // what openstreetmap.org does not draw stays invisible here
    line(0, 0.0, 0)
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
    pub max_mpp: f32,
}

pub fn node_style(n: &Node, used_by: u16) -> NodeStyle {
    if theme() == Theme::Carto {
        // no vertices or points on the preview map; points show by their icons
        return NodeStyle { color: 0, size: 0.0, shape: Shape::Square, max_mpp: -1.0 };
    }
    if !n.tags.is_empty() {
        NodeStyle { color: rgba(95, 143, 208, 255), size: 5.0, shape: Shape::Circle, max_mpp: 4.0 }
    } else if used_by >= 2 {
        NodeStyle { color: rgba(216, 195, 74, 255), size: 4.0, shape: Shape::Square, max_mpp: 0.8 }
    } else if used_by == 1 {
        NodeStyle { color: rgba(150, 140, 100, 255), size: 3.0, shape: Shape::Square, max_mpp: 0.3 }
    } else {
        NodeStyle { color: rgba(255, 120, 60, 255), size: 5.0, shape: Shape::Square, max_mpp: 4.0 }
    }
}

pub const SEL: egui::Color32 = egui::Color32::from_rgb(229, 72, 77);
pub const HOVER: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
