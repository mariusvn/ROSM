//! Text and symbols over the map, from zoom ~16: street names along their longest visible segment, names
//! of areas and points, house numbers, point-of-interest icons and one-way arrows. Labels are placed
//! greedily by importance and never overlap (a coarse screen grid keeps the check cheap).

use crate::icons::icon;
use crate::view::View;
use egui::{epaint::TextShape, Color32, FontId, ImageSource, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use osm::{DataSet, Prim};

/// Labels appear below this many real metres per point (about zoom 16).
const LABEL_MPP: f64 = 2.4;
/// Icons and house numbers below this (about zoom 17).
const ICON_MPP: f64 = 1.2;

/// Label colours: light on the dark JOSM map, carto's dark text on white halos on the preview map.
struct Pal {
    street: Color32,
    major: Color32,
    area: Color32,
    green: Color32,
    blue: Color32,
    house: Color32,
    halo: Color32,
    arrow: Color32,
}

fn pal() -> Pal {
    let c = Color32::from_rgb;
    match crate::style::theme() {
        crate::style::Theme::Josm => Pal {
            street: c(0xc4, 0xc9, 0xd0),
            major: c(0xe2, 0xd2, 0xb4),
            area: c(0xb9, 0xaa, 0xa1),
            green: c(0x8f, 0xbf, 0x95),
            blue: c(0x7d, 0x9f, 0xcf),
            house: c(0x8f, 0x95, 0x9e),
            halo: c(0x13, 0x15, 0x18),
            arrow: Color32::from_rgba_unmultiplied(230, 232, 236, 210),
        },
        crate::style::Theme::Carto => Pal {
            street: c(0x22, 0x22, 0x22),
            major: c(0x22, 0x22, 0x22),
            area: c(0x55, 0x55, 0x55),
            green: c(0x24, 0x6a, 0x33),
            blue: c(0x4d, 0x80, 0xb3),
            house: c(0x66, 0x66, 0x66),
            halo: Color32::from_rgba_unmultiplied(255, 255, 255, 200),
            arrow: c(0x80, 0x80, 0x80),
        },
    }
}

/// Screen boxes already used, bucketed in 64-point cells.
struct Taken {
    cells: ahash::AHashMap<(i32, i32), Vec<Rect>>,
}

impl Taken {
    fn cells(r: Rect) -> impl Iterator<Item = (i32, i32)> {
        let (x0, x1, y0, y1) = ((r.min.x / 64.0).floor() as i32, (r.max.x / 64.0).floor() as i32, (r.min.y / 64.0).floor() as i32, (r.max.y / 64.0).floor() as i32);
        (x0..=x1).flat_map(move |x| (y0..=y1).map(move |y| (x, y)))
    }
    /// Claims `r` if nothing overlaps it.
    fn claim(&mut self, r: Rect) -> bool {
        if Self::cells(r).any(|c| self.cells.get(&c).is_some_and(|v| v.iter().any(|o| o.intersects(r)))) {
            return false;
        }
        for c in Self::cells(r) {
            self.cells.entry(c).or_default().push(r);
        }
        true
    }
}

/// Text with a dark halo, rotated by `angle` around its centre `c`. Returns false when it does not fit.
fn text(painter: &Painter, taken: &mut Taken, c: Pos2, angle: f32, s: &str, font: FontId, color: Color32) -> bool {
    let g = painter.layout_no_wrap(s.to_string(), font, color);
    let size = g.size();
    let rot = egui::emath::Rot2::from_angle(angle);
    let half = rot * (size / 2.0);
    // box of the rotated text, a little padded
    let (ex, ey) = ((angle.cos().abs() * size.x + angle.sin().abs() * size.y) / 2.0, (angle.sin().abs() * size.x + angle.cos().abs() * size.y) / 2.0);
    if !taken.claim(Rect::from_center_size(c, Vec2::new(ex * 2.0 + 4.0, ey * 2.0 + 2.0))) {
        return false;
    }
    let pos = c - half;
    for d in [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0)] {
        painter.add(TextShape::new(pos + d, g.clone(), pal().halo).with_override_text_color(pal().halo).with_angle(angle));
    }
    painter.add(TextShape::new(pos, g, color).with_angle(angle));
    true
}

/// Symbol of a point of interest (openstreetmap-carto's, else one of ours) and its colour: carto's
/// categories, lightened for the dark map.
fn poi(ds: &DataSet, p: Prim) -> Option<(ImageSource<'static>, Color32)> {
    poi_for(&|k| ds.tag(p, k))
}

