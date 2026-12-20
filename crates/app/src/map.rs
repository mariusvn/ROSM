//! Map view: input (modes select / draw / zoom), GPU paint callback and overlays
//! (selection, hover, virtual nodes, drawing preview, scale bar).

use crate::app::{App, Mode};
use crate::style::{self, HOVER, SEL};
use crate::view::View;
use egui::{Color32, Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, Sense, Shape, Stroke, Ui};
use osm::{DataSet, Prim, Tags};

#[derive(Default)]
enum Drag {
    #[default]
    None,
    /// Nodes with their position at drag start.
    Move { nodes: Vec<(u32, [f64; 2])>, start: [f64; 2], first: bool },
    Rotate { nodes: Vec<(u32, [f64; 2])>, center: [f64; 2], a0: f64, first: bool },
    Scale { nodes: Vec<(u32, [f64; 2])>, center: [f64; 2], d0: f64, first: bool },
    Rubber { start: Pos2 },
    ZoomBox { start: Pos2 },
}

#[derive(Default)]
pub struct MapState {
    pub mouse: Option<[f64; 2]>,
    /// Corners clicked so far in "Draw buildings".
    pub building: Vec<[f64; 2]>,
    pub hover_text: Option<String>,
    pub measure: Option<String>,
    /// Heading of the segment being drawn, degrees from north.
    pub heading: Option<f64>,
    pub hover: Option<Prim>,
    drag: Drag,
    draw_last: Option<u32>,
    draw_way: Option<u32>,
    wheel: f32,
}

impl MapState {
    pub fn reset(&mut self) {
        *self = MapState { mouse: self.mouse, ..Default::default() };
    }

    /// The way being drawn, when its last node is the one just placed (for "Follow line").
    pub fn draw_way_last(&self) -> Option<u32> {
        self.draw_way.filter(|_| self.draw_last.is_some())
    }

    pub fn set_draw_last(&mut self, n: u32) {
        self.draw_last = Some(n);
    }

    pub fn finish_draw(&mut self) {
        self.building.clear();
        self.draw_last = None;
        self.draw_way = None;
        self.measure = None;
        self.heading = None;
    }

    pub fn drawing(&self) -> bool {
        self.draw_last.is_some()
    }
}

const NODE_R: f32 = 7.0;
const WAY_R: f32 = 5.0;

/// Is this node drawn at the current zoom (or part of the selection)?
fn node_visible(ds: &DataSet, n: u32, mpp: f64, sel: &[Prim]) -> bool {
    let st = style::node_style(&ds.nodes[n as usize], ds.node_use(n));
    st.max_mpp as f64 >= mpp || sel.contains(&Prim::Node(n)) || sel.iter().any(|p| matches!(p, Prim::Way(w) if ds.ways[*w as usize].nodes.contains(&n)))
}

