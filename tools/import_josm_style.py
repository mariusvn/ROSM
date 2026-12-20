"""Turns JOSM's default map style (resources/styles/standard/elemstyles.mapcss) into crates/app/src/josm_style.rs.

Keeps the way, area and multipolygon rules whose conditions are plain tag tests, and their line and fill properties
(color, width, dashes, fill-color, z-index, casing). Icons, labels, layers (::core_*), eval() and zoom-only rules are left
out: rosm draws those its own way.

Usage: python tools/import_josm_style.py <elemstyles.mapcss>
"""
import re
import sys
from pathlib import Path

OUTPUT_PATH = Path(__file__).resolve().parent.parent / "crates/app/src/josm_style.rs"
# values of JOSM's style settings (setting("...") conditions)
STYLE_SETTINGS = {"hide_icons": True, "shrink_nodes": True, "hide_tagged_waynodes": True, "highway_labels": True, "alt_turn_icons": False, "place_fill_colour": False}
CSS_COLORS = {"red": "ff0000", "white": "ffffff", "black": "000000", "blue": "0000ff", "green": "008000", "yellow": "ffff00", "gray": "808080", "grey": "808080", "orange": "ffa500", "purple": "800080", "pink": "ffc0cb", "brown": "a52a2a", "cyan": "00ffff", "magenta": "ff00ff", "lightgray": "d3d3d3", "darkgray": "a9a9a9"}
# condition ops, mirrored in style.rs (Cond)
EQ, HAS, NOT, NE, TRUE, NOTTRUE, FALSE, NOTFALSE = range(8)


def parse_color(value):
    """6-digit lowercase hex of a MapCSS colour, or None."""
    value = value.strip().strip('"')
    match = re.fullmatch(r"(?:[\w:-]+)?#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})", value)
    if match:
        hex_digits = match.group(1)
        if len(hex_digits) == 3:
            hex_digits = "".join(digit * 2 for digit in hex_digits)
        return hex_digits.lower()
    return CSS_COLORS.get(value.lower())


def unquote(text):
    text = text.strip()
    return text[1:-1] if len(text) >= 2 and text[0] == text[-1] == '"' else text


def parse_condition(condition):
    """One [..] test: (op, key, value), True for a test that always holds, None when unsupported."""
    condition = condition.strip()
    match = re.fullmatch(r'(!?)setting\("(\w+)"\)', condition)
    if match:
        return (STYLE_SETTINGS.get(match.group(2), False) != (match.group(1) == "!")) or None
    token = r'("[^"]+"|[\w:.-]+)'
    if match := re.fullmatch(token + r"\s*!=\s*" + token, condition):
        return (NE, unquote(match.group(1)), unquote(match.group(2)))
    if match := re.fullmatch(token + r"\s*=\s*" + token, condition):
        return (EQ, unquote(match.group(1)), unquote(match.group(2)))
    if match := re.fullmatch(r"(!?)" + token + r"(\?!|\?)?", condition):
        negated, key, truth_test = match.group(1) == "!", unquote(match.group(2)), match.group(3)
        op = {None: (HAS, NOT), "?": (TRUE, NOTTRUE), "?!": (FALSE, NOTFALSE)}[truth_test][negated]
        return (op, key, "")
    return None


def parse_selector(selector):
    """(kind, closed, conditions) or None when the selector is not supported."""
    selector = selector.strip()
    match = re.fullmatch(r"(way|area|relation)(\|z[\d-]+)?((?:\[[^\]]*\])*)((?::\w+)*)(::\w+)?", selector)
    if not match or match.group(5) or match.group(2):
        return None
    pseudo_classes = [pseudo for pseudo in match.group(4).split(":") if pseudo]
    if any(pseudo != "closed" for pseudo in pseudo_classes):
        return None
    conditions = []
    for condition_text in re.findall(r"\[([^\]]*)\]", match.group(3)):
        condition = parse_condition(condition_text)
        if condition is None:
            return None
        if condition is not True:
            conditions.append(condition)
    kind = match.group(1)
    if kind == "relation":
        if (EQ, "type", "multipolygon") not in conditions:
            return None
        conditions.remove((EQ, "type", "multipolygon"))
        kind = "area"
    if not any(op in (EQ, HAS, TRUE) for op, _, _ in conditions):
        return None
    return kind, "closed" in pseudo_classes, conditions