pub fn poi_for<'a>(t: &dyn Fn(&str) -> Option<&'a str>) -> Option<(ImageSource<'static>, Color32)> {
    let c = Color32::from_rgb;
    // brightened for the dark map; carto's own colours on the preview map
    let [gastro, health, transport, shop, leisure, amenity, grey, office] = match crate::style::theme() {
        crate::style::Theme::Josm => [c(0xe8, 0xa0, 0x4a), c(0xef, 0x6b, 0x6b), c(0x4f, 0xb3, 0xec), c(0xd0, 0x7a, 0xd0), c(0x6c, 0xcf, 0x7a), c(0xc9, 0xa0, 0x6a), c(0xa0, 0xa4, 0xaa), c(0x8a, 0xa2, 0xe0)],
        crate::style::Theme::Carto => [c(0xc7, 0x74, 0x00), c(0xbf, 0x00, 0x00), c(0x00, 0x92, 0xda), c(0xac, 0x39, 0xac), c(0x0e, 0x85, 0x17), c(0x73, 0x4a, 0x08), c(0x66, 0x66, 0x66), c(0x48, 0x63, 0xa0)],
    };
    let carto = |name: &str| crate::carto_symbols::SYMBOLS.binary_search_by(|e| e.0.cmp(name)).ok().map(|i| crate::carto_symbols::SYMBOLS[i].1.clone());
    // tag values whose symbol has another name
    let renamed = match (t("amenity"), t("highway")) {
        (Some("place_of_worship"), _) => t("religion").map(|r| format!("religion/{r}")).filter(|n| carto(n).is_some()).or(Some("amenity/place_of_worship".into())),
        (Some("bicycle_rental"), _) => Some("amenity/rental_bicycle".into()),
        (Some("car_rental"), _) => Some("amenity/rental_car".into()),
        (Some("clinic"), _) => Some("amenity/doctors".into()),
        (Some("kindergarten" | "school" | "college" | "university"), _) => None,
        (_, Some("traffic_signals")) => Some("highway/traffic_light".into()),
        _ => None,
    };
    let name = renamed.or_else(|| {
        ["amenity", "shop", "tourism", "leisure", "historic", "man_made", "highway", "natural", "barrier", "office"]
            .iter()
            .find_map(|k| t(k).map(|v| format!("{k}/{v}")).filter(|n| carto(n).is_some()))
    });
    if let Some(name) = name {
        let (dir, v) = name.split_once('/').unwrap_or(("", ""));
        let color = match dir {
            "shop" => shop,
            "leisure" => leisure,
            "man_made" | "barrier" | "religion" => grey,
            "office" => office,
            "highway" => transport,
            "tourism" if matches!(v, "hotel" | "hostel" | "motel" | "guest_house" | "apartment" | "chalet" | "camping" | "caravan_park" | "alpinehut" | "wilderness_hut") => transport,
            "amenity" if matches!(v, "restaurant" | "fast_food" | "cafe" | "bar" | "pub" | "biergarten" | "ice_cream") => gastro,
            "amenity" if matches!(v, "pharmacy" | "hospital" | "doctors" | "dentist" | "veterinary") => health,
            "amenity" if v.starts_with("parking") || v.starts_with("rental") || matches!(v, "fuel" | "charging_station" | "bicycle_parking" | "motorcycle_parking" | "bus_station" | "taxi" | "ferry" | "car_wash") => transport,
            _ => amenity,
        };
        return carto(&name).map(|s| (s, color));
    }
    // what carto draws without a symbol (a dot, or nothing): our own icons, on the editing map only
    if crate::style::theme() == crate::style::Theme::Carto {
        return None;
    }
    Some(match (t("amenity"), t("highway"), t("shop"), t("natural")) {
        (Some("school" | "kindergarten" | "college" | "university"), ..) => (icon!("school"), amenity),
        (_, Some("crossing"), ..) => (icon!("crossing"), grey),
        (_, Some("stop"), ..) => (icon!("stop"), health),
        (_, Some("street_lamp"), ..) => (icon!("street-lamp"), grey),
        (_, _, Some(_), _) => (icon!("shop"), shop),
        (.., Some("tree")) => (icon!("tree"), leisure),
        _ if t("railway") == Some("tram_stop") => (icon!("tram"), transport),
        _ if t("public_transport") == Some("platform") => (icon!("bus-stop"), transport),
        _ if t("entrance").is_some() => (icon!("entrance"), grey),
        _ if t("barrier").is_some() => (icon!("barrier"), grey),
        _ if t("amenity").is_some() || t("tourism").is_some() || t("leisure").is_some() || t("office").is_some() || t("craft").is_some() => (icon!("poi"), amenity),
        _ => return None,
    })
}

