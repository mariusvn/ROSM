"""Pixel comparison of rosm's OSM map preview theme with openstreetmap.org's standard tiles, on the same view.

Renders the data with --theme carto, then the same view with only the OSM tiles shown, at a whole zoom level so one
screen pixel is one tile pixel. Prints the mean difference and writes side-by-side and difference images.

Usage: python tools/compare_osm.py <file.osm> <lat> <lon> <zoom> <out_dir>
"""
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
ROSM_EXECUTABLE = REPOSITORY_ROOT / "target/release/rosm.exe"
WINDOW_SIZE = (1600, 960)
MAP_AREA = (36, 60, 1280, 936)  # map area of the window at WINDOW_SIZE: left, top, right, bottom
# corners holding the scale bar and the credits, not part of the map
MASKED_CORNERS = [(0, 0, 140, 40), (MAP_AREA[2] - MAP_AREA[0] - 420, MAP_AREA[3] - MAP_AREA[1] - 40, MAP_AREA[2] - MAP_AREA[0], MAP_AREA[3] - MAP_AREA[1])]


def screenshot_map(osm_path, screenshot_path, view, *extra_arguments, sleep=0):
    script = "wait 6" + (f"; sleep {sleep}; wait 3" if sleep else "")
    command = [str(ROSM_EXECUTABLE), str(osm_path), "--theme", "carto", "--view", view, "--size", f"{WINDOW_SIZE[0]}x{WINDOW_SIZE[1]}", "--screenshot", str(screenshot_path), "--script", script, *extra_arguments]
    subprocess.run(command, check=True, capture_output=True)
    return Image.open(screenshot_path).convert("RGB").crop(MAP_AREA)


def main(osm_path, lat, lon, zoom, output_directory):
    output_directory = Path(output_directory)
    output_directory.mkdir(parents=True, exist_ok=True)
    view = f"{lat},{lon},{zoom}"
    ours = screenshot_map(osm_path, output_directory / "ours_full.png", view)
    reference = screenshot_map(osm_path, output_directory / "osm_full.png", view, "--imagery", "osm", "--no-data", sleep=10)
    for corner in MASKED_CORNERS:
        for image in (ours, reference):
            image.paste((0, 0, 0), corner)
    difference = ImageChops.difference(ours, reference).convert("L")
    pixels = list(difference.getdata())
    mean_difference = sum(pixels) / len(pixels)
    share_far_off = sum(1 for pixel in pixels if pixel > 24) / len(pixels)
    print(f"mean |diff| {mean_difference:.2f} / 255, pixels off by more than 24: {100 * share_far_off:.1f} %")
    ours.save(output_directory / "ours.png")
    reference.save(output_directory / "osm.png")
    width, height = ours.size
    side_by_side = Image.new("RGB", (width * 2, height))
    side_by_side.paste(ours, (0, 0))
    side_by_side.paste(reference, (width, 0))
    side_by_side.save(output_directory / "side.png")
    difference.point(lambda pixel: min(255, pixel * 3)).save(output_directory / "diff.png")


if __name__ == "__main__":
    main(*sys.argv[1:6])
