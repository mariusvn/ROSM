"""Turns openstreetmap-carto's colours and road widths into crates/app/src/carto_style.rs, the rules of rosm's
"Carte OSM" preview theme.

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

OUT = Path(__file__).resolve().parent.parent / "crates/app/src/carto_style.rs"
KEYS = ["man_made", "landuse", "leisure", "natural", "amenity", "tourism", "power", "military", "aeroway", "highway", "railway",
        "shop", "boundary", "place", "building", "waterway", "healthcare", "golf", "wetland", "barrier", "historic", "office",
        "aerialway", "emergency", "craft", "club", "sport", "landcover", "water", "route", "attraction", "advertising"]
CSS = {"salmon": "fa8072", "blue": "0000ff", "green": "008000", "white": "ffffff", "black": "000000", "red": "ff0000",
       "grey": "808080", "gray": "808080", "brown": "a52a2a", "orange": "ffa500", "purple": "800080", "yellow": "ffff00"}


class Colors:
    def __init__(self, text):
        self.raw = dict(re.findall(r"^@([\w-]+):\s*([^;]+);", text, flags=re.M))
        self.cache = {}

    def eval(self, e):
        """(r, g, b, a) in 0..1, or None."""
        e = e.split("//")[0].strip()
        if m := re.fullmatch(r"#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})", e):
            h = m.group(1)
            h = "".join(c * 2 for c in h) if len(h) == 3 else h
            return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)) + (1.0,)
        if e in CSS:
            return self.eval("#" + CSS[e])
        if m := re.fullmatch(r"@([\w-]+)", e):
            n = m.group(1)
            if n not in self.cache:
                self.cache[n] = None
                self.cache[n] = self.eval(self.raw[n]) if n in self.raw else None
            return self.cache[n]
        if m := re.fullmatch(r"rgba\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*([\d.]+)\s*\)", e):
            return tuple(int(m.group(i)) / 255 for i in (1, 2, 3)) + (float(m.group(4)),)
        if m := re.fullmatch(r"(darken|lighten|saturate|desaturate)\((.+),\s*([\d.]+)%\)", e):
            c = self.eval(m.group(2))
            if c is None:
                return None
            h, l, s = colorsys.rgb_to_hls(*c[:3])
            d = float(m.group(3)) / 100
            f = m.group(1)
            if f == "darken":
                l = max(0, l - d)
            elif f == "lighten":
                l = min(1, l + d)
            elif f == "saturate":
                s = min(1, s + d)
            else:
                s = max(0, s - d)
            return colorsys.hls_to_rgb(h, l, s) + (c[3],)
        return None


def blocks(text):
    """(features of the selector, block body) for every block whose selector names features."""
    out = []
    i = 0
    while (j := text.find("{", i)) >= 0:
        start = max(text.rfind(";", 0, j), text.rfind("}", 0, j), text.rfind("{", 0, j)) + 1
        sel = text[start:j]
        depth, k = 1, j + 1
        while depth and k < len(text):
            depth += {"{": 1, "}": -1}.get(text[k], 0)
            k += 1
        feats = re.findall(r"\[feature\s*=\s*'([\w:]+)'\]", sel)
        if feats:
            out.append((feats, text[j + 1:k - 1], sel))
        i = j + 1
    return out


def split(feature):
    for k in sorted(KEYS, key=len, reverse=True):
        if feature.startswith(k + "_"):
            return k, feature[len(k) + 1:]
    return None


def main(repo):
    repo = Path(repo)
    texts = {p.name: re.sub(r"/\*.*?\*/", "", p.read_text(encoding="utf-8"), flags=re.S) for p in sorted((repo / "style").glob("*.mss"))}
    colors = Colors("\n".join(texts.values()))
    widths = yaml.safe_load((repo / "line-widths.yaml").read_text(encoding="utf-8"))

    def table(prog):
        """Pixel width at each zoom 0..20 from a {zoom: width} progression (a step function)."""
        if isinstance(prog, str):
            prog = widths["progressions"][prog]
        out, cur = [], 0.0
        for z in range(21):
            cur = prog.get(z, cur)
            out.append(float(cur))
        return out

    rows = []  # width tables; rules refer to row i as width -(i + 1)

    def row(t):
        rows.append([round(x, 3) for x in t])
        return -float(len(rows))

    def cls(name):
        c = widths["classes"].get(name)
        return cls(c) if isinstance(c, str) else c

    rules = {}  # (key, value) -> props
    # areas: the last fill of a block is its highest-zoom one; landcover outlines likewise
    for name in ["landcover.mss", "water.mss", "buildings.mss", "golf.mss"]:
        for feats, body, _ in blocks(texts.get(name, "")):
            fills = re.findall(r"(?<![-\w])polygon-fill:\s*([^;]+);", body)
            lines = re.findall(r"(?<![-/\w])line-color:\s*([^;]+);", body) if name == "landcover.mss" else []
            for f in feats:
                kv = split(f)
                if not kv or kv[0] == "highway" or kv in rules:
                    continue
                c = colors.eval(fills[-1]) if fills else None
                if c:
                    rules[kv] = {"file": name, "fill": c, "line": colors.eval(lines[-1]) if lines else None, "width": 0.5}

    def num(var):
        return float(colors.raw[var].split("//")[0]) if var in colors.raw else 1.0

    def var_table(stem):
        """Width table from carto variables @<stem>-z12 .. -z18."""
        return table({z: num(f"{stem}-z{z}") for z in range(8, 21) if f"{stem}-z{z}" in colors.raw})

    # lines carto draws in layered or computed ways: colours and widths from its variables
    water = colors.eval("@water-color")
    canal = var_table("stream-width")
    hand = {
        ("waterway", "river"): (water, row(var_table("river-width")), None),
        ("waterway", "canal"): (water, row([w * num("canal-scale-factor") for w in canal]), None),
        ("waterway", "stream"): (water, row(var_table("stream-width")), None),
        ("waterway", "ditch"): (water, row(table({15: 1, 17: num("ditchdrain-width-z17"), 18: num("ditchdrain-width-z18")})), None),
        ("waterway", "drain"): (water, row(table({15: 1, 17: num("ditchdrain-width-z17"), 18: num("ditchdrain-width-z18")})), None),
        ("railway", "rail"): (colors.eval("#707070"), row(table({14: 2, 15: 3, 18: 4})), None),
        ("railway", "tram"): (colors.eval("#6e6e6e"), row(table({14: 0.75, 15: 1, 17: 2, 18: 3})), None),
        ("railway", "light_rail"): (colors.eval("#666666"), row(table({14: 1, 15: 2, 17: 3})), None),
        ("railway", "subway"): (colors.eval("#999999"), row(table({14: 1, 15: 2, 17: 3})), (4, 4)),
        ("railway", "narrow_gauge"): (colors.eval("#666666"), row(table({14: 1, 15: 2, 17: 3})), None),
        ("barrier", "fence"): (colors.eval("#444444"), 0.4, None),
        ("barrier", "wall"): (colors.eval("#444444"), 0.4, None),
        ("barrier", "hedge"): (colors.eval("@hedge"), row(table({16: 3, 17: 4, 18: 5})), None),
        ("barrier", "retaining_wall"): (colors.eval("#888888"), 1.0, None),
        ("power", "line"): (colors.eval("#888888"), 1.0, None),
        ("power", "minor_line"): (colors.eval("#888888"), 0.5, None),
        ("man_made", "pipeline"): (colors.eval("#888888"), 1.0, (2, 2)),
        ("aerialway", "cable_car"): (colors.eval("#808080"), 1.0, None),
        ("aerialway", "chair_lift"): (colors.eval("#808080"), 1.0, None),
    }
    for kv, (c, w, d) in hand.items():
        rules.setdefault(kv, {}).update({"line": c, "width": w, "dash": d, "fill": rules.get(kv, {}).get("fill")})
    # trees: canopy colour at 60 %, tree rows as wide round lines (trees themselves are drawn as discs by labels.rs)
    forest = colors.eval("darken(@forest, 10%)")
    canopy = forest[:3] + (0.6,)
    tree_w = table({16: 2.5, 17: 5, 18: 10, 19: 15, 20: 30})
    rules[("natural", "tree_row")] = {"line": canopy, "width": row(tree_w), "z": 0.9}
    tree_row = len(rows)  # width row of tree discs, same table
    # carto leaves underground car parks out
    if ("amenity", "parking") in rules:
        rules[("amenity", "parking")]["conds"] = [(0, "amenity", "parking"), (3, "parking", "underground")]
    # pedestrian squares
    ped = colors.eval("@pedestrian-fill")
    for v in ("pedestrian", "footway"):
        rules[("highway", v + "#area")] = {"file": "highway-area", "fill": ped, "line": colors.eval("grey"), "width": 1.0, "area": True,
                                           "conds": [(0, "highway", v), (4, "area", "")]}
    # areas drawn by layers the parse above skips (water, buildings); "" is any value
    for kv, fill, line in [
        (("natural", "water"), "@water-color", None), (("landuse", "reservoir"), "@water-color", None), (("landuse", "basin"), "@water-color", None),
        (("waterway", "riverbank"), "@water-color", None), (("natural", "wetland"), "#d6e5d2", None),
        (("building", ""), "@building-fill", "@building-line"), (("building:part", ""), "@building-fill", "@building-line"),
    ]:
        rules[kv] = {"file": "water.mss" if "water" in fill else "buildings.mss", "fill": colors.eval(fill), "line": colors.eval(line) if line else None, "width": 0.7}

    # roads: carto's own fill and casing colours and width tables (full width, and the fill inside the casings)
    for name, c in widths["classes"].items():
        kv = split(name)
        if not kv or kv[0] != "highway":
            continue
        c = cls(name)
        base = kv[1].replace("_link", "").replace("_minor", "").replace("_", "-")
        if base == "path":
            base = "footway"
        if name == "highway_service_minor":
            kv = ("highway", "service#minor")
        fill = colors.eval(f"@{base}-fill") or colors.eval("@road-fill")
        casing = colors.eval(f"@{base}-casing")
        full = table(c["line_width"])
        r = rules.setdefault(kv, {})
        r.update({"line": fill, "file": "roads.mss", "fill": None})
        if kv[1] == "service#minor":
            r["conds"] = [(0, "highway", "service"), (0, "service", "parking_aisle")]
        if "casing_width" in c and casing:
            cw = table(c["casing_width"])
            r.update({"width": row([max(0.0, w - 2 * k) for w, k in zip(full, cw)]), "casing_width": row(full), "casing": casing})
        else:
            # paths: dashed line over a white band at 40 %
            dash = {"footway": (1.5, 3.5), "path": (1.5, 3.5), "cycleway": (1.5, 3.5), "bridleway": (4, 2), "steps": (2, 1), "track": (5, 4)}.get(kv[1])
            r.update({"width": row(full), "dash": dash, "casing": (1.0, 1.0, 1.0, 0.4), "casing_width": row([w + 2 for w in full])})
    # driveways and drive-throughs are as narrow as parking aisles
    for other in ("drive-through", "driveway"):
        rules[("highway", "service#minor_" + other)] = dict(rules[("highway", "service#minor")], conds=[(0, "highway", "service"), (0, "service", other)])
    order = {"landcover.mss": 0, "water.mss": 1, "buildings.mss": 2, "golf.mss": 0, "highway-area": 3}

    def col(c):
        if not c:
            return "0"
        r, g, b, a = (max(0, min(255, round(x * 255))) for x in c)
        return f"rgba({r}, {g}, {b}, {a})"

    def f(x):
        return "f32::NAN" if x is None else f"{float(x)!r}"

    road_z = ["motorway", "trunk", "primary", "secondary", "tertiary", "unclassified", "residential", "living_street", "road", "pedestrian", "service", "track", "bridleway", "cycleway", "path", "footway", "steps"]
    out = []
    for i, ((k, v), r) in enumerate(sorted(rules.items())):
        if "fill" not in r and "line" not in r:
            continue
        if r.get("fill"):
            kind, z = "Area", {0: -0.9, 1: -0.5, 2: -0.2, 3: -0.1}.get(order.get(r.get("file"), 0), -0.9)
            line = r.get("line")
            width = r.get("width", 0.5) if line else None
        else:
            kind, line, width = "Way", r["line"], r.get("width", 1.0)
            base = v.replace("_link", "").split("#")[0]
            z = r.get("z")
            if z is None:
                z = (len(road_z) - road_z.index(base)) / 100 if k == "highway" and base in road_z else {"waterway": -0.1, "railway": 0.5, "power": 0.6, "barrier": 0.2, "aerialway": 0.7}.get(k, 0.0)
        conds = r.get("conds") or [(1 if v == "" else 0, k, v)]
        cs = ", ".join(f'Cond({op}, "{ck}", "{cv}")' for op, ck, cv in conds)
        dash = r.get("dash")
        out.append(
            f'    Rule {{ key: "{k}", order: {i}, kind: Kind::{kind}, closed: false, conds: &[{cs}], '
            f"color: {col(line)}, width: {f(width)}, fill: {col(r.get('fill'))}, dash: {f(dash[0] if dash else None)}, gap: {f(dash[1] if dash else None)}, z: {f(z)}, "
            f"casing_width: {f(r.get('casing_width'))}, casing: {col(r.get('casing'))} }},"
        )
    # zoom from which carto shows each point's symbol: the last zoom test before the block's first marker
    pts = texts.get("amenity-points.mss", "")
    pts = pts[:pts.find("#text-poly-low-zoom")]
    minzoom = {}
    for feats, body, sel in blocks(pts):
        mark = body.find("marker-file")
        if mark < 0:
            continue
        zs = re.findall(r"\[zoom >= (\d+)\]", body[:mark])
        for f in feats:
            kv = split(f)
            if not kv:
                continue
            # this feature's own zoom test in the selector list, else the body's last one before the marker
            own = re.search(r"\[feature = '" + re.escape(f) + r"'\][^,{]*?\[zoom >= (\d+)\]", sel)
            z = int(own.group(1)) if own else (int(zs[-1]) if zs else 0)
            key = f"{kv[0]}/{kv[1]}"
            minzoom[key] = min(minzoom.get(key, 99), z)
    for key, z in {"amenity/parking": 17, "amenity/bicycle_parking": 18, "amenity/motorcycle_parking": 18, "highway/bus_stop": 17}.items():
        minzoom[key] = z
    land = colors.eval("@land-color")
    lines = [
        "// Generated by tools/import_carto_style.py from openstreetmap-carto (CC0). Do not edit.",
        "use crate::style::{rgba, Cond, Kind, Rule};",
        "",
        f"pub const LAND: u32 = {col(land)};",
        f"/// Width row of tree discs.",
        f"pub const TREE: usize = {tree_row - 1};",
        "",
        "/// First zoom at which carto shows a point's symbol (\"key/value\"), sorted.",
        "#[rustfmt::skip]",
        "pub static POI_MINZOOM: &[(&str, u8)] = &[",
        *[f'    ("{k}", {z}),' for k, z in sorted(minzoom.items()) if z > 0],
        "];",
        "",
        "/// Line widths in pixels at zooms 0..=20 (rules give row i as width -(i + 1)).",
        "#[rustfmt::skip]",
        "pub static WIDTHS: &[[f32; 21]] = &[",
        *[f"    {r!r}," for r in rows],
        "];",
        "",
        "#[rustfmt::skip]",
        "pub static RULES: &[Rule] = &[",
        *out,
        "];",
    ]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(out)} rules -> {OUT}")


if __name__ == "__main__":
    main(sys.argv[1])