fn oneway(ds: &DataSet, p: Prim) -> i8 {
    match ds.tag(p, "oneway") {
        Some("yes" | "true" | "1") => 1,
        Some("-1" | "reverse") => -1,
        Some("no" | "false" | "0") => 0,
        _ if ds.tag(p, "junction") == Some("roundabout") || matches!(ds.tag(p, "highway"), Some("motorway" | "motorway_link")) => 1,
        _ => 0,
    }
}

/// Chevrons along a one-way road, every 90 points, pointing the way traffic goes.
fn arrows(painter: &Painter, pts: &[Pos2], dir: i8) {
    if crate::style::theme() == crate::style::Theme::Carto {
        return carto_arrows(painter, pts, dir);
    }
    let stroke = Stroke::new(1.4_f32, pal().arrow);
    let mut until_next = 45.0f32;
    for s in pts.windows(2) {
        let (a, b) = (s[0], s[1]);
        let len = (b - a).length();
        if len < 1.0 {
            continue;
        }
        let u = (b - a) / len * dir as f32;
        let n = Vec2::new(-u.y, u.x);
        let mut d = until_next;
        while d < len {
            let c = a + (b - a) * (d / len);
            if painter.clip_rect().contains(c) {
                let tip = c + u * 3.5;
                painter.add(Shape::line(vec![tip - u * 6.0 + n * 3.5, tip, tip - u * 6.0 - n * 3.5], stroke));
            }
            d += 90.0;
        }
        until_next = d - len;
    }
}

/// openstreetmap-carto's one-way marks: a small arrow (shaft and head) every 180 pixels.
fn carto_arrows(painter: &Painter, pts: &[Pos2], dir: i8) {
    let col = Color32::from_rgb(0x55, 0x55, 0x55);
    let mut until_next = 90.0f32;
    for s in pts.windows(2) {
        let (a, b) = (s[0], s[1]);
        let len = (b - a).length();
        if len < 1.0 {
            continue;
        }
        let u = (b - a) / len * dir as f32;
        let n = Vec2::new(-u.y, u.x);
        let mut d = until_next;
        while d < len {
            let c = a + (b - a) * (d / len);
            if painter.clip_rect().contains(c) {
                let tip = c + u * 5.0;
                painter.line_segment([c - u * 5.0, tip - u * 2.0], Stroke::new(1.0_f32, col));
                painter.add(Shape::convex_polygon(vec![tip, tip - u * 4.0 + n * 2.0, tip - u * 4.0 - n * 2.0], col, Stroke::NONE));
            }
            d += 180.0;
        }
        until_next = d - len;
    }
}

/// Zoom from which openstreetmap.org shows this point's symbol (0 when it has no zoom rule).
fn hidden_until(ds: &DataSet, p: Prim) -> f32 {
    let table = crate::carto_style::POI_MINZOOM;
    let mut z = 0u8;
    for &(k, v) in &ds.tags(p).0 {
        let key = format!("{}/{}", ds.strings.str(k), ds.strings.str(v));
        if let Ok(i) = table.binary_search_by(|e| e.0.cmp(key.as_str())) {
            z = z.max(table[i].1);
        }
    }
    z as f32
}

/// A point's name as carto sets it: wrapped near 45 pixels, lines centred, under the symbol.
fn text_block(painter: &Painter, taken: &mut Taken, top: Pos2, s: &str, font: FontId, color: Color32) -> bool {
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font, color, 45.0);
    job.halign = egui::Align::Center;
    let g = painter.layout_job(job);
    let r = g.rect;
    let pos = top - Vec2::new(r.center().x, r.min.y);
    let bbox = r.translate(pos.to_vec2());
    if !taken.claim(bbox.expand2(Vec2::new(2.0, 1.0))) {
        return false;
    }
    let halo = pal().halo;
    for d in [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0)] {
        painter.add(TextShape::new(pos + d, g.clone(), halo).with_override_text_color(halo));
    }
    painter.add(TextShape::new(pos, g, color));
    true
}