fn point_in_ring(ds: &DataSet, w: u32, p: [f64; 2]) -> bool {
    let nodes = &ds.ways[w as usize].nodes;
    let mut inside = false;
    for s in nodes.windows(2) {
        let (a, b) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

/// Is `m` on the drawn part of area `w`? Same rule as the renderer: a thick area shows only its inner
/// band (so a big landuse is not picked from its middle), a thin one is filled completely.
/// `d`: distance from `m` to the outline, in points.
fn in_visible_fill(ds: &DataSet, w: u32, m: [f64; 2], d: f64, mpp: f64) -> bool {
    if !point_in_ring(ds, w, m) {
        return false;
    }
    let nodes = &ds.ways[w as usize].nodes;
    let (mut a2, mut per) = (0.0, 0.0);
    for s in nodes.windows(2) {
        let (p, q) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
        a2 += p[0] * q[1] - q[0] * p[1];
        per += (q[0] - p[0]).hypot(q[1] - p[1]);
    }
    let thick = per > 0.0 && a2.abs() / 2.0 / per / mpp >= crate::render::BAND_PT as f64;
    !thick || d <= crate::render::BAND_PT as f64
}

/// Objects under the pointer, best first: nodes, then ways by outline distance, then filled areas.
pub fn pick(ds: &DataSet, view: &View, at: Pos2, sel: &[Prim]) -> Vec<Prim> {
    pick_with(ds, view, at, sel, true)
}

/// `areas`: also the interior of filled areas. Never for starting a drag, so a rubber band drawn over
/// a park does not move the park.
pub fn pick_with(ds: &DataSet, view: &View, at: Pos2, sel: &[Prim], areas_too: bool) -> Vec<Prim> {
    let mpp = view.mpp();
    let m = view.to_merc(at);
    let tol = NODE_R as f64 * mpp;
    let mut nodes: Vec<(f64, Prim)> = Vec::new();
    let mut ways: Vec<(f64, Prim)> = Vec::new();
    let mut areas: Vec<(f64, Prim)> = Vec::new();
    for p in ds.query([m[0] - tol, m[1] - tol, m[0] + tol, m[1] + tol]) {
        match p {
            Prim::Node(n) => {
                let q = ds.nodes[n as usize].pos;
                let d = (q[0] - m[0]).hypot(q[1] - m[1]) / mpp;
                if d <= NODE_R as f64 && node_visible(ds, n, mpp, sel) {
                    nodes.push((d, p));
                }
            }
            Prim::Way(w) => {
                let way = &ds.ways[w as usize];
                let d = way.nodes.windows(2).map(|s| osm::seg_dist(m, ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos).0).fold(f64::MAX, f64::min) / mpp;
                if d <= WAY_R as f64 {
                    ways.push((d, p));
                } else if areas_too && way.is_closed() && style::way_style(ds, way).fill.is_some() && in_visible_fill(ds, w, m, d, mpp) {
                    let b = ds.way_bbox(w).unwrap();
                    areas.push(((b[2] - b[0]) * (b[3] - b[1]), p));
                }
            }
            Prim::Rel(_) => {}
        }
    }
    for v in [&mut nodes, &mut ways, &mut areas] {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    nodes.into_iter().chain(ways).chain(areas).map(|x| x.1).collect()
}

pub fn describe(ds: &DataSet, presets: &presets::Presets, p: Prim) -> String {
    let id = ds.meta(p).id;
    let kind = match p {
        Prim::Node(_) => "nœud",
        Prim::Way(_) => "way",
        Prim::Rel(_) => "relation",
    };
    let name = ds.tag(p, "name").or_else(|| ds.tag(p, "ref")).or_else(|| ds.tag(p, "addr:housenumber"));
    let preset = presets.best(crate::panels::target(ds, p), &|k| ds.tag(p, k).map(str::to_string)).map(|i| presets.items[i].name.as_str());
    match (name, preset) {
        (Some(n), Some(pr)) => format!("{n} ({pr}, {kind} {id})"),
        (Some(n), None) => format!("{n} ({kind} {id})"),
        (None, Some(pr)) => format!("{pr} ({kind} {id})"),
        (None, None) => format!("{kind} {id}"),
    }
}

/// Nodes moved by dragging the selection.
fn sel_nodes(ds: &DataSet, sel: &[Prim]) -> Vec<(u32, [f64; 2])> {
    let mut ns: Vec<u32> = Vec::new();
    for &p in sel {
        match p {
            Prim::Node(n) => ns.push(n),
            Prim::Way(w) => ns.extend(&ds.ways[w as usize].nodes),
            Prim::Rel(_) => {}
        }
    }
    ns.sort_unstable();
    ns.dedup();
    ns.into_iter().map(|n| (n, ds.nodes[n as usize].pos)).collect()
}

fn centroid(nodes: &[(u32, [f64; 2])]) -> [f64; 2] {
    let n = nodes.len().max(1) as f64;
    nodes.iter().fold([0.0, 0.0], |a, x| [a[0] + x.1[0] / n, a[1] + x.1[1] / n])
}

/// Midpoint handle of a selected way segment under the pointer: (way, insert index, position).
fn virtual_node(ds: &DataSet, view: &View, sel: &[Prim], at: Pos2) -> Option<(u32, usize, [f64; 2])> {
    for &p in sel {
        let Prim::Way(w) = p else { continue };
        let nodes = &ds.ways[w as usize].nodes;
        for (i, s) in nodes.windows(2).enumerate() {
            let (a, b) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
            let (sa, sb) = (view.to_screen(a), view.to_screen(b));
            if (sb - sa).length() < 4.0 * NODE_R {
                continue;
            }
            if (sa.lerp(sb, 0.5) - at).length() <= NODE_R - 1.0 {
                return Some((w, i + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]));
            }
        }
    }
    None
}

fn wheel(app: &mut App, ui: &Ui, at: Pos2) {
    let mut steps = 0;
    ui.input(|i| {
        for e in &i.events {
            if let Event::MouseWheel { unit, delta, .. } = e {
                match unit {
                    MouseWheelUnit::Line | MouseWheelUnit::Page => steps += delta.y.signum() as i32,
                    MouseWheelUnit::Point => {
                        // touchpads: one step per 50 points of scroll
                        app.map.wheel += delta.y;
                        while app.map.wheel.abs() >= 50.0 {
                            steps += app.map.wheel.signum() as i32;
                            app.map.wheel -= 50.0 * app.map.wheel.signum();
                        }
                    }
                }
            }
        }
    });
    if steps != 0 {
        app.view.zoom_at(steps, at);
    }
}

fn select_mode(app: &mut App, ui: &Ui, resp: &egui::Response) {
    let Some(li) = app.active else { return };
    let mods: Modifiers = ui.input(|i| i.modifiers);
    let view = app.view.clone();
    let l = &mut app.layers[li];

    if resp.clicked_by(PointerButton::Primary) {
        let at = resp.interact_pointer_pos().unwrap();
        let under = pick(&l.ds, &view, at, &l.sel);
        if mods.alt && !under.is_empty() {
            // cycle through the objects stacked under the pointer
            let cur = under.iter().position(|p| l.sel.contains(p));
            let next = under[cur.map_or(0, |c| (c + 1) % under.len())];
            l.sel = vec![next];
        } else {
            match (under.first(), mods.command, mods.shift) {
                (Some(&p), true, _) => {
                    if let Some(i) = l.sel.iter().position(|&x| x == p) {
                        l.sel.remove(i);
                    } else {
                        l.sel.push(p);
                    }
                }
                (Some(&p), false, true) => {
                    if !l.sel.contains(&p) {
                        l.sel.push(p);
                    }
                }
                (Some(&p), false, false) => l.sel = vec![p],
                (None, false, false) => l.sel.clear(),
                (None, ..) => {}
            }
        }
    }

    if resp.drag_started_by(PointerButton::Primary) {
        let at = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
        let m = view.to_merc(at);
        app.map.drag = if mods.command && mods.shift && !l.sel.is_empty() {
            let nodes = sel_nodes(&l.ds, &l.sel);
            let c = centroid(&nodes);
            Drag::Rotate { nodes, center: c, a0: (m[1] - c[1]).atan2(m[0] - c[0]), first: true }
        } else if mods.command && mods.alt && !l.sel.is_empty() {
            let nodes = sel_nodes(&l.ds, &l.sel);
            let c = centroid(&nodes);
            Drag::Scale { nodes, center: c, d0: (m[0] - c[0]).hypot(m[1] - c[1]).max(1e-6), first: true }
        } else if let Some((w, idx, pos)) = virtual_node(&l.ds, &view, &l.sel, at) {
            // dragging a segment midpoint inserts a node there
            let mut e = l.ds.edit();
            let n = e.add_node(pos, Tags::default());
            let mut list = e.ds().ways[w as usize].nodes.clone();
            list.insert(idx, n);
            e.set_way_nodes(w, list);
            e.commit("Ajouter un nœud");
            Drag::Move { nodes: vec![(n, pos)], start: m, first: false }
        } else {
            let under = pick_with(&l.ds, &view, at, &l.sel, false);
            match under.first() {
                Some(&p) if !mods.shift && !mods.command => {
                    if !l.sel.contains(&p) {
                        l.sel = vec![p];
                    }
                    Drag::Move { nodes: sel_nodes(&l.ds, &l.sel), start: m, first: true }
                }
                _ => Drag::Rubber { start: at },
            }
        };
    }

    if resp.dragged_by(PointerButton::Primary) {
        if let Some(cur) = resp.interact_pointer_pos() {
            let m = view.to_merc(cur);
            let (name, moves): (&str, Vec<(u32, [f64; 2])>) = match &mut app.map.drag {
                Drag::Move { nodes, start, .. } => {
                    let (dx, dy) = (m[0] - start[0], m[1] - start[1]);
                    app.map.measure = Some(format!("déplacement {:.2} m", dx.hypot(dy) / osm::merc_scale(*start)).replace('.', ","));
                    ("Déplacer", nodes.iter().map(|&(n, p)| (n, [p[0] + dx, p[1] + dy])).collect())
                }
                Drag::Rotate { nodes, center, a0, .. } => {
                    let a = (m[1] - center[1]).atan2(m[0] - center[0]) - *a0;
                    app.map.measure = Some(format!("rotation {:.1}°", a.to_degrees()).replace('.', ","));
                    let (s, c) = a.sin_cos();
                    ("Pivoter", nodes.iter().map(|&(n, p)| {
                        let (x, y) = (p[0] - center[0], p[1] - center[1]);
                        (n, [center[0] + x * c - y * s, center[1] + x * s + y * c])
                    }).collect())
                }
                Drag::Scale { nodes, center, d0, .. } => {
                    let k = (m[0] - center[0]).hypot(m[1] - center[1]) / *d0;
                    app.map.measure = Some(format!("échelle ×{k:.3}").replace('.', ","));
                    ("Redimensionner", nodes.iter().map(|&(n, p)| (n, [center[0] + (p[0] - center[0]) * k, center[1] + (p[1] - center[1]) * k])).collect())
                }
                _ => ("", Vec::new()),
            };
            if !moves.is_empty() {
                let first = match &mut app.map.drag {
                    Drag::Move { first, .. } | Drag::Rotate { first, .. } | Drag::Scale { first, .. } => std::mem::replace(first, false),
                    _ => false,
                };
                let mut e = l.ds.edit();
                for (n, p) in moves {
                    e.move_node(n, p);
                }
                // one undo step per drag: later frames fold into the first
                e.commit_with(name, !first);
            }
        }
    }

    if resp.drag_stopped_by(PointerButton::Primary) {
        if let Drag::Rubber { start } = app.map.drag {
            if let Some(end) = resp.interact_pointer_pos() {
                let r = Rect::from_two_pos(start, end);
                let (a, b) = (view.to_merc(r.left_bottom()), view.to_merc(r.right_top()));
                let inside = |p: [f64; 2]| p[0] >= a[0] && p[0] <= b[0] && p[1] >= a[1] && p[1] <= b[1];
                let ds = &l.ds;
                let mpp = view.mpp();
                let mut found: Vec<Prim> = ds
                    .query([a[0], a[1], b[0], b[1]])
                    .filter(|&p| match p {
                        Prim::Node(n) => inside(ds.nodes[n as usize].pos) && node_visible(ds, n, mpp, &[]),
                        Prim::Way(w) => ds.ways[w as usize].nodes.iter().all(|&n| inside(ds.nodes[n as usize].pos)),
                        Prim::Rel(_) => false,
                    })
                    .collect();
                found.sort();
                if !(mods.shift || mods.command) {
                    l.sel.clear();
                }
                for p in found {
                    if !l.sel.contains(&p) {
                        l.sel.push(p);
                    }
                }
            }
        }
        app.map.drag = Drag::None;
        app.map.measure = None;
        app.map.heading = None;
    }
}

enum Target {
    Node(u32),
    Segment(u32, usize, [f64; 2]),
    Empty([f64; 2]),
}

fn draw_target(ds: &DataSet, view: &View, at: Pos2, sel: &[Prim]) -> Target {
    let m = view.to_merc(at);
    let mpp = view.mpp();
    let tol = NODE_R as f64 * mpp;
    let mut best_node: Option<(f64, u32)> = None;
    let mut best_seg: Option<(f64, u32, usize, [f64; 2])> = None;
    for p in ds.query([m[0] - tol, m[1] - tol, m[0] + tol, m[1] + tol]) {
        match p {
            Prim::Node(n) => {
                let q = ds.nodes[n as usize].pos;
                let d = (q[0] - m[0]).hypot(q[1] - m[1]) / mpp;
                if d <= NODE_R as f64 && best_node.is_none_or(|b| d < b.0) && (node_visible(ds, n, mpp, sel) || d <= 4.0) {
                    best_node = Some((d, n));
                }
            }
            Prim::Way(w) => {
                for (i, s) in ds.ways[w as usize].nodes.windows(2).enumerate() {
                    let (a, b) = (ds.nodes[s[0] as usize].pos, ds.nodes[s[1] as usize].pos);
                    let (d, t) = osm::seg_dist(m, a, b);
                    let d = d / mpp;
                    if d <= WAY_R as f64 && best_seg.is_none_or(|x| d < x.0) {
                        best_seg = Some((d, w, i + 1, [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]));
                    }
                }
            }
            Prim::Rel(_) => {}
        }
    }
    match (best_node, best_seg) {
        (Some((_, n)), _) => Target::Node(n),
        (None, Some((_, w, i, p))) => Target::Segment(w, i, p),
        _ => Target::Empty(m),
    }
}

fn draw_mode(app: &mut App, resp: &egui::Response) {
    if app.active.is_none() {
        let n = app.layers.len() + 1;
        app.add_layer(format!("Calque {n}"), DataSet::new(), None, None);
    }
    let li = app.active.unwrap();
    let view = app.view.clone();
    let l = &mut app.layers[li];
    // the way being drawn may have been undone or deleted
    if app.map.draw_way.is_some_and(|w| !l.ds.is_live(Prim::Way(w))) || app.map.draw_last.is_some_and(|n| !l.ds.is_live(Prim::Node(n))) {
        app.map.finish_draw();
    }
    if let (Some(last), Some(at)) = (app.map.draw_last, resp.hover_pos()) {
        let a = l.ds.nodes[last as usize].pos;
        let b = view.to_merc(at);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy) / osm::merc_scale(a);
        let heading = (90.0 - dy.atan2(dx).to_degrees()).rem_euclid(360.0);
        app.map.measure = Some(format!("dist. {len:.1} m").replace('.', ","));
        app.map.heading = Some(heading);
    }
    if !resp.clicked_by(PointerButton::Primary) {
        return;
    }
    let at = resp.interact_pointer_pos().unwrap();
    let target = draw_target(&l.ds, &view, at, &l.sel);
    let mut e = l.ds.edit();
    let n = match target {
        Target::Node(n) => n,
        Target::Segment(w, i, p) => {
            let n = e.add_node(p, Tags::default());
            let mut list = e.ds().ways[w as usize].nodes.clone();
            list.insert(i, n);
            e.set_way_nodes(w, list);
            n
        }
        Target::Empty(p) => e.add_node(p, Tags::default()),
    };
    let mut done = false;
    match (app.map.draw_last, app.map.draw_way) {
        (None, _) => {
            // continue a selected way when starting from one of its ends
            let cont = l.sel.iter().find_map(|&p| match p {
                Prim::Way(w) => {
                    let ns = &e.ds().ways[w as usize].nodes;
                    (!e.ds().ways[w as usize].is_closed() && (ns.first() == Some(&n) || ns.last() == Some(&n))).then_some(w)
                }
                _ => None,
            });
            app.map.draw_way = cont;
            app.map.draw_last = Some(n);
        }
        (Some(last), _) if last == n => done = true,
        (Some(last), Some(w)) => {
            let mut list = e.ds().ways[w as usize].nodes.clone();
            let closes = list.first() == Some(&n) || list.last() == Some(&n);
            if list.first() == Some(&last) {
                list.insert(0, n);
            } else {
                list.push(n);
            }
            e.set_way_nodes(w, list);
            app.map.draw_last = Some(n);
            done = closes;
        }
        (Some(last), None) => {
            let w = e.add_way(vec![last, n], Tags::default());
            app.map.draw_way = Some(w);
            app.map.draw_last = Some(n);
        }
    }
    e.commit("Dessiner");
    l.sel = match app.map.draw_way {
        Some(w) => vec![Prim::Way(w)],
        None => vec![Prim::Node(n)],
    };
    if done {
        app.map.finish_draw();
    }
}

fn zoom_mode(app: &mut App, ui: &Ui, resp: &egui::Response) {
    let _ = ui;
    if resp.clicked_by(PointerButton::Primary) {
        app.view.zoom_at(2, resp.interact_pointer_pos().unwrap());
    }
    if resp.clicked_by(PointerButton::Secondary) {
        app.view.zoom_at(-2, resp.interact_pointer_pos().unwrap());
    }
    if resp.drag_started_by(PointerButton::Primary) {
        app.map.drag = Drag::ZoomBox { start: ui.input(|i| i.pointer.press_origin()).unwrap_or_default() };
    }
    if resp.drag_stopped_by(PointerButton::Primary) {
        if let (Drag::ZoomBox { start }, Some(end)) = (&app.map.drag, resp.interact_pointer_pos()) {
            let r = Rect::from_two_pos(*start, end);
            if r.width() > 4.0 && r.height() > 4.0 {
                let (a, b) = (app.view.to_merc(r.left_bottom()), app.view.to_merc(r.right_top()));
                app.view.fit([a[0], a[1], b[0], b[1]]);
            }
        }
        app.map.drag = Drag::None;
    }
}

fn scale_bar(painter: &egui::Painter, view: &View) {
    let m = view.metres_per_point() * 100.0;
    let p = 10f64.powf(m.log10().floor());
    let nice = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * p).filter(|&v| v <= m).last().unwrap_or(p);
    let w = (nice / view.metres_per_point()) as f32;
    let o = view.rect.left_top() + egui::vec2(12.5, 10.0);
    let c = crate::theme::ICON;
    let s = Stroke::new(1.0_f32, c);
    painter.add(Shape::line(vec![o, o + egui::vec2(0.0, 7.5), o + egui::vec2(w, 7.5), o + egui::vec2(w, 0.0)], s));
    painter.line_segment([o + egui::vec2(w / 2.0, 3.0), o + egui::vec2(w / 2.0, 7.5)], s);
    let label = if nice >= 1000.0 { format!("{} km", nice / 1000.0) } else { format!("{nice} m") };
    painter.text(o + egui::vec2(0.0, 10.0), egui::Align2::LEFT_TOP, label.replace('.', ","), egui::FontId::proportional(11.0), c);
}

