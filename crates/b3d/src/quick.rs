//! Keyboard shorthand for 3D tags, French or English (port of josm-3d-buildings QuickInput):
//! "12m 4n gabled NE tuile", "min3 t2.5 croupe ardoise toit#5e6570".
//! 12m height · 4n / 4niv levels · min3 min_height · t2.5 / toit2.5 roof:height · 30° pitch (roof:height per
//! building, computed by the caller) · shape · compass point or dir135 · material · #colour / toit#colour ·
//! along / across · part.
//! The French words are typed input, not UI text: they are parsed in every interface language.

use crate::s3db::Roof;

#[derive(Default, Debug, PartialEq)]
pub struct Quick {
    pub tags: Vec<(String, String)>,
    pub unknown: Vec<String>,
    /// A pitch in degrees, to be turned into roof:height for each building.
    pub angle: Option<f64>,
}

impl Quick {
    fn set_tag(&mut self, key: &str, value: String) {
        self.tags.retain(|(existing_key, _)| existing_key != key);
        self.tags.push((key.to_string(), value));
    }
}

/// (roof:shape value, shape, English UI label). Display the label through `i18n::translate`.
pub const SHAPES: [(&str, Roof, &str); 14] = [
    ("flat", Roof::Flat, "Flat"),
    ("skillion", Roof::Skillion, "Skillion"),
    ("gabled", Roof::Gabled, "Gabled"),
    ("hipped", Roof::Hipped, "Hipped"),
    ("half-hipped", Roof::HalfHipped, "Half-hipped"),
    ("side_hipped", Roof::SideHipped, "Side-hipped"),
    ("saltbox", Roof::Saltbox, "Saltbox"),
    ("pyramidal", Roof::Pyramidal, "Pyramidal"),
    ("gambrel", Roof::Gambrel, "Gambrel"),
    ("mansard", Roof::Mansard, "Mansard"),
    ("round", Roof::Round, "Round"),
    ("dome", Roof::Dome, "Dome"),
    ("onion", Roof::Onion, "Onion"),
    ("cone", Roof::Cone, "Cone"),
];

/// French words typed in the shorthand -> roof:shape value.
const FRENCH_SHAPE_WORDS: &[(&str, &str)] = &[
    ("plat", "flat"), ("terrasse", "flat"), ("appentis", "skillion"), ("monopente", "skillion"), ("2pans", "gabled"),
    ("deuxpans", "gabled"), ("pignon", "gabled"), ("croupe", "hipped"), ("4pans", "hipped"), ("demicroupe", "half-hipped"),
    ("demi-croupe", "half-hipped"), ("pyramide", "pyramidal"), ("mansarde", "mansard"), ("brise", "gambrel"), ("brisé", "gambrel"),
    ("dôme", "dome"), ("coupole", "dome"), ("bulbe", "onion"), ("oignon", "onion"), ("voute", "round"), ("voûte", "round"),
    ("berceau", "round"), ("cône", "cone"),
];

