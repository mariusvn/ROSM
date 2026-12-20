//! Keyboard shorthand for 3D tags, French or English (port of josm-3d-buildings QuickInput):
//! "12m 4n gabled NE tuile", "min3 t2.5 croupe ardoise toit#5e6570".
//! 12m height · 4n / 4niv levels · min3 min_height · t2.5 / toit2.5 roof:height · 30° pitch (roof:height per
//! building, computed by the caller) · shape · compass point or dir135 · material · #colour / toit#colour ·
//! along / across · part.

use crate::s3db::Roof;

#[derive(Default, Debug, PartialEq)]
pub struct Quick {
    pub tags: Vec<(String, String)>,
    pub unknown: Vec<String>,
    /// A pitch in degrees, to be turned into roof:height for each building.
    pub angle: Option<f64>,
}

impl Quick {
    fn put(&mut self, k: &str, v: String) {
        self.tags.retain(|t| t.0 != k);
        self.tags.push((k.to_string(), v));
    }
}

pub const SHAPES: [(&str, Roof, &str); 14] = [
    ("flat", Roof::Flat, "Plat"),
    ("skillion", Roof::Skillion, "Appentis"),
    ("gabled", Roof::Gabled, "Deux pans"),
    ("hipped", Roof::Hipped, "Croupe"),
    ("half-hipped", Roof::HalfHipped, "Demi-croupe"),
    ("side_hipped", Roof::SideHipped, "Croupe d'un côté"),
    ("saltbox", Roof::Saltbox, "Saltbox"),
    ("pyramidal", Roof::Pyramidal, "Pyramide"),
    ("gambrel", Roof::Gambrel, "Brisé"),
    ("mansard", Roof::Mansard, "Mansarde"),
    ("round", Roof::Round, "Voûte"),
    ("dome", Roof::Dome, "Dôme"),
    ("onion", Roof::Onion, "Bulbe"),
    ("cone", Roof::Cone, "Cône"),
];

const FR_SHAPES: &[(&str, &str)] = &[
    ("plat", "flat"), ("terrasse", "flat"), ("appentis", "skillion"), ("monopente", "skillion"), ("2pans", "gabled"),
    ("deuxpans", "gabled"), ("pignon", "gabled"), ("croupe", "hipped"), ("4pans", "hipped"), ("demicroupe", "half-hipped"),
    ("demi-croupe", "half-hipped"), ("pyramide", "pyramidal"), ("mansarde", "mansard"), ("brise", "gambrel"), ("brisé", "gambrel"),
    ("dôme", "dome"), ("coupole", "dome"), ("bulbe", "onion"), ("oignon", "onion"), ("voute", "round"), ("voûte", "round"),
    ("berceau", "round"), ("cône", "cone"),
];

const MATERIALS: &[(&str, &str, &str)] = &[
    ("tuile", "roof:material", "roof_tiles"), ("tuiles", "roof:material", "roof_tiles"), ("tiles", "roof:material", "roof_tiles"),
    ("ardoise", "roof:material", "slate"), ("slate", "roof:material", "slate"), ("zinc", "roof:material", "metal"),
    ("tole", "roof:material", "metal"), ("tôle", "roof:material", "metal"), ("cuivre", "roof:material", "copper"),
    ("copper", "roof:material", "copper"), ("goudron", "roof:material", "tar_paper"), ("vegetal", "roof:material", "grass"),
    ("végétal", "roof:material", "grass"), ("chaume", "roof:material", "thatch"), ("thatch", "roof:material", "thatch"),
    ("pierre", "building:material", "stone"), ("stone", "building:material", "stone"), ("brique", "building:material", "brick"),
    ("brick", "building:material", "brick"), ("enduit", "building:material", "plaster"), ("crepi", "building:material", "plaster"),
    ("crépi", "building:material", "plaster"), ("plaster", "building:material", "plaster"), ("beton", "building:material", "concrete"),
    ("béton", "building:material", "concrete"), ("concrete", "building:material", "concrete"), ("verre", "building:material", "glass"),
    ("glass", "building:material", "glass"), ("bois", "building:material", "wood"), ("wood", "building:material", "wood"),
    ("colombage", "building:material", "timber_framing"),
];

const COMPASS: [&str; 23] = ["n", "nne", "ne", "ene", "e", "ese", "se", "sse", "s", "ssw", "sw", "wsw", "w", "wnw", "nw", "nnw", "nno", "no", "ono", "o", "oso", "so", "sso"];

/// A length as OSM wants it: "12", "2.5" (no trailing zeros).
pub fn fmt(v: f64) -> String {
    let s = format!("{:.2}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn number(s: &str) -> Option<f64> {
    if s.is_empty() || !s.chars().next().unwrap().is_ascii_digit() {
        return None;
    }
    s.replace(',', ".").parse().ok().filter(|v: &f64| v.is_finite())
}

/// `t` without one of the prefixes, if it starts with one.
fn after<'a>(t: &'a str, pre: &[&str]) -> Option<&'a str> {
    pre.iter().find_map(|p| t.strip_prefix(p))
}

