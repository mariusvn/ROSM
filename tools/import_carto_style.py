"""Turns openstreetmap-carto's colours and road widths into crates/app/src/carto_style.rs, the rules of rosm's
"OSM Carto" preview theme.

Reads the @variables and the `[feature = 'key_value']` blocks of style/*.mss (first polygon-fill, line-color,
line-width of each block, with darken()/lighten()/saturate() worked out) and the z17 road widths of
line-widths.yaml. Road widths are stored negative: pixels at z17, scaled with the zoom by the renderer.

Usage: python tools/import_carto_style.py <openstreetmap-carto checkout>
"""
import colorsys
import re
import sys
from pathlib import Path

import yaml

OUTPUT_PATH = Path(__file__).resolve().parent.parent / "crates/app/src/carto_style.rs"
# OSM keys carto prefixes feature names with ("landuse_forest" -> landuse=forest)
FEATURE_KEYS = ["man_made", "landuse", "leisure", "natural", "amenity", "tourism", "power", "military", "aeroway", "highway", "railway",
                "shop", "boundary", "place", "building", "waterway", "healthcare", "golf", "wetland", "barrier", "historic", "office",
                "aerialway", "emergency", "craft", "club", "sport", "landcover", "water", "route", "attraction", "advertising"]
CSS_COLORS = {"salmon": "fa8072", "blue": "0000ff", "green": "008000", "white": "ffffff", "black": "000000", "red": "ff0000",
              "grey": "808080", "gray": "808080", "brown": "a52a2a", "orange": "ffa500", "purple": "800080", "yellow": "ffff00"}


class Colors:
    def __init__(self, text):
        self.raw_variables = dict(re.findall(r"^@([\w-]+):\s*([^;]+);", text, flags=re.M))
        self.resolved_variables = {}

    def eval(self, expression):
        """(r, g, b, a) in 0..1, or None."""
        expression = expression.split("//")[0].strip()
        if match := re.fullmatch(r"#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})", expression):
            hex_digits = match.group(1)
            hex_digits = "".join(digit * 2 for digit in hex_digits) if len(hex_digits) == 3 else hex_digits
            return tuple(int(hex_digits[i:i + 2], 16) / 255 for i in (0, 2, 4)) + (1.0,)
        if expression in CSS_COLORS:
            return self.eval("#" + CSS_COLORS[expression])
        if match := re.fullmatch(r"@([\w-]+)", expression):
            name = match.group(1)
            if name not in self.resolved_variables:
                # None first, so a variable defined through itself ends instead of recursing forever
                self.resolved_variables[name] = None
                self.resolved_variables[name] = self.eval(self.raw_variables[name]) if name in self.raw_variables else None
            return self.resolved_variables[name]
        if match := re.fullmatch(r"rgba\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*([\d.]+)\s*\)", expression):
            return tuple(int(match.group(i)) / 255 for i in (1, 2, 3)) + (float(match.group(4)),)
        if match := re.fullmatch(r"(darken|lighten|saturate|desaturate)\((.+),\s*([\d.]+)%\)", expression):
            color = self.eval(match.group(2))
            if color is None:
                return None
            hue, lightness, saturation = colorsys.rgb_to_hls(*color[:3])
            amount = float(match.group(3)) / 100
            function = match.group(1)
            if function == "darken":
                lightness = max(0, lightness - amount)
            elif function == "lighten":
                lightness = min(1, lightness + amount)
            elif function == "saturate":
                saturation = min(1, saturation + amount)
            else:
                saturation = max(0, saturation - amount)
            return colorsys.hls_to_rgb(hue, lightness, saturation) + (color[3],)
        return None


def feature_blocks(text):
    """(features of the selector, block body, selector) for every block whose selector names features."""
    blocks = []
    search_from = 0
    while (open_brace := text.find("{", search_from)) >= 0:
        selector_start = max(text.rfind(";", 0, open_brace), text.rfind("}", 0, open_brace), text.rfind("{", 0, open_brace)) + 1
        selector = text[selector_start:open_brace]
        depth, end = 1, open_brace + 1
        while depth and end < len(text):
            depth += {"{": 1, "}": -1}.get(text[end], 0)
            end += 1
        features = re.findall(r"\[feature\s*=\s*'([\w:]+)'\]", selector)
        if features:
            blocks.append((features, text[open_brace + 1:end - 1], selector))
        search_from = open_brace + 1
    return blocks


def split_feature(feature):
    """("landuse", "forest") for "landuse_forest", None when no known key prefixes it."""
    for key in sorted(FEATURE_KEYS, key=len, reverse=True):
        if feature.startswith(key + "_"):
            return key, feature[len(key) + 1:]
    return None