/// (typed word, tag key, tag value).
const MATERIAL_WORDS: &[(&str, &str, &str)] = &[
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

/// English compass points, then the French ones that differ (O = ouest = west).
const COMPASS_POINTS: [&str; 23] = ["n", "nne", "ne", "ene", "e", "ese", "se", "sse", "s", "ssw", "sw", "wsw", "w", "wnw", "nw", "nnw", "nno", "no", "ono", "o", "oso", "so", "sso"];

/// A length as OSM wants it: "12", "2.5" (no trailing zeros).
pub fn fmt(value: f64) -> String {
    let text = format!("{:.2}", value);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A number starting with a digit; accepts a decimal comma.
fn parse_number(text: &str) -> Option<f64> {
    if !text.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    text.replace(',', ".").parse().ok().filter(|value: &f64| value.is_finite())
}

/// `token` without one of the prefixes, if it starts with one.
fn strip_any_prefix<'a>(token: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes.iter().find_map(|prefix| token.strip_prefix(prefix))
}

/// "#abc" or "#aabbcc" as "#aabbcc".
fn expand_hex_colour(text: &str) -> Option<String> {
    let hex_digits = text.strip_prefix('#')?;
    if !hex_digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex_digits.len() {
        6 => Some(format!("#{hex_digits}")),
        3 => Some(format!("#{}", hex_digits.chars().flat_map(|c| [c, c]).collect::<String>())),
        _ => None,
    }
}

pub fn parse(text: &str) -> Quick {
    let mut result = Quick::default();
    for raw_token in text.split(|c: char| c.is_whitespace() || c == ';').filter(|token| !token.is_empty()) {
        let token = raw_token.to_lowercase();
        let token = token.trim_end_matches(',');
        if let Some(height) = token.strip_suffix('m').and_then(parse_number) {
            result.set_tag("height", fmt(height));
        } else if let Some(level_count) = parse_levels(token) {
            result.set_tag("building:levels", level_count);
        } else if let Some(min_height) = strip_any_prefix(token, &["min", "base"]).and_then(|rest| parse_number(rest.trim_end_matches('m'))) {
            result.set_tag("min_height", fmt(min_height));
        } else if let Some(roof_height) = strip_any_prefix(token, &["toit", "roof", "t", "r"]).and_then(|rest| parse_number(rest.trim_end_matches('m'))) {
            result.set_tag("roof:height", fmt(roof_height));
        } else if let Some(pitch) = token.strip_suffix('°').or_else(|| token.strip_suffix("deg")).and_then(parse_number) {
            result.angle = Some(pitch);
        } else if let Some(shape) = SHAPES
            .iter()
            .find(|(value, _, _)| *value == token)
            .map(|(value, _, _)| *value)
            .or_else(|| FRENCH_SHAPE_WORDS.iter().find(|(word, _)| *word == token).map(|(_, value)| *value))
        {
            result.set_tag("roof:shape", shape.to_string());
        } else if let Some((_, key, value)) = MATERIAL_WORDS.iter().find(|(word, _, _)| *word == token) {
            result.set_tag(key, value.to_string());
        } else if matches!(token, "along" | "long" | "le-long") {
            result.set_tag("roof:orientation", "along".into());
        } else if matches!(token, "across" | "travers") {
            result.set_tag("roof:orientation", "across".into());
        } else if COMPASS_POINTS.contains(&token) {
            result.set_tag("roof:direction", token.to_uppercase().replace('O', "W"));
        } else if let Some(degrees) = token.strip_prefix("dir").and_then(parse_number) {
            result.set_tag("roof:direction", fmt(degrees));
        } else if let Some((is_roof, colour)) = parse_colour(token) {
            result.set_tag(if is_roof { "roof:colour" } else { "building:colour" }, colour);
        } else if matches!(token, "part" | "partie") {
            result.set_tag("building:part", "yes".into());
        } else {
            result.unknown.push(raw_token.to_string());
        }
    }
    result
}

/// "4n", "4niv", "5étages", "3levels"… -> "4".
fn parse_levels(token: &str) -> Option<String> {
    let unit_start = token.find(|c: char| !c.is_ascii_digit())?;
    let (count, unit) = token.split_at(unit_start);
    let is_level_unit = matches!(unit, "n" | "niv" | "niveau" | "niveaux" | "l" | "lv" | "level" | "levels" | "et" | "etage" | "etages" | "étage" | "étages");
    (unit_start > 0 && is_level_unit).then(|| count.to_string())
}

/// (is roof colour, #rrggbb) from "#abc", "toit#abc", "mur:#aabbcc", "roof=#abc".
fn parse_colour(token: &str) -> Option<(bool, String)> {
    let (prefix, colour) = token.split_at(token.find('#')?);
    let is_roof = match prefix.trim_end_matches([':', '=']) {
        "" | "mur" | "murs" | "wall" | "walls" => false,
        "toit" | "roof" => true,
        _ => return None,
    };
    Some((is_roof, expand_hex_colour(colour)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag_pairs(quick: &Quick) -> Vec<(&str, &str)> {
        quick.tags.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect()
    }

    #[test]
    fn parses_shorthand() {
        let quick = parse("12m 4n gabled NE tuile");
        assert_eq!(tag_pairs(&quick), [("height", "12"), ("building:levels", "4"), ("roof:shape", "gabled"), ("roof:direction", "NE"), ("roof:material", "roof_tiles")]);
        let quick = parse("min3 t2,5 croupe ardoise toit#5e6570 #abc 30° SO part bidule");
        assert_eq!(
            tag_pairs(&quick),
            [("min_height", "3"), ("roof:height", "2.5"), ("roof:shape", "hipped"), ("roof:material", "slate"), ("roof:colour", "#5e6570"), ("building:colour", "#aabbcc"), ("roof:direction", "SW"), ("building:part", "yes")]
        );
        assert_eq!(quick.angle, Some(30.0));
        assert_eq!(quick.unknown, ["bidule"]);
        // the last value of a key wins; "5étages" are levels, "t" alone is unknown
        assert_eq!(tag_pairs(&parse("plat 5étages 3m 4m")), [("roof:shape", "flat"), ("building:levels", "5"), ("height", "4")]);
        assert_eq!(parse("t").unknown, ["t"]);
        assert_eq!(fmt(12.0), "12");
        assert_eq!(fmt(2.50), "2.5");
    }
}
