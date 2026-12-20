//! Simple 3D Buildings tag reading: lengths, colours, materials, roof shapes (port of josm-3d-buildings S3db).

/// Wiki Key:roof:shape: 3 m per level.
pub const LEVEL: f64 = 3.0;
/// Most renderers: 2 levels when nothing is tagged.
pub const DEFAULT_WALLS: f64 = 6.0;

pub const DEFAULT_WALL: u32 = 0xE6DFD2;
pub const DEFAULT_PITCHED_ROOF: u32 = 0xC8643B;
pub const DEFAULT_FLAT_ROOF: u32 = 0xA9A9A6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof {
    Flat,
    Skillion,
    Gabled,
    Saltbox,
    HalfHipped,
    SideHipped,
    Hipped,
    Pyramidal,
    Gambrel,
    Mansard,
    Round,
    Dome,
    Onion,
    Cone,
}

/// The roof a roof:shape value draws (deprecated and de facto values mapped as renderers do; unknown: flat).
pub fn shape(value: Option<&str>) -> Roof {
    match value.unwrap_or("flat") {
        "flat" | "many" => Roof::Flat,
        "skillion" | "lean_to" | "shed" | "monopitch" | "sloped" => Roof::Skillion,
        "gabled" | "pitched" | "gabled_height_moved" | "crosspitched" => Roof::Gabled,
        "saltbox" => Roof::Saltbox,
        "half-hipped" | "side_half-hipped" => Roof::HalfHipped,
        "side_hipped" => Roof::SideHipped,
        "hipped" | "equal_hipped" => Roof::Hipped,
        "pyramidal" => Roof::Pyramidal,
        "gambrel" => Roof::Gambrel,
        "mansard" => Roof::Mansard,
        "round" => Roof::Round,
        "dome" => Roof::Dome,
        "onion" => Roof::Onion,
        "cone" => Roof::Cone,
        _ => Roof::Flat,
    }
}

/// A length in metres (units: m, ft, ', yd, feet+inches 12'6"), NaN when absent or unreadable.
pub fn length(value: Option<&str>) -> f64 {
    let Some(value) = value else { return f64::NAN };
    let text = value.trim().to_lowercase();
    if let Some((feet, inches)) = text.strip_suffix('"').and_then(|rest| rest.split_once('\'')) {
        if let (Ok(feet), Ok(inches)) = (feet.trim().parse::<f64>(), inches.trim().parse::<f64>()) {
            return feet * 0.3048 + inches * 0.0254;
        }
    }
    let (number_text, unit) = match text.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')) {
        Some(unit_start) => (&text[..unit_start], text[unit_start..].trim()),
        None => (&text[..], ""),
    };
    let Ok(amount) = number_text.trim().parse::<f64>() else { return f64::NAN };
    match unit {
        "" | "m" => amount,
        "yd" => amount * 0.9144,
        "ft" | "'" | "feet" => amount * 0.3048,
        _ => f64::NAN,
    }
}

pub fn number(value: Option<&str>) -> f64 {
    value.and_then(|text| text.trim().parse().ok()).unwrap_or(f64::NAN)
}

const COMPASS_POINTS: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

/// roof:direction as a compass bearing in degrees (where the main slope faces), NaN otherwise.
pub fn direction(value: Option<&str>) -> f64 {
    let Some(value) = value else { return f64::NAN };
    let upper = value.trim().to_uppercase();
    match COMPASS_POINTS.iter().position(|point| *point == upper) {
        Some(index) => index as f64 * 22.5,
        None => number(Some(&upper)),
    }
}

