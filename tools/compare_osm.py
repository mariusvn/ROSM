"""Pixel comparison of rosm's "carte OSM" theme with openstreetmap.org's standard tiles, on the same view.

Renders the data with --theme carto, then the same view with only the OSM tiles shown, at a whole zoom level so one
screen pixel is one tile pixel. Prints the mean difference and writes side by side, overlay and difference images.

Usage: python tools/compare_osm.py <file.osm> <lat> <lon> <zoom> <out_dir>
"""
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent.parent
EXE = ROOT / "target/release/rosm.exe"
SIZE = (1600, 960)
MAP = (36, 60, 1280, 936)  # map area of the window at SIZE: left, top, right, bottom
# corners holding the scale bar and the credits, not part of the map
MASK = [(0, 0, 140, 40), (MAP[2] - MAP[0] - 420, MAP[3] - MAP[1] - 40, MAP[2] - MAP[0], MAP[3] - MAP[1])]


def shot(path, out, view, *extra, sleep=0):
    script = "wait 6" + (f"; sleep {sleep}; wait 3" if sleep else "")
    cmd = [str(EXE), str(path), "--theme", "carto", "--view", view, "--size", f"{SIZE[0]}x{SIZE[1]}", "--screenshot", str(out), "--script", script, *extra]
    subprocess.run(cmd, check=True, capture_output=True)
    return Image.open(out).convert("RGB").crop(MAP)


def main(path, lat, lon, z, out):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    view = f"{lat},{lon},{z}"
    ours = shot(path, out / "ours_full.png", view)
    ref = shot(path, out / "osm_full.png", view, "--imagery", "osm", "--no-data", sleep=10)
    for m in MASK:
        for im in (ours, ref):
            im.paste((0, 0, 0), m)
    diff = ImageChops.difference(ours, ref).convert("L")
    px = list(diff.getdata())
    mean = sum(px) / len(px)
    big = sum(1 for p in px if p > 24) / len(px)
    print(f"mean |diff| {mean:.2f} / 255, pixels off by more than 24: {100 * big:.1f} %")
    ours.save(out / "ours.png")
    ref.save(out / "osm.png")
    w, h = ours.size
    side = Image.new("RGB", (w * 2, h))
    side.paste(ours, (0, 0))
    side.paste(ref, (w, 0))
    side.save(out / "side.png")
    diff.point(lambda p: min(255, p * 3)).save(out / "diff.png")


if __name__ == "__main__":
    main(*sys.argv[1:6])