pub fn draw(painter: &Painter, view: &View, ds: &DataSet) {
    let mpp = view.metres_per_point();
    if mpp > LABEL_MPP {
        return;
    }
    let vis = view.visible();
    let pad = 200.0 * view.mpp();
    let found: Vec<Prim> = ds.query([vis[0] - pad, vis[1] - pad, vis[2] + pad, vis[3] + pad]).collect();
    let mut taken = Taken { cells: Default::default() };
    // the scale bar and the credits stay readable
    let r = painter.clip_rect();
    taken.claim(Rect::from_min_size(r.min, Vec2::new(150.0, 44.0)));
    taken.claim(Rect::from_min_max(r.right_bottom() - Vec2::new(480.0, 36.0), r.right_bottom()));
    let screen = |w: u32| -> Vec<Pos2> { ds.ways[w as usize].nodes.iter().map(|&n| view.to_screen(ds.nodes[n as usize].pos)).collect() };
    let rank = |p: Prim| match ds.tag(p, "highway") {
        Some("motorway" | "trunk" | "primary") => 0,
        Some("secondary" | "tertiary") => 1,
        Some("residential" | "unclassified" | "living_street" | "pedestrian" | "service") => 2,
        Some(_) => 3,
        None => 4,
    };
    let mut ways: Vec<u32> = found.iter().filter_map(|p| if let Prim::Way(w) = *p { Some(w) } else { None }).collect();
    ways.sort_by_key(|&w| rank(Prim::Way(w)));

    // one-way arrows under the text
    for &w in &ways {
        let dir = oneway(ds, Prim::Way(w));
        if dir != 0 && ds.tag(Prim::Way(w), "highway").is_some() {
            arrows(painter, &screen(w), dir);
        }
    }
    // street names along their longest visible segment
    let street_font = FontId::proportional(11.0);
    for &w in &ways {
        let p = Prim::Way(w);
        let (Some(name), Some(_)) = (ds.tag(p, "name"), ds.tag(p, "highway")) else { continue };
        if ds.ways[w as usize].is_closed() && ds.tag(p, "area") == Some("yes") {
            continue;
        }
        let pts = screen(w);
        // longest nearly straight run of segments (turns under 20°): a curving street still gets its name
        let mut best: Option<(f32, Pos2, Pos2)> = None;
        let mut i = 0;
        while i + 1 < pts.len() {
            let (mut j, mut len) = (i + 1, (pts[i + 1] - pts[i]).length());
            let dir = (pts[i + 1] - pts[i]).angle();
            while j + 1 < pts.len() {
                let d = (pts[j + 1] - pts[j]).angle() - dir;
                let turn = (d.sin()).atan2(d.cos()).abs();
                if turn > 20f32.to_radians() {
                    break;
                }
                len += (pts[j + 1] - pts[j]).length();
                j += 1;
            }
            let mid = pts[i].lerp(pts[j], 0.5);
            if painter.clip_rect().contains(mid) && best.is_none_or(|b| len > b.0) {
                best = Some((len, pts[i], pts[j]));
            }
            i = j;
        }
        let Some((len, a, b)) = best else { continue };
        let s = [a, b];
        let width = painter.layout_no_wrap(name.to_string(), street_font.clone(), pal().street).size().x;
        if len < width + 16.0 {
            continue;
        }
        let mut angle = (s[1].y - s[0].y).atan2(s[1].x - s[0].x);
        // never upside down
        if angle > std::f32::consts::FRAC_PI_2 {
            angle -= std::f32::consts::PI;
        } else if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        let color = if rank(p) == 0 { pal().major } else { pal().street };
        text(painter, &mut taken, s[0].lerp(s[1], 0.5), angle, name, street_font.clone(), color);
    }
    // points: icon, then the name under it
    let icons = mpp <= ICON_MPP;
    let small = FontId::proportional(10.0);
    for &p in &found {
        let Prim::Node(n) = p else { continue };
        if ds.tags(p).is_empty() {
            continue;
        }
        let c = view.to_screen(ds.nodes[n as usize].pos);
        if !painter.clip_rect().contains(c) {
            continue;
        }
        let mut below = c + Vec2::new(0.0, 8.0);
        let carto = crate::style::theme() == crate::style::Theme::Carto;
        if carto && ds.tag(p, "natural") == Some("tree") {
            // openstreetmap.org draws trees as canopy discs (and a trunk dot from z18), not icons
            let zf = view.step as f32 / crate::view::STEPS_PER_LEVEL as f32;
            let at = |row: &[f32; 21]| {
                let (z0, t) = (zf.floor().clamp(0.0, 20.0) as usize, zf.fract());
                row[z0] * (1.0 - t) + row[(z0 + 1).min(20)] * t
            };
            let d = at(&crate::carto_style::WIDTHS[crate::carto_style::TREE]);
            painter.circle_filled(c, d / 2.0, Color32::from_rgba_unmultiplied(144, 193, 123, 153));
            if zf >= 18.0 {
                let trunk = if zf >= 19.0 { 3.0 } else { 2.0 };
                painter.circle_filled(c, trunk / 2.0, Color32::from_rgba_unmultiplied(0x6b, 0x8d, 0x5e, 102));
            }
            continue;
        }
        let mut name_color = pal().area;
        if carto && hidden_until(ds, p) > view.step as f32 / crate::view::STEPS_PER_LEVEL as f32 {
            continue;
        }
        if let (true, Some((src, color))) = (icons, poi(ds, p)) {
            let r = Rect::from_center_size(c, Vec2::splat(16.0));
            if taken.claim(r) {
                crate::icons::paint_with(painter, src, Rect::from_center_size(c, Vec2::splat(14.0)), color);
                below = c + Vec2::new(0.0, 17.0);
                name_color = color;
            }
        } else if carto && icons && (ds.tag(p, "shop").is_some() || ds.tag(p, "office").is_some()) {
            // carto marks shops and offices it has no symbol for with a dot
            let col = if ds.tag(p, "shop").is_some() { Color32::from_rgb(0xac, 0x39, 0xac) } else { Color32::from_rgb(0x48, 0x63, 0xa0) };
            if taken.claim(Rect::from_center_size(c, Vec2::splat(7.0))) {
                painter.circle_filled(c, 3.0, col);
                below = c + Vec2::new(0.0, 6.0);
                name_color = col;
            }
        }
        if let (true, Some(name)) = (carto, ds.tag(p, "name")) {
            // carto's names are its symbol's colour, wrapped and centred under it
            if name_color == pal().area {
                continue;
            }
            text_block(painter, &mut taken, below - Vec2::new(0.0, 4.0), name, small.clone(), name_color);
        } else if let Some(name) = ds.tag(p, "name") {
            text(painter, &mut taken, below, 0.0, name, small.clone(), pal().area);
        } else if let (true, Some(h)) = (icons, ds.tag(p, "addr:housenumber")) {
            text(painter, &mut taken, c, 0.0, h, small.clone(), pal().house);
        }
    }
    // areas: name (or house number) in the middle, when the area is wide enough on screen
    for &w in &ways {
        let p = Prim::Way(w);
        if !ds.ways[w as usize].is_closed() || ds.tag(p, "highway").is_some() {
            continue;
        }
        let label = ds.tag(p, "name").or_else(|| if icons { ds.tag(p, "addr:housenumber") } else { None });
        let Some(label) = label else { continue };
        let Some(b) = ds.way_bbox(w) else { continue };
        let r = Rect::from_two_pos(view.to_screen([b[0], b[1]]), view.to_screen([b[2], b[3]]));
        let font = if ds.tag(p, "name").is_some() { small.clone() } else { FontId::proportional(9.5) };
        let width = painter.layout_no_wrap(label.to_string(), font.clone(), pal().area).size().x;
        if r.width() < width * 0.9 || r.height() < 12.0 || !painter.clip_rect().contains(r.center()) {
            continue;
        }
        let color = match (ds.tag(p, "leisure"), ds.tag(p, "landuse"), ds.tag(p, "natural"), ds.tag(p, "water")) {
            (Some("park" | "garden" | "pitch" | "playground"), ..) | (_, Some("grass" | "forest" | "meadow" | "village_green"), ..) | (_, _, Some("wood" | "scrub" | "grassland"), _) => pal().green,
            (_, _, Some("water"), _) | (.., Some(_)) => pal().blue,
            _ if ds.tag(p, "name").is_none() => pal().house,
            _ => pal().area,
        };
        // centre of the outline's vertices: inside for the compact shapes buildings usually are
        let way = &ds.ways[w as usize];
        let k = (way.nodes.len() - 1).max(1) as f64;
        let m = way.nodes[..way.nodes.len() - 1].iter().fold([0.0, 0.0], |a, &n| [a[0] + ds.nodes[n as usize].pos[0] / k, a[1] + ds.nodes[n as usize].pos[1] / k]);
        text(painter, &mut taken, view.to_screen(m), 0.0, label, font, color);
    }
}