const CSS_COLOUR_NAMES: &[(&str, u32)] = &[
    ("black", 0x000000), ("white", 0xffffff), ("grey", 0x808080), ("gray", 0x808080), ("silver", 0xc0c0c0), ("maroon", 0x800000),
    ("red", 0xff0000), ("olive", 0x808000), ("yellow", 0xffff00), ("green", 0x008000), ("lime", 0x00ff00), ("teal", 0x008080),
    ("aqua", 0x00ffff), ("cyan", 0x00ffff), ("navy", 0x000080), ("blue", 0x0000ff), ("purple", 0x800080), ("fuchsia", 0xff00ff), ("magenta", 0xff00ff),
    ("darkgrey", 0xa9a9a9), ("darkgray", 0xa9a9a9), ("lightgrey", 0xd3d3d3), ("lightgray", 0xd3d3d3), ("dimgrey", 0x696969), ("dimgray", 0x696969),
    ("gainsboro", 0xdcdcdc), ("whitesmoke", 0xf5f5f5), ("slategrey", 0x708090), ("slategray", 0x708090), ("darkslategrey", 0x2f4f4f), ("darkslategray", 0x2f4f4f),
    ("brown", 0xa52a2a), ("beige", 0xf5f5dc), ("tan", 0xd2b48c), ("orange", 0xffa500), ("darkorange", 0xff8c00), ("pink", 0xffc0cb), ("gold", 0xffd700),
    ("darkred", 0x8b0000), ("darkgreen", 0x006400), ("darkblue", 0x00008b), ("lightblue", 0xadd8e6), ("skyblue", 0x87ceeb), ("steelblue", 0x4682b4),
    ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("darkkhaki", 0xbdb76b), ("wheat", 0xf5deb3), ("sienna", 0xa0522d), ("saddlebrown", 0x8b4513), ("chocolate", 0xd2691e),
    ("peru", 0xcd853f), ("burlywood", 0xdeb887), ("rosybrown", 0xbc8f8f), ("crimson", 0xdc143c), ("firebrick", 0xb22222), ("coral", 0xff7f50), ("salmon", 0xfa8072),
    ("tomato", 0xff6347), ("orangered", 0xff4500), ("goldenrod", 0xdaa520), ("indigo", 0x4b0082), ("violet", 0xee82ee), ("lavender", 0xe6e6fa), ("turquoise", 0x40e0d0),
    ("seagreen", 0x2e8b57), ("forestgreen", 0x228b22), ("olivedrab", 0x6b8e23), ("darkolivegreen", 0x556b2f), ("lightgreen", 0x90ee90),
    ("linen", 0xfaf0e6), ("antiquewhite", 0xfaebd7), ("bisque", 0xffe4c4), ("moccasin", 0xffe4b5), ("navajowhite", 0xffdead),
    ("lightyellow", 0xffffe0), ("lemonchiffon", 0xfffacd), ("rebeccapurple", 0x663399),
];

/// RGB from #rgb, #rrggbb or a CSS name; None when absent or unreadable.
pub fn colour(value: Option<&str>) -> Option<u32> {
    let text = value?.trim().to_lowercase();
    if let Some(hex_digits) = text.strip_prefix('#') {
        return match hex_digits.len() {
            6 => u32::from_str_radix(hex_digits, 16).ok(),
            3 => {
                let digits: Vec<u32> = hex_digits.chars().filter_map(|c| c.to_digit(16)).collect();
                (digits.len() == 3).then(|| (digits[0] * 17) << 16 | (digits[1] * 17) << 8 | digits[2] * 17)
            }
            _ => None,
        };
    }
    let name: String = text.chars().filter(|&c| c != ' ' && c != '_').collect();
    CSS_COLOUR_NAMES.iter().find(|(css_name, _)| *css_name == name).map(|(_, rgb)| *rgb)
}

pub fn wall_material(material: Option<&str>) -> Option<u32> {
    Some(match material? {
        "brick" => 0xB9654A,
        "stone" | "sandstone" | "limestone" | "granite" | "marble" => 0xE3D5BC,
        "concrete" | "reinforced_concrete" => 0xCFCBC3,
        "glass" | "mirror" => 0xA9BDCC,
        "wood" | "timber_framing" => 0xB58B62,
        "metal" | "steel" | "metal_plates" => 0xAEB4BA,
        "plaster" | "render" => 0xEFE6D6,
        _ => return None,
    })
}

pub fn roof_material(material: Option<&str>) -> Option<u32> {
    Some(match material? {
        "roof_tiles" | "tile" | "tiles" => 0xC8643B,
        "slate" => 0x5E6570,
        "metal" | "tin" | "metal_sheet" => 0x9AA2AA,
        "copper" => 0x6EBE9F,
        "tar_paper" => 0x808080,
        "concrete" => 0xB0AEA8,
        "eternit" => 0x9C9C9C,
        "glass" => 0xA9BDCC,
        "grass" | "plants" => 0x469536,
        "thatch" => 0xB69A5E,
        "wood" => 0x8B6A45,
        "stone" => 0x8E8A80,
        "gravel" => 0xB6B7B6,
        "asphalt" => 0x55575A,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(length(Some("12")), 12.0);
        assert_eq!(length(Some("12.5 m")), 12.5);
        assert!((length(Some("10 ft")) - 3.048).abs() < 1e-9);
        assert!((length(Some("12'6\"")) - (12.0 * 0.3048 + 6.0 * 0.0254)).abs() < 1e-9);
        assert!(length(Some("tall")).is_nan());
        assert_eq!(direction(Some("SE")), 135.0);
        assert_eq!(direction(Some("200")), 200.0);
        assert_eq!(colour(Some("#abc")), Some(0xaabbcc));
        assert_eq!(colour(Some("Light Grey")), Some(0xd3d3d3));
        assert_eq!(shape(Some("pitched")), Roof::Gabled);
    }
}