def parse_properties(body):
    properties = {}
    for declaration in body.split(";"):
        if ":" not in declaration:
            continue
        name, value = (part.strip() for part in declaration.split(":", 1))
        if "eval(" in value or "prop(" in value:
            continue
        if name in ("color", "fill-color", "casing-color"):
            color = parse_color(value)
            if color:
                properties[name] = color
        elif name in ("width", "casing-width", "z-index", "fill-opacity", "opacity"):
            if re.fullmatch(r"-?\d+(\.\d+)?", value):
                properties[name] = float(value)
        elif name == "dashes":
            numbers = [float(number) for number in re.findall(r"\d+(?:\.\d+)?", value)]
            properties[name] = numbers[0] if numbers and value.strip() != "none" else 0.0
            if len(numbers) > 1:
                properties["gap"] = numbers[1]
    return properties


def main(mapcss_path):
    text = re.sub(r"/\*.*?\*/", "", Path(mapcss_path).read_text(encoding="utf-8"), flags=re.S)
    rules = []
    for selectors, body in re.findall(r"([^{}]+)\{([^{}]*)\}", text):
        properties = parse_properties(body)
        if not properties:
            continue
        for selector_text in selectors.split(","):
            selector = parse_selector(selector_text)
            if selector:
                rules.append((selector, properties))
    # index on the first positive test, so lookups start from a tag the object has
    rows = []
    for order, ((kind, closed, conditions), properties) in enumerate(rules):
        lead = next(index for index, condition in enumerate(conditions) if condition[0] in (EQ, HAS, TRUE))
        conditions = [conditions[lead]] + conditions[:lead] + conditions[lead + 1:]
        rows.append((conditions[0][1], order, kind, closed, conditions, properties))
    rows.sort(key=lambda row: (row[0], row[1]))

    def rust_string(text):
        return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'

    def rust_color(hex_digits, alpha=255):
        return f"rgba(0x{hex_digits[0:2]}, 0x{hex_digits[2:4]}, 0x{hex_digits[4:6]}, {alpha})" if hex_digits else "0"

    def rust_float(value):
        return "f32::NAN" if value is None else f"{float(value)!r}"

    lines = [
        "// Generated by tools/import_josm_style.py from JOSM's elemstyles.mapcss (GPL-2.0-or-later, JOSM contributors). Do not edit.",
        "use crate::style::{rgba, Cond, Kind, Rule};",
        "",
        "#[rustfmt::skip]",
        "pub static RULES: &[Rule] = &[",
    ]
    for key, order, kind, closed, conditions, properties in rows:
        rust_conditions = ", ".join(f"Cond({op}, {rust_string(condition_key)}, {rust_string(condition_value)})" for op, condition_key, condition_value in conditions)
        fill = properties.get("fill-color")
        alpha = int(round(255 * properties["fill-opacity"])) if "fill-opacity" in properties else 255
        lines.append(
            f"    Rule {{ key: {rust_string(key)}, order: {order}, kind: Kind::{kind.capitalize()}, closed: {str(closed).lower()}, conds: &[{rust_conditions}], "
            f"color: {rust_color(properties.get('color'))}, width: {rust_float(properties.get('width'))}, fill: {rust_color(fill, alpha)}, dash: {rust_float(properties.get('dashes'))}, gap: {rust_float(properties.get('gap'))}, "
            f"z: {rust_float(properties.get('z-index'))}, casing_width: {rust_float(properties.get('casing-width'))}, casing: {rust_color(properties.get('casing-color'))} }},"
        )
    lines.append("];")
    OUTPUT_PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    keys = sorted({row[0] for row in rows})
    print(f"{len(rows)} rules on {len(keys)} keys -> {OUTPUT_PATH}")


if __name__ == "__main__":
    main(sys.argv[1])