/// Data credit, bottom right, as a small boxed label.
fn attribution(painter: &egui::Painter, rect: Rect, text: String) {
    let font = egui::FontId::proportional(11.0);
    let g = painter.layout_no_wrap(text, font, crate::theme::WEAK);
    let b = Rect::from_min_size(rect.right_bottom() - egui::vec2(10.0 + g.size().x + 16.0, 10.0 + g.size().y + 6.0), g.size() + egui::vec2(16.0, 6.0));
    painter.rect(b, 3.0, crate::theme::BAR, Stroke::new(1.0_f32, crate::theme::GROUP_SEP), egui::StrokeKind::Inside);
    painter.galley(b.min + egui::vec2(8.0, 3.0), g, crate::theme::WEAK);
}

fn way_points(ds: &DataSet, view: &View, w: u32) -> Vec<Pos2> {
    ds.ways[w as usize].nodes.iter().map(|&n| view.to_screen(ds.nodes[n as usize].pos)).collect()
}

fn overlays(app: &App, painter: &egui::Painter, hover_pos: Option<Pos2>) {
    let Some(l) = app.layer() else { return };
    let (ds, view) = (&l.ds, &app.view);
    let vis = view.visible();
    let on_screen = |p: Prim| ds.prim_bbox(p).is_some_and(|b| !(b[2] < vis[0] || b[0] > vis[2] || b[3] < vis[1] || b[1] > vis[3]));
    if let Some(h) = app.map.hover.filter(|h| !l.sel.contains(h)) {
        match h {
            Prim::Way(w) => {
                painter.add(Shape::line(way_points(ds, view, w), Stroke::new(1.0_f32, HOVER)));
            }
            Prim::Node(n) => {
                painter.rect_stroke(Rect::from_center_size(view.to_screen(ds.nodes[n as usize].pos), egui::vec2(9.0, 9.0)), 0.0, Stroke::new(1.0_f32, HOVER), egui::StrokeKind::Middle);
            }
            Prim::Rel(_) => {}
        }
    }
    let mut sel_nodes: Vec<u32> = Vec::new();
    for &p in l.sel.iter().filter(|&&p| on_screen(p)) {
        match p {
            Prim::Way(w) => {
                let pts = way_points(ds, view, w);
                painter.add(Shape::line(pts.clone(), Stroke::new(4.5_f32, Color32::WHITE)));
                painter.add(Shape::line(pts.clone(), Stroke::new(2.5_f32, SEL)));
                sel_nodes.extend(&ds.ways[w as usize].nodes);
                for s in pts.windows(2) {
                    if (s[1] - s[0]).length() >= 4.0 * NODE_R {
                        let c = s[0].lerp(s[1], 0.5);
                        let st = Stroke::new(1.0_f32, Color32::from_gray(230));
                        painter.line_segment([c - egui::vec2(3.0, 0.0), c + egui::vec2(3.0, 0.0)], st);
                        painter.line_segment([c - egui::vec2(0.0, 3.0), c + egui::vec2(0.0, 3.0)], st);
                    }
                }
            }
            Prim::Node(n) => {
                painter.rect_filled(Rect::from_center_size(view.to_screen(ds.nodes[n as usize].pos), egui::vec2(8.0, 8.0)), 0.0, SEL);
            }
            Prim::Rel(_) => {}
        }
    }
    if view.mpp() < 4.0 {
        for n in sel_nodes {
            painter.rect_filled(Rect::from_center_size(view.to_screen(ds.nodes[n as usize].pos), egui::vec2(5.0, 5.0)), 0.0, SEL);
        }
    }
    match &app.map.drag {
        Drag::Rubber { start } | Drag::ZoomBox { start } => {
            if let Some(h) = hover_pos {
                let r = Rect::from_two_pos(*start, h);
                painter.rect(r, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18), Stroke::new(1.0_f32, Color32::WHITE), egui::StrokeKind::Middle);
            }
        }
        _ => {}
    }
    if let (Mode::Draw, Some(last), Some(h)) = (app.mode, app.map.draw_last, hover_pos) {
        let a = view.to_screen(ds.nodes[last as usize].pos);
        painter.add(Shape::dashed_line(&[a, h], Stroke::new(1.5_f32, Color32::from_rgb(255, 230, 120)), 6.0, 4.0));
    }
    crate::building3d::hints(app, painter);
}

