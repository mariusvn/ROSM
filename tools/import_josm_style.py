"""Turns JOSM's default map style (resources/styles/standard/elemstyles.mapcss) into crates/app/src/josm_style.rs.

Keeps the way, area and multipolygon rules whose conditions are plain tag tests, and their line and fill properties
(color, width, dashes, fill-color, z-index, casing). Icons, labels, layers (::core_*), eval() and zoom-only rules are left
out: rosm draws those its own way.

Usage: python tools/import_josm_style.py <elemstyles.mapcss>
"""
import re
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "crates/app/src/josm_style.rs"
SETTINGS = {"hide_icons": True, "shrink_nodes": True, "hide_tagged_waynodes": True, "highway_labels": True, "alt_turn_icons": False, "place_fill_colour": False}
CSS = {"red": "ff0000", "white": "ffffff", "black": "000000", "blue": "0000ff", "green": "008000", "yellow": "ffff00", "gray": "808080", "grey": "808080", "orange": "ffa500", "purple": "800080", "pink": "ffc0cb", "brown": "a52a2a", "cyan": "00ffff", "magenta": "ff00ff", "lightgray": "d3d3d3", "darkgray": "a9a9a9"}
# condition ops, mirrored in josm_style.rs
EQ, HAS, NOT, NE, TRUE, NOTTRUE, FALSE, NOTFALSE = range(8)


def color(v):
    v = v.strip().strip('"')
    m = re.fullmatch(r"(?:[\w:-]+)?#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})", v)
    if m:
        h = m.group(1)
        if len(h) == 3:
            h = "".join(c * 2 for c in h)
        return h.lower()
    return CSS.get(v.lower())


def unquote(s):
    s = s.strip()
    return s[1:-1] if len(s) >= 2 and s[0] == s[-1] == '"' else s


def cond(c):
    """One [..] test: (op, key, value), True for a test that always holds, None when unsupported."""
    c = c.strip()
    m = re.fullmatch(r'(!?)setting\("(\w+)"\)', c)
    if m:
        return (SETTINGS.get(m.group(2), False) != (m.group(1) == "!")) or None
    tok = r'("[^"]+"|[\w:.-]+)'
    if m := re.fullmatch(tok + r"\s*!=\s*" + tok, c):
        return (NE, unquote(m.group(1)), unquote(m.group(2)))
    if m := re.fullmatch(tok + r"\s*=\s*" + tok, c):
        return (EQ, unquote(m.group(1)), unquote(m.group(2)))
    if m := re.fullmatch(r"(!?)" + tok + r"(\?!|\?)?", c):
        neg, k, t = m.group(1) == "!", unquote(m.group(2)), m.group(3)
        op = {None: (HAS, NOT), "?": (TRUE, NOTTRUE), "?!": (FALSE, NOTFALSE)}[t][neg]
        return (op, k, "")
    return None


def selector(s):
    """(type, closed, conds) or None."""
    s = s.strip()
    m = re.fullmatch(r"(way|area|relation)(\|z[\d-]+)?((?:\[[^\]]*\])*)((?::\w+)*)(::\w+)?", s)
    if not m or m.group(5) or m.group(2):
        return None
    pseudo = [p for p in m.group(4).split(":") if p]
    if any(p != "closed" for p in pseudo):
        return None
    conds = []
    for c in re.findall(r"\[([^\]]*)\]", m.group(3)):
        r = cond(c)
        if r is None:
            return None
        if r is not True:
            conds.append(r)
    kind = m.group(1)
    if kind == "relation":
        if (EQ, "type", "multipolygon") not in conds:
            return None
        conds.remove((EQ, "type", "multipolygon"))
        kind = "area"
    if not any(op in (EQ, HAS, TRUE) for op, _, _ in conds):
        return None
    return kind, "closed" in pseudo, conds


def props(body):
    out = {}
    for decl in body.split(";"):
        if ":" not in decl:
            continue
        k, v = (x.strip() for x in decl.split(":", 1))
        if "eval(" in v or "prop(" in v:
            continue
        if k in ("color", "fill-color", "casing-color"):
            c = color(v)
            if c:
                out[k] = c
        elif k in ("width", "casing-width", "z-index", "fill-opacity", "opacity"):
            if re.fullmatch(r"-?\d+(\.\d+)?", v):
                out[k] = float(v)
        elif k == "dashes":
            nums = [float(x) for x in re.findall(r"\d+(?:\.\d+)?", v)]
            out[k] = nums[0] if nums and v.strip() != "none" else 0.0
            if len(nums) > 1:
                out["gap"] = nums[1]
    return out


def main(path):
    text = re.sub(r"/\*.*?\*/", "", Path(path).read_text(encoding="utf-8"), flags=re.S)
    rules = []
    for sels, body in re.findall(r"([^{}]+)\{([^{}]*)\}", text):
        p = props(body)
        if not p:
            continue
        for s in sels.split(","):
            sel = selector(s)
            if sel:
                rules.append((sel, p))
    # index on the first positive test, so lookups start from a tag the object has
    rows = []
    for order, ((kind, closed, conds), p) in enumerate(rules):
        lead = next(i for i, c in enumerate(conds) if c[0] in (EQ, HAS, TRUE))
        conds = [conds[lead]] + conds[:lead] + conds[lead + 1:]
        rows.append((conds[0][1], order, kind, closed, conds, p))
    rows.sort(key=lambda r: (r[0], r[1]))

    def rs(s):
        return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'

    def col(h, a=255):
        return f"rgba(0x{h[0:2]}, 0x{h[2:4]}, 0x{h[4:6]}, {a})" if h else "0"

    def f(x):
        return "f32::NAN" if x is None else f"{float(x)!r}"

    lines = [
        "// Generated by tools/import_josm_style.py from JOSM's elemstyles.mapcss (GPL-2.0-or-later, JOSM contributors). Do not edit.",
        "use crate::style::{rgba, Cond, Kind, Rule};",
        "",
        "#[rustfmt::skip]",
        "pub static RULES: &[Rule] = &[",
    ]
    for key, order, kind, closed, conds, p in rows:
        cs = ", ".join(f"Cond({op}, {rs(k)}, {rs(v)})" for op, k, v in conds)
        fill = p.get("fill-color")
        alpha = int(round(255 * p["fill-opacity"])) if "fill-opacity" in p else 255
        lines.append(
            f"    Rule {{ key: {rs(key)}, order: {order}, kind: Kind::{kind.capitalize()}, closed: {str(closed).lower()}, conds: &[{cs}], "
            f"color: {col(p.get('color'))}, width: {f(p.get('width'))}, fill: {col(fill, alpha)}, dash: {f(p.get('dashes'))}, gap: {f(p.get('gap'))}, "
            f"z: {f(p.get('z-index'))}, casing_width: {f(p.get('casing-width'))}, casing: {col(p.get('casing-color'))} }},"
        )
    lines.append("];")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    keys = sorted({r[0] for r in rows})
    print(f"{len(rows)} rules on {len(keys)} keys -> {OUT}")


if __name__ == "__main__":
    main(sys.argv[1])