fn hex(s: &str) -> Option<String> {
    let h = s.strip_prefix('#')?;
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match h.len() {
        6 => Some(format!("#{h}")),
        3 => Some(format!("#{}", h.chars().flat_map(|c| [c, c]).collect::<String>())),
        _ => None,
    }
}

pub fn parse(text: &str) -> Quick {
    let mut r = Quick::default();
    for raw in text.split(|c: char| c.is_whitespace() || c == ';').filter(|s| !s.is_empty()) {
        let t = raw.to_lowercase();
        let t = t.trim_end_matches(',');
        if let Some(v) = t.strip_suffix('m').and_then(number) {
            r.put("height", fmt(v));
        } else if let Some(n) = levels(t) {
            r.put("building:levels", n);
        } else if let Some(v) = after(t, &["min", "base"]).and_then(|s| number(s.trim_end_matches('m'))) {
            r.put("min_height", fmt(v));
        } else if let Some(v) = after(t, &["toit", "roof", "t", "r"]).and_then(|s| number(s.trim_end_matches('m'))) {
            r.put("roof:height", fmt(v));
        } else if let Some(v) = t.strip_suffix('°').or_else(|| t.strip_suffix("deg")).and_then(number) {
            r.angle = Some(v);
        } else if let Some(s) = SHAPES.iter().find(|s| s.0 == t).map(|s| s.0).or_else(|| FR_SHAPES.iter().find(|s| s.0 == t).map(|s| s.1)) {
            r.put("roof:shape", s.to_string());
        } else if let Some(m) = MATERIALS.iter().find(|m| m.0 == t) {
            r.put(m.1, m.2.to_string());
        } else if matches!(t, "along" | "long" | "le-long") {
            r.put("roof:orientation", "along".into());
        } else if matches!(t, "across" | "travers") {
            r.put("roof:orientation", "across".into());
        } else if COMPASS.contains(&t) {
            // French O(uest) is W
            r.put("roof:direction", t.to_uppercase().replace('O', "W"));
        } else if let Some(v) = t.strip_prefix("dir").and_then(number) {
            r.put("roof:direction", fmt(v));
        } else if let Some((roof, c)) = colour(t) {
            r.put(if roof { "roof:colour" } else { "building:colour" }, c);
        } else if matches!(t, "part" | "partie") {
            r.put("building:part", "yes".into());
        } else {
            r.unknown.push(raw.to_string());
        }
    }
    r
}

fn levels(t: &str) -> Option<String> {
    let k = t.find(|c: char| !c.is_ascii_digit())?;
    let (n, unit) = t.split_at(k);
    let ok = matches!(unit, "n" | "niv" | "niveau" | "niveaux" | "l" | "lv" | "level" | "levels" | "et" | "etage" | "etages" | "étage" | "étages");
    (k > 0 && ok).then(|| n.to_string())
}

/// (roof?, #rrggbb) from "#abc", "toit#abc", "mur:#aabbcc", "roof=#abc".
fn colour(t: &str) -> Option<(bool, String)> {
    let (pre, c) = t.split_at(t.find('#')?);
    let pre = pre.trim_end_matches([':', '=']);
    let roof = match pre {
        "" | "mur" | "murs" | "wall" | "walls" => false,
        "toit" | "roof" => true,
        _ => return None,
    };
    Some((roof, hex(c)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(q: &Quick) -> Vec<(&str, &str)> {
        q.tags.iter().map(|t| (t.0.as_str(), t.1.as_str())).collect()
    }

    #[test]
    fn parses_shorthand() {
        let q = parse("12m 4n gabled NE tuile");
        assert_eq!(tags(&q), [("height", "12"), ("building:levels", "4"), ("roof:shape", "gabled"), ("roof:direction", "NE"), ("roof:material", "roof_tiles")]);
        let q = parse("min3 t2,5 croupe ardoise toit#5e6570 #abc 30° SO part bidule");
        assert_eq!(
            tags(&q),
            [("min_height", "3"), ("roof:height", "2.5"), ("roof:shape", "hipped"), ("roof:material", "slate"), ("roof:colour", "#5e6570"), ("building:colour", "#aabbcc"), ("roof:direction", "SW"), ("building:part", "yes")]
        );
        assert_eq!(q.angle, Some(30.0));
        assert_eq!(q.unknown, ["bidule"]);
        // the last value of a key wins; "5étages" are levels, "t" alone is unknown
        assert_eq!(tags(&parse("plat 5étages 3m 4m")), [("roof:shape", "flat"), ("building:levels", "5"), ("height", "4")]);
        assert_eq!(parse("t").unknown, ["t"]);
        assert_eq!(fmt(12.0), "12");
        assert_eq!(fmt(2.50), "2.5");
    }
}