pub fn map_ui(app: &mut App, ui: &mut Ui, frame: &mut eframe::Frame) {
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    app.view.rect = rect;
    app.view.ppp = ui.ctx().pixels_per_point();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, style::background());
    if let (Some(i), true) = (app.imagery.active, app.imagery.visible) {
        let op = app.imagery.opacity;
        app.imagery.draw(ui.ctx(), &painter, &app.view, i, op);
    }

    let hover_pos = resp.hover_pos();
    app.map.mouse = hover_pos.map(|p| app.view.to_merc(p));
    if let Some(at) = hover_pos {
        wheel(app, ui, at);
    }
    if resp.dragged_by(PointerButton::Secondary) || resp.dragged_by(PointerButton::Middle) {
        app.view.pan_points(resp.drag_delta());
    }
    match app.mode {
        Mode::Select => select_mode(app, ui, &resp),
        Mode::Draw => draw_mode(app, &resp),
        Mode::Zoom => zoom_mode(app, ui, &resp),
        Mode::Building => app.building_mode(&resp),
    }
    // hover
    app.map.hover = None;
    app.map.hover_text = None;
    if let (Some(at), Some(li), Drag::None) = (hover_pos, app.active, &app.map.drag) {
        let l = &app.layers[li];
        if let Some(&p) = pick(&l.ds, &app.view, at, &l.sel).first() {
            app.map.hover_text = Some(describe(&l.ds, &app.presets, p));
            app.map.hover = Some(p);
        }
    }

    if let (Some(m2d), Some(rs)) = (app.map2d.as_mut(), frame.wgpu_render_state()) {
        let mut layers: Vec<(&crate::render::LayerGpu, f32)> = Vec::new();
        for (i, l) in app.layers.iter().enumerate() {
            if l.visible && Some(i) != app.active {
                layers.push((&l.gpu, 0.45));
            }
        }
        if let Some(l) = app.active.map(|i| &app.layers[i]).filter(|l| l.visible) {
            layers.push((&l.gpu, 1.0));
        }
        painter.add(m2d.frame(rs, &app.view, &layers));
    }
    if let Some(l) = app.layer().filter(|l| l.visible) {
        crate::labels::draw(&painter, &app.view, &l.ds);
    }
    overlays(app, &painter, hover_pos);
    if app.mode == Mode::Building {
        app.building_preview(&painter, hover_pos);
    }
    scale_bar(&painter, &app.view);
    let credits: Vec<String> = [
        (!app.layers.is_empty()).then(|| "Données © contributeurs OpenStreetMap".to_string()),
        app.imagery.active_source().map(|s| format!("Imagerie : {}", s.attribution)),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !credits.is_empty() {
        attribution(&painter, rect, credits.join("   "));
    }
    if app.show_perf {
        let (nodes, ways): (usize, usize) = app.layers.iter().map(|l| (l.ds.nodes.len(), l.ds.ways.len())).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let lines = [
            format!("image précédente : {:.1} ms CPU", app.perf.0),
            format!("tuiles reconstruites : {}", app.perf.1),
            format!("{nodes} nœuds, {ways} ways"),
        ];
        for (i, l) in lines.iter().enumerate() {
            painter.text(rect.right_top() + egui::vec2(-10.0, 12.0 + 16.0 * i as f32), egui::Align2::RIGHT_TOP, l, egui::FontId::monospace(12.0), crate::theme::TEXT);
        }
    }
    if app.layers.is_empty() {
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Ouvrez un fichier .osm (Ctrl+O) ou créez un calque (Ctrl+N)", egui::FontId::proportional(15.0), crate::theme::WEAK);
    }
    let cursor = match (app.mode, &app.map.drag) {
        (_, Drag::Move { .. }) => egui::CursorIcon::Grabbing,
        (Mode::Draw | Mode::Building, _) => egui::CursorIcon::Crosshair,
        (Mode::Zoom, _) => egui::CursorIcon::ZoomIn,
        _ if app.map.hover.is_some() => egui::CursorIcon::PointingHand,
        _ => egui::CursorIcon::Default,
    };
    if resp.hovered() {
        ui.ctx().set_cursor_icon(cursor);
    }
}