def main(carto_checkout):
    carto_checkout = Path(carto_checkout)
    style_texts = {path.name: re.sub(r"/\*.*?\*/", "", path.read_text(encoding="utf-8"), flags=re.S) for path in sorted((carto_checkout / "style").glob("*.mss"))}
    colors = Colors("\n".join(style_texts.values()))
    line_widths = yaml.safe_load((carto_checkout / "line-widths.yaml").read_text(encoding="utf-8"))

    def zoom_table(progression):
        """Pixel width at each zoom 0..20 from a {zoom: width} progression (a step function)."""
        if isinstance(progression, str):
            progression = line_widths["progressions"][progression]
        table, current_width = [], 0.0
        for zoom in range(21):
            current_width = progression.get(zoom, current_width)
            table.append(float(current_width))
        return table

    width_rows = []  # width tables; rules refer to row i as width -(i + 1)

    def add_width_row(table):
        width_rows.append([round(width, 3) for width in table])
        return -float(len(width_rows))

    def road_class(name):
        road_class_value = line_widths["classes"].get(name)
        return road_class(road_class_value) if isinstance(road_class_value, str) else road_class_value

    rules = {}  # (key, value) -> properties
    # areas: the last fill of a block is its highest-zoom one; landcover outlines likewise
    for file_name in ["landcover.mss", "water.mss", "buildings.mss", "golf.mss"]:
        for features, body, _ in feature_blocks(style_texts.get(file_name, "")):
            fills = re.findall(r"(?<![-\w])polygon-fill:\s*([^;]+);", body)
            outlines = re.findall(r"(?<![-/\w])line-color:\s*([^;]+);", body) if file_name == "landcover.mss" else []
            for feature in features:
                key_value = split_feature(feature)
                if not key_value or key_value[0] == "highway" or key_value in rules:
                    continue
                fill = colors.eval(fills[-1]) if fills else None
                if fill:
                    rules[key_value] = {"file": file_name, "fill": fill, "line": colors.eval(outlines[-1]) if outlines else None, "width": 0.5}

    def number_variable(name):
        return float(colors.raw_variables[name].split("//")[0]) if name in colors.raw_variables else 1.0

    def variable_width_table(stem):
        """Width table from carto variables @<stem>-z12 .. -z18."""
        return zoom_table({zoom: number_variable(f"{stem}-z{zoom}") for zoom in range(8, 21) if f"{stem}-z{zoom}" in colors.raw_variables})

    # lines carto draws in layered or computed ways: colours and widths from its variables
    water = colors.eval("@water-color")
    stream_widths = variable_width_table("stream-width")
    hand_written_lines = {  # (key, value) -> (colour, width, dash)
        ("waterway", "river"): (water, add_width_row(variable_width_table("river-width")), None),
        ("waterway", "canal"): (water, add_width_row([width * number_variable("canal-scale-factor") for width in stream_widths]), None),
        ("waterway", "stream"): (water, add_width_row(variable_width_table("stream-width")), None),
        ("waterway", "ditch"): (water, add_width_row(zoom_table({15: 1, 17: number_variable("ditchdrain-width-z17"), 18: number_variable("ditchdrain-width-z18")})), None),
        ("waterway", "drain"): (water, add_width_row(zoom_table({15: 1, 17: number_variable("ditchdrain-width-z17"), 18: number_variable("ditchdrain-width-z18")})), None),
        ("railway", "rail"): (colors.eval("#707070"), add_width_row(zoom_table({14: 2, 15: 3, 18: 4})), None),
        ("railway", "tram"): (colors.eval("#6e6e6e"), add_width_row(zoom_table({14: 0.75, 15: 1, 17: 2, 18: 3})), None),
        ("railway", "light_rail"): (colors.eval("#666666"), add_width_row(zoom_table({14: 1, 15: 2, 17: 3})), None),
        ("railway", "subway"): (colors.eval("#999999"), add_width_row(zoom_table({14: 1, 15: 2, 17: 3})), (4, 4)),
        ("railway", "narrow_gauge"): (colors.eval("#666666"), add_width_row(zoom_table({14: 1, 15: 2, 17: 3})), None),
        ("barrier", "fence"): (colors.eval("#444444"), 0.4, None),
        ("barrier", "wall"): (colors.eval("#444444"), 0.4, None),
        ("barrier", "hedge"): (colors.eval("@hedge"), add_width_row(zoom_table({16: 3, 17: 4, 18: 5})), None),
        ("barrier", "retaining_wall"): (colors.eval("#888888"), 1.0, None),
        ("power", "line"): (colors.eval("#888888"), 1.0, None),
        ("power", "minor_line"): (colors.eval("#888888"), 0.5, None),
        ("man_made", "pipeline"): (colors.eval("#888888"), 1.0, (2, 2)),
        ("aerialway", "cable_car"): (colors.eval("#808080"), 1.0, None),
        ("aerialway", "chair_lift"): (colors.eval("#808080"), 1.0, None),
    }
    for key_value, (color, width, dash) in hand_written_lines.items():
        rules.setdefault(key_value, {}).update({"line": color, "width": width, "dash": dash, "fill": rules.get(key_value, {}).get("fill")})
    # trees: canopy colour at 60 %, tree rows as wide round lines (trees themselves are drawn as discs by labels.rs)
    forest = colors.eval("darken(@forest, 10%)")
    canopy = forest[:3] + (0.6,)
    tree_widths = zoom_table({16: 2.5, 17: 5, 18: 10, 19: 15, 20: 30})
    rules[("natural", "tree_row")] = {"line": canopy, "width": add_width_row(tree_widths), "z": 0.9}
    tree_width_row = len(width_rows)  # 1-based row of the tree discs, same table
    # carto leaves underground car parks out
    if ("amenity", "parking") in rules:
        rules[("amenity", "parking")]["conds"] = [(0, "amenity", "parking"), (3, "parking", "underground")]
    # pedestrian squares
    pedestrian_fill = colors.eval("@pedestrian-fill")
    for value in ("pedestrian", "footway"):
        rules[("highway", value + "#area")] = {"file": "highway-area", "fill": pedestrian_fill, "line": colors.eval("grey"), "width": 1.0, "area": True,
                                               "conds": [(0, "highway", value), (4, "area", "")]}
    # areas drawn by layers the parse above skips (water, buildings); "" is any value
    for key_value, fill, outline in [
        (("natural", "water"), "@water-color", None), (("landuse", "reservoir"), "@water-color", None), (("landuse", "basin"), "@water-color", None),
        (("waterway", "riverbank"), "@water-color", None), (("natural", "wetland"), "#d6e5d2", None),
        (("building", ""), "@building-fill", "@building-line"), (("building:part", ""), "@building-fill", "@building-line"),
    ]:
        rules[key_value] = {"file": "water.mss" if "water" in fill else "buildings.mss", "fill": colors.eval(fill), "line": colors.eval(outline) if outline else None, "width": 0.7}

    # roads: carto's own fill and casing colours and width tables (full width, and the fill inside the casings)
    for class_name in line_widths["classes"]:
        key_value = split_feature(class_name)
        if not key_value or key_value[0] != "highway":
            continue
        widths = road_class(class_name)
        base = key_value[1].replace("_link", "").replace("_minor", "").replace("_", "-")
        if base == "path":
            base = "footway"
        if class_name == "highway_service_minor":
            key_value = ("highway", "service#minor")
        fill = colors.eval(f"@{base}-fill") or colors.eval("@road-fill")
        casing = colors.eval(f"@{base}-casing")
        full_widths = zoom_table(widths["line_width"])
        rule = rules.setdefault(key_value, {})
        rule.update({"line": fill, "file": "roads.mss", "fill": None})
        if key_value[1] == "service#minor":
            rule["conds"] = [(0, "highway", "service"), (0, "service", "parking_aisle")]
        if "casing_width" in widths and casing:
            casing_widths = zoom_table(widths["casing_width"])
            rule.update({"width": add_width_row([max(0.0, full - 2 * casing_width) for full, casing_width in zip(full_widths, casing_widths)]), "casing_width": add_width_row(full_widths), "casing": casing})
        else:
            # paths: dashed line over a white band at 40 %
            dash = {"footway": (1.5, 3.5), "path": (1.5, 3.5), "cycleway": (1.5, 3.5), "bridleway": (4, 2), "steps": (2, 1), "track": (5, 4)}.get(key_value[1])
            rule.update({"width": add_width_row(full_widths), "dash": dash, "casing": (1.0, 1.0, 1.0, 0.4), "casing_width": add_width_row([width + 2 for width in full_widths])})
    # driveways and drive-throughs are as narrow as parking aisles
    for service in ("drive-through", "driveway"):
        rules[("highway", "service#minor_" + service)] = dict(rules[("highway", "service#minor")], conds=[(0, "highway", "service"), (0, "service", service)])
    area_layer_by_file = {"landcover.mss": 0, "water.mss": 1, "buildings.mss": 2, "golf.mss": 0, "highway-area": 3}

    def rust_color(color):
        if not color:
            return "0"
        r, g, b, a = (max(0, min(255, round(channel * 255))) for channel in color)
        return f"rgba({r}, {g}, {b}, {a})"

    def rust_float(value):
        return "f32::NAN" if value is None else f"{float(value)!r}"

    road_draw_order = ["motorway", "trunk", "primary", "secondary", "tertiary", "unclassified", "residential", "living_street", "road", "pedestrian", "service", "track", "bridleway", "cycleway", "path", "footway", "steps"]
    rule_lines = []
    for order, ((key, value), rule) in enumerate(sorted(rules.items())):
        if "fill" not in rule and "line" not in rule:
            continue
        if rule.get("fill"):
            kind, z = "Area", {0: -0.9, 1: -0.5, 2: -0.2, 3: -0.1}.get(area_layer_by_file.get(rule.get("file"), 0), -0.9)
            outline = rule.get("line")
            width = rule.get("width", 0.5) if outline else None
        else:
            kind, outline, width = "Way", rule["line"], rule.get("width", 1.0)
            base = value.replace("_link", "").split("#")[0]
            z = rule.get("z")
            if z is None:
                z = (len(road_draw_order) - road_draw_order.index(base)) / 100 if key == "highway" and base in road_draw_order else {"waterway": -0.1, "railway": 0.5, "power": 0.6, "barrier": 0.2, "aerialway": 0.7}.get(key, 0.0)
        conditions = rule.get("conds") or [(1 if value == "" else 0, key, value)]
        rust_conditions = ", ".join(f'Cond({op}, "{condition_key}", "{condition_value}")' for op, condition_key, condition_value in conditions)
        dash = rule.get("dash")
        rule_lines.append(
            f'    Rule {{ key: "{key}", order: {order}, kind: Kind::{kind}, closed: false, conds: &[{rust_conditions}], '
            f"color: {rust_color(outline)}, width: {rust_float(width)}, fill: {rust_color(rule.get('fill'))}, dash: {rust_float(dash[0] if dash else None)}, gap: {rust_float(dash[1] if dash else None)}, z: {rust_float(z)}, "
            f"casing_width: {rust_float(rule.get('casing_width'))}, casing: {rust_color(rule.get('casing'))} }},"
        )
    # zoom from which carto shows each point's symbol: the last zoom test before the block's first marker
    points_style = style_texts.get("amenity-points.mss", "")
    points_style = points_style[:points_style.find("#text-poly-low-zoom")]
    min_zoom_by_tag = {}
    for features, body, selector in feature_blocks(points_style):
        marker_position = body.find("marker-file")
        if marker_position < 0:
            continue
        zooms_before_marker = re.findall(r"\[zoom >= (\d+)\]", body[:marker_position])
        for feature in features:
            key_value = split_feature(feature)
            if not key_value:
                continue
            # this feature's own zoom test in the selector list, else the body's last one before the marker
            own_zoom = re.search(r"\[feature = '" + re.escape(feature) + r"'\][^,{]*?\[zoom >= (\d+)\]", selector)
            zoom = int(own_zoom.group(1)) if own_zoom else (int(zooms_before_marker[-1]) if zooms_before_marker else 0)
            tag = f"{key_value[0]}/{key_value[1]}"
            min_zoom_by_tag[tag] = min(min_zoom_by_tag.get(tag, 99), zoom)
    for tag, zoom in {"amenity/parking": 17, "amenity/bicycle_parking": 18, "amenity/motorcycle_parking": 18, "highway/bus_stop": 17}.items():
        min_zoom_by_tag[tag] = zoom
    land = colors.eval("@land-color")
    lines = [
        "// Generated by tools/import_carto_style.py from openstreetmap-carto (CC0). Do not edit.",
        "use crate::style::{rgba, Cond, Kind, Rule};",
        "",
        f"pub const LAND: u32 = {rust_color(land)};",
        "/// Width row of tree discs.",
        f"pub const TREE: usize = {tree_width_row - 1};",
        "",
        "/// First zoom at which carto shows a point's symbol (\"key/value\"), sorted.",
        "#[rustfmt::skip]",
        "pub static POI_MINZOOM: &[(&str, u8)] = &[",
        *[f'    ("{tag}", {zoom}),' for tag, zoom in sorted(min_zoom_by_tag.items()) if zoom > 0],
        "];",
        "",
        "/// Line widths in pixels at zooms 0..=20 (rules give row i as width -(i + 1)).",
        "#[rustfmt::skip]",
        "pub static WIDTHS: &[[f32; 21]] = &[",
        *[f"    {row!r}," for row in width_rows],
        "];",
        "",
        "#[rustfmt::skip]",
        "pub static RULES: &[Rule] = &[",
        *rule_lines,
        "];",
    ]
    OUTPUT_PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(rule_lines)} rules -> {OUTPUT_PATH}")


if __name__ == "__main__":
    main(sys.argv[1])
