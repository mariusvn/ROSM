//! "Bâtiment 3D" panel: the 3D tags of the selected buildings (port of the josm-3d-buildings TagEditor,
//! QuickInput, RoofPicker, Live and MapHints, kept to what is used daily).
//!
//! Every control previews before writing: hovering a roof, a pitch, a direction or a colour, or typing in a
//! field or the quick input, shows the result in the 3D view and on the map; a click or Enter writes it as
//! one undo step. Nothing is written by a preview.

use crate::app::App;
use crate::theme as t;
use b3d::mesher::{self, Hint};
use b3d::quick::{self, SHAPES};
use b3d::s3db::Roof;
use egui::{Color32, Key, Pos2, Rect, Sense, Stroke, TextEdit, Ui, Vec2};
use osm::{DataSet, Prim};

/// Tag changes: a None value removes the tag.
pub type Tags = Vec<(String, Option<String>)>;

#[derive(Default)]
pub struct Editor {
    pub quick: String,
    /// Give the quick input the keyboard on the next frame (Alt+Shift+B).
    pub focus_quick: bool,
    /// Field being typed in, and its text.
    edit: Option<(&'static str, String)>,
    /// All 14 roof shapes shown, not only the common ones.
    more_shapes: bool,
    /// Height scale of the gauge (kept while dragging), mark being dragged, value under the pointer.
    gauge_max: f64,
    gauge_drag: Option<(usize, f64)>,
    /// Compass and pitch dial values while the mouse button is down.
    compass: Option<f64>,
    dial: Option<f64>,
    /// Frame it was set in, buildings, tag changes.
    preview: Option<(u64, Vec<Prim>, Tags)>,
}

impl Editor {
    /// The preview, if the panel set one this frame or the previous one (a closed panel previews nothing).
    pub fn live(&self, frame: u64) -> Option<(&[Prim], &[(String, Option<String>)])> {
        self.preview.as_ref().filter(|p| frame <= p.0 + 1).map(|p| (&p.1[..], &p.2[..]))
    }
}

/// Buildings and parts the panel acts on: selected ones, or those that own a selected node.
pub fn targets(ds: &DataSet, sel: &[Prim]) -> Vec<Prim> {
    let mut out: Vec<Prim> = Vec::new();
    for &p in sel {
        let found = match p {
            _ if mesher::is_candidate(ds, p) => vec![p],
            Prim::Node(n) => ds.parent_ways(n).into_iter().map(Prim::Way).filter(|&w| mesher::is_candidate(ds, w)).collect(),
            _ => vec![],
        };
        for q in found {
            if !out.contains(&q) {
                out.push(q);
            }
        }
        if out.len() >= 200 {
            break;
        }
    }
    out
}

/// The value all targets share: Some(value or None when absent), None when they differ.
fn common<'a>(ds: &'a DataSet, ts: &[Prim], k: &str) -> Option<Option<&'a str>> {
    let first = ds.tag(ts[0], k);
    ts.iter().all(|&p| ds.tag(p, k) == first).then_some(first)
}

fn one(k: &str, v: Option<&str>) -> Tags {
    vec![(k.to_string(), v.map(str::to_string))]
}

enum Act {
    /// The same changes on every target; `angle` becomes roof:height per building.
    All(Tags, Option<f64>, &'static str),
    /// Changes computed per building.
    Each(Vec<(Prim, Tags)>, &'static str),
}

pub fn panel(app: &mut App, ui: &mut Ui) {
    let frame = ui.ctx().cumulative_frame_nr();
    let Some(li) = app.active else { return crate::panels::message(ui, "Aucun calque") };
    let ds = &app.layers[li].ds;
    let ts = targets(ds, &app.layers[li].sel);
    if ts.is_empty() {
        app.editor3d.preview = None;
        return crate::panels::message(ui, "Sélectionnez un bâtiment ou une partie (carte ou 3D)");
    }
    let presets = &app.presets;
    let rs = app.render_state.clone();
    let v3 = &mut app.view3d;
    let ed = &mut app.editor3d;
    let mut want: Option<Tags> = None;
    let mut act: Option<Act> = None;
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        // what is selected, as a renderer sees it
        let summary = if ts.len() == 1 {
            let h = mesher::hint(ds, ts[0], None);
            let what = crate::map::describe(ds, presets, ts[0]);
            match h {
                Some(h) => format!("{what} · {} m ({}) · {}", quick::fmt(h.top), h.source, shape_label(h.shape)),
                None => what,
            }
        } else {
            format!("{} bâtiments ou parties", ts.len())
        };
        ui.label(egui::RichText::new(summary).color(t::TEXT));

        // quick input
        let r = ui.add(TextEdit::singleline(&mut ed.quick).desired_width(f32::INFINITY).hint_text("12m 4n gabled NE tuile · min3 t2.5 croupe ardoise"));
        if std::mem::take(&mut ed.focus_quick) {
            r.request_focus();
        }
        let q = quick::parse(&ed.quick);
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            ed.quick.clear();
        } else if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && (!q.tags.is_empty() || q.angle.is_some()) {
            act = Some(Act::All(q.tags.iter().map(|t| (t.0.clone(), Some(t.1.clone()))).collect(), q.angle, "Saisie rapide 3D"));
            ed.quick.clear();
        } else if !ed.quick.trim().is_empty() {
            let mut tags: Tags = q.tags.iter().map(|t| (t.0.clone(), Some(t.1.clone()))).collect();
            if let Some(a) = q.angle {
                tags.extend([("roof:angle".into(), Some(quick::fmt(a))), ("roof:height".into(), None)]);
            }
            want = Some(tags);
            let note = if q.unknown.is_empty() { "Entrée : appliquer · Échap : annuler".to_string() } else { format!("Inconnu : {}", q.unknown.join(", ")) };
            ui.label(egui::RichText::new(note).size(11.0).color(if q.unknown.is_empty() { t::WEAK } else { t::ERROR }));
        }

        // volume: the gauge shows what the preview would give
        section(ui, "Volume");
        let shown = mesher::hint(ds, ts[0], ed.live(frame).filter(|v| v.0.contains(&ts[0])).map(|v| v.1));
        ui.horizontal(|ui| {
            gauge(ui, ed, shown.as_ref(), &mut want, &mut act);
            ui.vertical(|ui| {
                for (label, key) in [("Hauteur", "height"), ("Niveaux", "building:levels"), ("Base", "min_height")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new(label).color(t::WEAK)));
                        field(ui, ed, ds, &ts, key, 46.0, &mut want, &mut act);
                        if let Some(h) = &shown {
                            let note = match key {
                                "height" if h.source != "height" => Some((format!("= {} m · {}", quick::fmt(h.top), h.source), h.source == "défaut")),
                                "height" => Some((format!("= {} m", quick::fmt(h.top)), false)),
                                "min_height" if common(ds, &ts, "min_height").flatten().is_none() => Some((format!("= {} m · défaut", quick::fmt(h.min_height)), false)),
                                _ => None,
                            };
                            if let Some((n, warn)) = note {
                                ui.label(egui::RichText::new(n).size(11.0).color(if warn { t::WARN } else { t::WEAK }));
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_space(56.0);
                    for (label, d) in [("− niveau", -1.0), ("+ niveau", 1.0)] {
                        if ui.small_button(label).on_hover_text("Un niveau de plus ou de moins (niveaux, et hauteur si elle est tagguée)").clicked() {
                            act = Some(Act::Each(ts.iter().map(|&p| (p, level(ds, p, d))).collect(), "Niveau 3D"));
                        }
                    }
                });
            });
        });

        // roof
        section(ui, "Toit");
        let current = common(ds, &ts, "roof:shape").map(|v| b3d::s3db::shape(v));
        roof_tiles(ui, ed, v3, rs.as_ref(), ds, ts[0], current, &mut want, &mut act);
        let pitched = shown.as_ref().is_some_and(|h| h.shape != Roof::Flat);
        if pitched {
            let h = shown.as_ref().unwrap();
            let dir = common(ds, &ts, "roof:direction").flatten();
            let or = common(ds, &ts, "roof:orientation").flatten();
            section(ui, "Direction");
            ui.horizontal(|ui| {
                compass(ui, ed, h, &mut want, &mut act);
                ui.vertical(|ui| {
                    let skillion = h.shape == Roof::Skillion;
                    let state = match dir {
                        Some(d) => format!("Pente vers {} ({}°)", compass_name(b3d::s3db::direction(Some(d))), quick::fmt(b3d::s3db::direction(Some(d)))),
                        None if or == Some("across") => "Faîtage en travers du grand côté".into(),
                        None if or == Some("along") => "Faîtage le long du grand côté".into(),
                        None if skillion => "roof:direction manquant : pente devinée".into(),
                        None => "Auto : faîtage le long du grand côté".into(),
                    };
                    ui.label(egui::RichText::new(state).color(if skillion && dir.is_none() { t::WARN } else { t::TEXT }));
                    ui.horizontal(|ui| {
                        // a lean-to has no ridge to lay along or across: only its direction counts
                        let opts: [(&str, &str, Tags, bool); 3] = [
                            ("Le long", "roof:orientation=along : faîtage parallèle au grand côté", vec![("roof:orientation".into(), Some("along".into())), ("roof:direction".into(), None)], dir.is_none() && or == Some("along")),
                            ("En travers", "roof:orientation=across : faîtage en travers du grand côté", vec![("roof:orientation".into(), Some("across".into())), ("roof:direction".into(), None)], dir.is_none() && or == Some("across")),
                            ("Auto", "Sans roof:direction ni roof:orientation : le faîtage suit le grand côté", vec![("roof:orientation".into(), None), ("roof:direction".into(), None)], dir.is_none() && or.is_none()),
                        ];
                        for (label, tip, tags, on) in opts {
                            if !skillion {
                                chip(ui, label, on, tip, tags, "Orientation du toit", &mut want, &mut act);
                            }
                        }
                        if skillion && dir.is_none() {
                            let r = ui.small_button("Écrire la pente devinée").on_hover_text("Un appentis a toujours besoin de roof:direction");
                            if r.hovered() {
                                want = guessed_slope(ds, ts[0], None).map(|d| one("roof:direction", Some(&direction_value(d))));
                            }
                            if r.clicked() {
                                act = Some(Act::Each(ts.iter().filter_map(|&p| guessed_slope(ds, p, None).map(|d| (p, one("roof:direction", Some(&direction_value(d)))))).collect(), "Direction du toit"));
                            }
                        }
                        // turning the slope around only means something once it has a direction (or for a lean-to)
                        let can_turn = dir.is_some() || h.shape == Roof::Skillion;
                        if ui.add_enabled(can_turn, egui::Button::new("Inverser").small()).on_hover_text("Retourner la pente (roof:direction + 180°)").clicked() {
                            act = Some(Act::Each(ts.iter().filter_map(|&p| turned(ds, p).map(|d| (p, vec![("roof:direction".to_string(), Some(d))]))).collect(), "Retourner la pente"));
                        }
                    });
                    ui.label(egui::RichText::new("Boussole : où la pente descend · Maj : sans aimantation").size(11.0).color(t::WEAK));
                });
            });
            section(ui, "Pente et hauteur");
            ui.horizontal(|ui| {
                pitch_dial(ui, ed, h.pitch, &mut want, &mut act);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new("Pente").color(t::WEAK)));
                        match num_field(ui, ed, "pitch", &quick::fmt((h.pitch * 2.0).round() / 2.0), "", 46.0) {
                            Typed::Preview(v) => want = Some(vec![("roof:angle".into(), Some(v)), ("roof:height".into(), None)]),
                            Typed::Commit(v) => {
                                if let Ok(a) = v.replace(',', ".").parse::<f64>() {
                                    act = Some(Act::All(vec![], Some(a.clamp(1.0, 85.0)), "Pente du toit"));
                                }
                            }
                            Typed::None => {}
                        }
                        ui.label(egui::RichText::new("°").color(t::WEAK));
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([52.0, 18.0], egui::Label::new(egui::RichText::new("Hauteur").color(t::WEAK)));
                        field(ui, ed, ds, &ts, "roof:height", 46.0, &mut want, &mut act);
                        ui.label(egui::RichText::new(format!("m · = {}", quick::fmt(h.top - h.wall_top))).size(11.0).color(t::WEAK));
                    });
                });
            });
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Usuel").size(11.0).color(t::WEAK));
                for (deg, what) in [(15.0, "tôle"), (30.0, "tuiles"), (45.0, "ardoise")] {
                    let r = ui.small_button(format!("{deg}° {what}")).on_hover_text(format!("Pente de {deg}°, écrite en roof:height pour chaque bâtiment"));
                    if r.hovered() {
                        want = Some(vec![("roof:angle".into(), Some(quick::fmt(deg))), ("roof:height".into(), None)]);
                    }
                    if r.clicked() {
                        act = Some(Act::All(vec![], Some(deg), "Pente du toit"));
                    }
                }
            });
        }

        // look
        section(ui, "Apparence");
        look(ui, ds, &ts, "Murs", "building:material", "building:colour", WALL_MATERIALS, WALL_COLOURS, &mut want, &mut act);
        look(ui, ds, &ts, "Toit", "roof:material", "roof:colour", ROOF_MATERIALS, ROOF_COLOURS, &mut want, &mut act);
    });

    let ed = &mut app.editor3d;
    let new = want.map(|w| (frame, ts.clone(), w));
    if new.as_ref().map(|n| (&n.1, &n.2)) != ed.preview.as_ref().filter(|p| frame <= p.0 + 1).map(|p| (&p.1, &p.2)) {
        ui.ctx().request_repaint();
    }
    ed.preview = new;
    match act {
        Some(Act::All(tags, angle, name)) => {
            let ds = &app.layers[li].ds;
            let each = ts
                .iter()
                .map(|&p| {
                    let mut tg = tags.clone();
                    if let Some(a) = angle {
                        if let Some(h) = mesher::roof_height_for(ds, p, Some(&tags), a) {
                            tg.retain(|t| t.0 != "roof:height" && t.0 != "roof:angle");
                            tg.push(("roof:height".into(), Some(quick::fmt(h))));
                            if ds.tag(p, "roof:angle").is_some() {
                                tg.push(("roof:angle".into(), None));
                            }
                        }
                    }
                    (p, tg)
                })
                .collect();
            write(app, li, each, name);
        }
        Some(Act::Each(each, name)) => write(app, li, each, name),
        None => {}
    }
}

/// Writes the changes that change something, as one undo step.
fn write(app: &mut App, li: usize, each: Vec<(Prim, Tags)>, name: &str) {
    let ds = &app.layers[li].ds;
    let each: Vec<(Prim, Tags)> = each.into_iter().map(|(p, tg)| (p, with_skillion_direction(ds, p, tg))).collect();
    let each: Vec<(Prim, Tags)> = each.into_iter().map(|(p, tg)| (p, tg.into_iter().filter(|t| ds.tag(p, &t.0) != t.1.as_deref()).collect::<Tags>())).filter(|e| !e.1.is_empty()).collect();
    if each.is_empty() {
        return;
    }
    app.editor3d.preview = None;
    app.op(name, |e, _| {
        for (p, tg) in &each {
            for (k, v) in tg {
                e.set_tag(*p, k, v.as_deref());
            }
        }
        Ok(())
    });
}

/// One level more or less: building:levels, and height by 3 m when it is tagged.
fn level(ds: &DataSet, p: Prim, d: f64) -> Tags {
    let mut tg = Tags::new();
    let lv = b3d::s3db::number(ds.tag(p, "building:levels"));
    let h = b3d::s3db::length(ds.tag(p, "height"));
    if !lv.is_nan() || h.is_nan() {
        let base = if lv.is_nan() { b3d::s3db::DEFAULT_WALLS / b3d::s3db::LEVEL } else { lv };
        tg.push(("building:levels".into(), Some(quick::fmt((base + d).max(1.0)))));
    }
    if !h.is_nan() {
        tg.push(("height".into(), Some(quick::fmt((h + d * b3d::s3db::LEVEL).max(b3d::s3db::LEVEL)))));
    }
    tg
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(title).font(t::semibold(12.0)).color(t::WEAK));
}

pub fn shape_label(s: Roof) -> &'static str {
    SHAPES.iter().find(|x| x.1 == s).map_or("?", |x| x.2)
}

enum Typed {
    None,
    Preview(String),
    Commit(String),
}

/// A text field remembered while typed in: previews while typing, commits on Enter or when left, Escape cancels.
fn num_field(ui: &mut Ui, ed: &mut Editor, id: &'static str, shown: &str, hint: &str, width: f32) -> Typed {
    let editing = ed.edit.as_ref().is_some_and(|e| e.0 == id);
    let mut buf = if editing { ed.edit.take().unwrap().1 } else { shown.to_string() };
    let r = ui.add(TextEdit::singleline(&mut buf).desired_width(width).hint_text(hint));
    let v = buf.trim().to_string();
    if r.lost_focus() {
        if !ui.input(|i| i.key_pressed(Key::Escape)) && v != shown {
            return Typed::Commit(v);
        }
    } else if r.has_focus() {
        ed.edit = Some((id, buf));
        if v != shown {
            return Typed::Preview(v);
        }
    }
    Typed::None
}

/// A text field for one tag; empty removes the tag.
#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, ed: &mut Editor, ds: &DataSet, ts: &[Prim], key: &'static str, width: f32, want: &mut Option<Tags>, act: &mut Option<Act>) {
    let cur = common(ds, ts, key);
    let shown = cur.flatten().unwrap_or("").to_string();
    let typed = num_field(ui, ed, key, &shown, if cur.is_none() { "≠" } else { "" }, width);
    let value = |v: String| (!v.is_empty()).then_some(v);
    match typed {
        Typed::Preview(v) => *want = Some(vec![(key.to_string(), value(v))]),
        Typed::Commit(v) => *act = Some(Act::All(vec![(key.to_string(), value(v))], None, "Tag 3D")),
        Typed::None => {}
    }
}

/// A lean-to always needs roof:direction (renderers only guess it): when the change leaves one without, the
/// slope renderers would guess is written with it.
fn with_skillion_direction(ds: &DataSet, p: Prim, mut tg: Tags) -> Tags {
    let after = |k: &str| match tg.iter().find(|t| t.0 == k) {
        Some(t) => t.1.clone(),
        None => ds.tag(p, k).map(str::to_string),
    };
    if after("roof:shape").as_deref().is_some_and(|v| b3d::s3db::shape(Some(v)) == Roof::Skillion) && after("roof:direction").is_none() {
        if let Some(d) = guessed_slope(ds, p, Some(&tg)) {
            tg.retain(|t| t.0 != "roof:orientation");
            tg.push(("roof:direction".into(), Some(direction_value(d))));
        }
    }
    tg
}

/// Where a lean-to without roof:direction slopes down: across the long side (renderers' default).
fn guessed_slope(ds: &DataSet, p: Prim, over: mesher::Over) -> Option<f64> {
    let h = mesher::hint(ds, p, over)?;
    Some((-h.frame[3]).atan2(h.frame[2]).to_degrees().rem_euclid(360.0))
}

/// roof:direction turned around: the tagged one, or for a lean-to without one, the slope it has.
fn turned(ds: &DataSet, p: Prim) -> Option<String> {
    let d = b3d::s3db::direction(ds.tag(p, "roof:direction"));
    let d = if d.is_nan() { guessed_slope(ds, p, None)? } else { d };
    Some(direction_value(d + 180.0))
}

/// A bearing as OSM likes it: a compass point when it is one, else degrees.
fn direction_value(d: f64) -> String {
    let d = d.rem_euclid(360.0);
    const P: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let k = (d / 45.0).round();
    if (d - k * 45.0).abs() < 0.05 { P[k as usize % 8].to_string() } else { quick::fmt((d * 10.0).round() / 10.0) }
}

fn compass_name(d: f64) -> &'static str {
    const P: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSO", "SO", "OSO", "O", "ONO", "NO", "NNO"];
    P[((d.rem_euclid(360.0) / 22.5).round() as usize) % 16]
}

/// A small toggle: hover previews its tags, click writes them.
#[allow(clippy::too_many_arguments)]
fn chip(ui: &mut Ui, label: &str, on: bool, tip: &str, tags: Tags, name: &'static str, want: &mut Option<Tags>, act: &mut Option<Act>) {
    let r = ui.selectable_label(on, label).on_hover_text(tip);
    if r.hovered() {
        *want = Some(tags.clone());
    }
    if r.clicked() {
        *act = Some(Act::All(tags, None, name));
    }
}

const WALL_MATERIALS: &[(&str, &str)] = &[("brique", "brick"), ("pierre", "stone"), ("béton", "concrete"), ("enduit", "plaster"), ("verre", "glass"), ("bois", "wood"), ("métal", "metal")];
const ROOF_MATERIALS: &[(&str, &str)] = &[("tuiles", "roof_tiles"), ("ardoise", "slate"), ("tôle", "metal"), ("cuivre", "copper"), ("béton", "concrete"), ("goudron", "tar_paper"), ("végétal", "grass"), ("chaume", "thatch")];
const WALL_COLOURS: &[u32] = &[0xF2EFE6, 0xE6DFD2, 0xF1E3C6, 0xD9C7A7, 0xC9A27E, 0xB9654A, 0x9E9E9E, 0x6B6B6B];
const ROOF_COLOURS: &[u32] = &[0xC8643B, 0xA0522D, 0x5E6570, 0x808080, 0x3A3A3A, 0x9AA2AA, 0x6EBE9F, 0x469536];

/// Material chips and colour swatches of the walls or the roof.
#[allow(clippy::too_many_arguments)]
fn look(ui: &mut Ui, ds: &DataSet, ts: &[Prim], title: &str, mat_key: &str, col_key: &str, mats: &[(&str, &str)], cols: &[u32], want: &mut Option<Tags>, act: &mut Option<Act>) {
    let name = if title == "Murs" { "Apparence des murs" } else { "Apparence du toit" };
    let mat = common(ds, ts, mat_key).flatten();
    let col = common(ds, ts, col_key).flatten();
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(title).color(t::WEAK));
        for &(shown, v) in mats {
            // a material replaces the colour, which would hide it
            chip(ui, shown, mat == Some(v), &format!("{mat_key}={v}"), vec![(mat_key.into(), Some(v.into())), (col_key.into(), None)], name, want, act);
        }
    });
    ui.horizontal(|ui| {
        for &c in cols {
            let hex = format!("#{c:06x}");
            let on = col.is_some_and(|x| x.eq_ignore_ascii_case(&hex));
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
            ui.painter().rect_filled(rect.shrink(1.0), 3.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
            if on || r.hovered() {
                ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.5_f32, if on { t::ACCENT } else { t::TEXT }), egui::StrokeKind::Inside);
            }
            let r = r.on_hover_text(format!("{col_key}={hex}"));
            if r.hovered() {
                *want = Some(one(col_key, Some(&hex)));
            }
            if r.clicked() {
                *act = Some(Act::All(one(col_key, Some(&hex)), None, name));
            }
        }
        if (mat.is_some() || col.is_some()) && ui.small_button("×").on_hover_text(format!("Retirer {mat_key} et {col_key}")).clicked() {
            *act = Some(Act::All(vec![(mat_key.into(), None), (col_key.into(), None)], None, name));
        }
    });
}

/// Display order: the common shapes first, the others behind « + formes ».
const ORDER: [usize; 14] = [0, 2, 3, 4, 1, 8, 9, 7, 11, 6, 5, 10, 12, 13];
const COMMON_SHAPES: usize = 9;

/// Every roof shape rendered on the first selected building; hover previews it in 3D, click writes it.
#[allow(clippy::too_many_arguments)]
fn roof_tiles(ui: &mut Ui, ed: &mut Editor, v3: &mut crate::view3d::View3d, rs: Option<&egui_wgpu::RenderState>, ds: &DataSet, p: Prim, current: Option<Roof>, want: &mut Option<Tags>, act: &mut Option<Act>) {
    let cols = 3usize;
    let w = ((ui.available_width() - 4.0 * (cols as f32 - 1.0)) / cols as f32).floor();
    let h = (w * 0.62).round() + 16.0;
    let ppp = ui.ctx().pixels_per_point();
    let pic = Vec2::new(w - 6.0, h - 20.0);
    let size = [(pic.x * ppp).round().max(1.0) as u32, (pic.y * ppp).round().max(1.0) as u32];
    let key = {
        use std::hash::{Hash, Hasher};
        let mut hs = ahash::AHasher::default();
        (p, ds.generation).hash(&mut hs);
        hs.finish()
    };
    let ids = rs.map(|rs| v3.thumbnails(rs, key, size, || ORDER.iter().map(|&i| thumb_mesh(ds, p, SHAPES[i].0)).collect())).unwrap_or_default();
    let n = if ed.more_shapes || current.is_some_and(|c| ORDER[COMMON_SHAPES..].iter().any(|&i| SHAPES[i].1 == c)) { ORDER.len() } else { COMMON_SHAPES };
    for row in 0..n.div_ceil(cols) {
        ui.horizontal(|ui| {
            for k in row * cols..((row + 1) * cols).min(n) {
                let s = SHAPES[ORDER[k]];
                let (rect, r) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
                let on = current == Some(s.1);
                let bg = if r.hovered() { t::HOVER } else { t::FIELD };
                ui.painter().rect(rect, 3.0, bg, Stroke::new(if on { 1.5 } else { 1.0_f32 }, if on { t::ACCENT } else { t::BORDER }), egui::StrokeKind::Inside);
                if let Some(&id) = ids.get(k) {
                    let pr = Rect::from_min_size(rect.min + Vec2::new(3.0, 3.0), pic);
                    ui.painter().image(id, pr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                ui.painter().text(Pos2::new(rect.center().x, rect.max.y - 9.0), egui::Align2::CENTER_CENTER, s.2, egui::FontId::proportional(11.0), if on { t::SEL_TEXT } else { t::TEXT });
                let r = r.on_hover_text(format!("roof:shape={}", s.0));
                if r.hovered() {
                    *want = Some(one("roof:shape", Some(s.0)));
                }
                if r.clicked() {
                    *act = Some(Act::All(one("roof:shape", Some(s.0)), None, "Forme du toit"));
                }
            }
        });
    }
    if n == COMMON_SHAPES || ed.more_shapes {
        let label = if ed.more_shapes { "Moins de formes".to_string() } else { format!("+ {} formes", ORDER.len() - COMMON_SHAPES) };
        if ui.small_button(label).clicked() {
            ed.more_shapes = !ed.more_shapes;
        }
    }
}

/// The building with this roof shape at the shape's own default height (with the building's roof:height they
/// would all look alike).
fn thumb_mesh(ds: &DataSet, p: Prim, shape: &str) -> b3d::Mesh {
    let mut mesh = b3d::Mesh::default();
    let over: Tags = vec![("roof:shape".into(), Some(shape.into())), ("roof:height".into(), None), ("roof:angle".into(), None), ("roof:levels".into(), None)];
    if let Some(local) = mesher::local_for(ds, p) {
        mesher::build(ds, p, false, Some(&over), &local, &mut mesh);
    }
    mesh
}

// ---------- interactive widgets (from the josm-3d-buildings Widgets) ----------

const WALL_FILL: Color32 = Color32::from_rgb(0xE6, 0xDF, 0xD2);

/// Pointer position while the widget is pressed or just released.
fn press(r: &egui::Response) -> Option<Pos2> {
    if r.is_pointer_button_down_on() || r.drag_stopped() || r.clicked() { r.interact_pointer_pos() } else { None }
}

/// Vertical scale of the building: ground, base, top of the walls, top of the roof. The three marks can be
/// dragged (snap 0.5 m, Shift 0.1 m): base → min_height, walls → roof:height under the same top, top → height.
fn gauge(ui: &mut Ui, ed: &mut Editor, h: Option<&Hint>, want: &mut Option<Tags>, act: &mut Option<Act>) {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(70.0, 124.0), Sense::click_and_drag());
    let Some(h) = h else { return };
    let p = ui.painter_at(rect);
    let (min, wall, top) = (h.min_height, h.wall_top, h.top);
    if ed.gauge_drag.is_none() {
        ed.gauge_max = ((top * 1.25 / 5.0).ceil() * 5.0).max(6.0);
    }
    let scale = (rect.height() - 22.0) as f64 / ed.gauge_max;
    let base = rect.bottom() - 10.0;
    let y = |v: f64| base - (v * scale) as f32;
    let mut vals = [min, wall, top];
    let shift = ui.input(|i| i.modifiers.shift);
    if r.drag_started() {
        // where the button went down: by now the pointer may be far from the mark
        if let Some(q) = ui.input(|i| i.pointer.press_origin()) {
            ed.gauge_drag = [2usize, 1, 0].into_iter().filter(|&i| (y(vals[i]) - q.y).abs() < 8.0).min_by(|&a, &b| (y(vals[a]) - q.y).abs().total_cmp(&(y(vals[b]) - q.y).abs())).map(|i| (i, vals[i]));
        }
    }
    if let (Some((i, _)), Some(q)) = (ed.gauge_drag, press(&r)) {
        let step = if shift { 0.1 } else { 0.5 };
        let v = (((base - q.y) as f64 / scale).max(0.0) / step).round() * step;
        let v = match i {
            0 => v.min(wall - 0.5).max(0.0),
            1 => v.clamp(min + 0.5, top),
            _ => v.max(min + 0.5),
        };
        vals[i] = v;
        let tags: Tags = match i {
            0 => one("min_height", Some(&quick::fmt(v))),
            // the walls move, the top stays: the roof takes the difference
            1 => vec![("roof:height".into(), Some(quick::fmt(top - v))), ("height".into(), Some(quick::fmt(top))), ("roof:angle".into(), None), ("roof:levels".into(), None)],
            _ => one("height", Some(&quick::fmt(v))),
        };
        if r.drag_stopped() {
            *act = Some(Act::All(tags, None, "Hauteurs 3D"));
            ed.gauge_drag = None;
        } else {
            *want = Some(tags);
            ed.gauge_drag = Some((i, v));
        }
    } else if !r.is_pointer_button_down_on() {
        ed.gauge_drag = None;
    }
    let [min, wall, top] = vals;
    p.line_segment([Pos2::new(rect.left() + 2.0, y(0.0)), Pos2::new(rect.right() - 2.0, y(0.0))], Stroke::new(1.0_f32, t::WEAK));
    let (x0, x1) = (rect.left() + 6.0, rect.left() + 32.0);
    p.rect(Rect::from_min_max(Pos2::new(x0, y(wall)), Pos2::new(x1, y(min))), 0.0, WALL_FILL, Stroke::new(1.0_f32, Color32::from_gray(60)), egui::StrokeKind::Inside);
    if top > wall + 0.05 {
        p.add(egui::Shape::convex_polygon(vec![Pos2::new(x0, y(wall)), Pos2::new(x1, y(wall)), Pos2::new((x0 + x1) / 2.0, y(top))], RIDGE, Stroke::NONE));
    }
    let mut last = f32::MAX;
    let hover = r.hover_pos();
    for (i, v) in [min, wall, top].into_iter().enumerate() {
        if i == 1 && (wall - top).abs() < 0.05 {
            continue;
        }
        let yy = y(v);
        let hot = ed.gauge_drag.is_some_and(|d| d.0 == i) || hover.is_some_and(|q| (q.y - yy).abs() < 8.0);
        let c = if hot { t::ACCENT } else { t::TEXT };
        p.add(egui::Shape::convex_polygon(vec![Pos2::new(x1 + 2.0, yy), Pos2::new(x1 + 8.0, yy - 4.0), Pos2::new(x1 + 8.0, yy + 4.0)], c, Stroke::NONE));
        // labels never overlap
        let ly = (yy).min(last - 11.0);
        last = ly;
        p.text(Pos2::new(x1 + 10.0, ly), egui::Align2::LEFT_CENTER, quick::fmt(v), egui::FontId::proportional(11.0), c);
    }
    if hover.is_some_and(|q| [min, wall, top].iter().any(|&v| (q.y - y(v)).abs() < 8.0)) || ed.gauge_drag.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    r.on_hover_text("Glisser les repères : base (min_height), haut des murs, sommet du toit · Maj : au décimètre");
}

/// roof:direction picker: click or drag; snaps square to the walls (else to 22.5°), Shift is free. Without a
/// direction it shows what renderers will do: the ridge line and the two slopes.
fn compass(ui: &mut Ui, ed: &mut Editor, h: &Hint, want: &mut Option<Tags>, act: &mut Option<Act>) {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::click_and_drag());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let rad = rect.width() / 2.0 - 3.0;
    p.circle(c, rad, t::FIELD, Stroke::new(1.0_f32, if r.hovered() { t::HOVER_BORDER } else { t::BORDER }));
    p.text(c - Vec2::new(0.0, rad - 7.0), egui::Align2::CENTER_CENTER, "N", egui::FontId::proportional(10.0), t::WEAK);
    let at = |deg: f64, k: f32| {
        let a = deg.to_radians();
        c + Vec2::new(a.sin() as f32, -(a.cos() as f32)) * rad * k
    };
    let mut snaps: Vec<f64> = Vec::new();
    for &b in &h.walls {
        for d in [b + 90.0, b - 90.0] {
            let d = d.rem_euclid(360.0);
            if !snaps.iter().any(|&s| angle(s, d).abs() < 3.0) {
                snaps.push(d);
            }
        }
    }
    for &d in &snaps {
        p.line_segment([at(d, 0.78), at(d, 1.0)], Stroke::new(1.5_f32, t::ACCENT));
    }
    if let Some(q) = press(&r) {
        let mut d = ((q.x - c.x) as f64).atan2((c.y - q.y) as f64).to_degrees().rem_euclid(360.0);
        if !ui.input(|i| i.modifiers.shift) {
            match snaps.iter().copied().min_by(|a, b| angle(*a, d).abs().total_cmp(&angle(*b, d).abs())).filter(|s| angle(*s, d).abs() < 10.0) {
                Some(s) => d = s,
                None => d = ((d / 22.5).round() * 22.5).rem_euclid(360.0),
            }
        }
        let tags = vec![("roof:direction".into(), Some(direction_value(d))), ("roof:orientation".into(), None)];
        if r.clicked() || r.drag_stopped() {
            *act = Some(Act::All(tags, None, "Direction du toit"));
            ed.compass = None;
        } else {
            *want = Some(tags);
            ed.compass = Some(d);
        }
    } else {
        ed.compass = None;
    }
    let value = ed.compass.unwrap_or(h.direction);
    if !value.is_nan() {
        let tip = at(value, 0.8);
        p.line_segment([c, tip], Stroke::new(2.2_f32, RIDGE));
        let a = (tip - c).angle();
        p.add(egui::Shape::convex_polygon(vec![tip + Vec2::angled(a) * 3.0, tip - Vec2::angled(a - 0.5) * 7.0, tip - Vec2::angled(a + 0.5) * 7.0], RIDGE, Stroke::NONE));
    } else {
        // auto: the ridge along u, the slopes falling away on both sides (one side for a lean-to)
        let ridge = h.frame[2].atan2(h.frame[3]).to_degrees();
        let faint = Color32::from_rgba_unmultiplied(0xC8, 0x64, 0x3B, 150);
        if h.shape != Roof::Skillion {
            p.line_segment([at(ridge, 0.55), at(ridge + 180.0, 0.55)], Stroke::new(2.0_f32, faint));
        }
        let sides: &[f64] = if h.shape == Roof::Skillion { &[-90.0] } else { &[90.0, -90.0] };
        for &s in sides {
            let (from, to) = (at(ridge + s, 0.15), at(ridge + s, 0.62));
            p.line_segment([from, to], Stroke::new(1.5_f32, faint));
            let a = (to - from).angle();
            p.add(egui::Shape::convex_polygon(vec![to, to - Vec2::angled(a - 0.5) * 5.0, to - Vec2::angled(a + 0.5) * 5.0], faint, Stroke::NONE));
        }
    }
    r.on_hover_text("roof:direction : où la pente descend. Clic ou glisser ; s'aimante perpendiculairement aux murs (Maj : libre)");
}

fn angle(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}

/// Quarter protractor: the roof profile over the arc; drag the slope (snap 5°, Shift free).
fn pitch_dial(ui: &mut Ui, ed: &mut Editor, pitch: f64, want: &mut Option<Tags>, act: &mut Option<Act>) {
    const MAX: f64 = 75.0;
    let (rect, r) = ui.allocate_exact_size(Vec2::new(104.0, 74.0), Sense::click_and_drag());
    let p = ui.painter_at(rect);
    let o = Pos2::new(rect.left() + 8.0, rect.bottom() - 8.0);
    let rad = (rect.width() - 22.0).min(rect.height() - 14.0);
    let at = |deg: f64, k: f32| {
        let a = deg.to_radians();
        o + Vec2::new(a.cos() as f32, -(a.sin() as f32)) * rad * k
    };
    let mut fan = vec![o];
    fan.extend((0..=15).map(|i| at(MAX * i as f64 / 15.0, 1.0)));
    p.add(egui::Shape::convex_polygon(fan, t::FIELD, Stroke::new(1.0_f32, if r.hovered() { t::HOVER_BORDER } else { t::BORDER })));
    for d in (0..=75).step_by(15) {
        p.line_segment([at(d as f64, 0.88), at(d as f64, 1.0)], Stroke::new(1.0_f32, t::WEAK));
        if d % 30 == 0 {
            p.text(at(d as f64, 1.12), egui::Align2::CENTER_CENTER, format!("{d}°"), egui::FontId::proportional(9.5), t::WEAK);
        }
    }
    if let Some(q) = press(&r) {
        let mut a = ((o.y - q.y) as f64).atan2((q.x - o.x) as f64).to_degrees().clamp(1.0, MAX);
        a = if ui.input(|i| i.modifiers.shift) { (a * 10.0).round() / 10.0 } else { ((a / 5.0).round() * 5.0).max(5.0) };
        if r.clicked() || r.drag_stopped() {
            *act = Some(Act::All(vec![], Some(a), "Pente du toit"));
            ed.dial = None;
        } else {
            *want = Some(vec![("roof:angle".into(), Some(quick::fmt(a))), ("roof:height".into(), None)]);
            ed.dial = Some(a);
        }
    } else {
        ed.dial = None;
    }
    let deg = ed.dial.unwrap_or(pitch);
    let tip = at(deg, 0.8);
    p.add(egui::Shape::convex_polygon(vec![o, tip, Pos2::new(tip.x, o.y)], WALL_FILL, Stroke::NONE));
    p.line_segment([o, tip], Stroke::new(if ed.dial.is_some() { 3.5 } else { 3.0_f32 }, RIDGE));
    p.line_segment([o, Pos2::new(o.x + rad, o.y)], Stroke::new(1.0_f32, t::TEXT));
    p.text(rect.right_top() + Vec2::new(-2.0, 2.0), egui::Align2::RIGHT_TOP, format!("{}°", quick::fmt(deg.round())), t::semibold(12.0), if ed.dial.is_some() { t::ACCENT } else { t::TEXT });
    r.on_hover_text("Pente du toit : glisser (pas de 5°, Maj : libre), écrite en roof:height pour chaque bâtiment");
}

// ---------- 2D hints ----------

const RIDGE: Color32 = Color32::from_rgb(0xC8, 0x64, 0x3B);

/// On the map, for the selected buildings: ridge line, hips, slope arrow and "15 m · Deux pans", so the roof
/// can be checked while drawing in 2D.
pub fn hints(app: &App, painter: &egui::Painter) {
    let Some(l) = app.layer() else { return };
    let ds = &l.ds;
    let live = app.editor3d.live(painter.ctx().cumulative_frame_nr());
    let view = &app.view;
    for p in targets(ds, &l.sel).into_iter().take(12) {
        if mesher::hidden(ds, p) {
            continue;
        }
        let over = live.filter(|v| v.0.contains(&p)).map(|v| v.1);
        let Some(h) = mesher::hint(ds, p, over) else { continue };
        let pt = |x: f64, y: f64| view.to_screen(h.local.merc([x, y]));
        let [cx, cy, ux, uy, a, b] = h.frame;
        let r = h.shape;
        if r == Roof::Skillion || (!h.direction.is_nan() && r != Roof::Flat) {
            // slope arrow, pointing downhill
            let d = if h.direction.is_nan() { (-uy).atan2(ux).to_degrees() } else { h.direction };
            let (dx, dy, len) = (d.to_radians().sin(), d.to_radians().cos(), a.min(b) * 0.8);
            arrow(painter, pt(cx - dx * len, cy - dy * len), pt(cx + dx * len, cy + dy * len));
        }
        let point = matches!(r, Roof::Pyramidal | Roof::Dome | Roof::Onion | Roof::Cone);
        let c0 = b3d::roofs::centroid(&h.outer);
        if !matches!(r, Roof::Flat | Roof::Skillion) && !point {
            let ex = if matches!(r, Roof::Hipped | Roof::Mansard) { (a - b).max(0.0) } else { a };
            let (e1, e2) = (pt(cx - ux * ex, cy - uy * ex), pt(cx + ux * ex, cy + uy * ex));
            // a roof turned by roof:direction has its frame askew to the walls: keep the ridge inside
            for (s0, s1) in inside(&h.outer, [cx - ux * ex, cy - uy * ex], [cx + ux * ex, cy + uy * ex]) {
                painter.line_segment([pt(s0[0], s0[1]), pt(s1[0], s1[1])], Stroke::new(2.2_f32, RIDGE));
            }
            if matches!(r, Roof::Hipped | Roof::Mansard) {
                for q in &h.outer {
                    let t = (q[0] - cx) * ux + (q[1] - cy) * uy;
                    let c = pt(q[0], q[1]);
                    let end = if t < 0.0 { e1 } else { e2 };
                    if c.distance(end) < 400.0 {
                        painter.add(egui::Shape::dashed_line(&[c, end], Stroke::new(1.2_f32, RIDGE), 4.0, 3.0));
                    }
                }
            }
        } else if point {
            painter.circle_filled(pt(c0[0], c0[1]), 4.0, RIDGE);
        }
        let mut text = format!("{} m · {}", quick::fmt(h.top), shape_label(r));
        if h.min_height > 0.0 {
            text.push_str(&format!(" · ≥ {}", quick::fmt(h.min_height)));
        }
        let g = painter.layout_no_wrap(text, egui::FontId::proportional(11.0), Color32::from_rgb(0x1F, 0x29, 0x37));
        let at = pt(c0[0], c0[1]) + Vec2::new(-g.size().x / 2.0, 8.0);
        painter.rect_filled(Rect::from_min_size(at - Vec2::new(3.0, 1.0), g.size() + Vec2::new(6.0, 2.0)), 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 215));
        painter.galley(at, g, Color32::BLACK);
    }
}

/// The parts of segment a→b inside the ring.
fn inside(ring: &[[f64; 2]], a: [f64; 2], b: [f64; 2]) -> Vec<([f64; 2], [f64; 2])> {
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let mut ts = vec![0.0, 1.0];
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
        let den = dx * ey - dy * ex;
        if den.abs() < 1e-12 {
            continue;
        }
        let t = ((p[0] - a[0]) * ey - (p[1] - a[1]) * ex) / den;
        let u = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx) / den;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            ts.push(t);
        }
    }
    ts.sort_by(f64::total_cmp);
    ts.windows(2).filter(|w| w[1] - w[0] > 1e-6 && b3d::roofs::contains(&[ring.to_vec()], at((w[0] + w[1]) / 2.0))).map(|w| (at(w[0]), at(w[1]))).collect()
}

fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2) {
    let st = Stroke::new(2.0_f32, RIDGE);
    painter.line_segment([from, to], st);
    let a = (to - from).angle();
    let wing = |da: f32| to - Vec2::angled(a + da) * 10.0;
    painter.add(egui::Shape::convex_polygon(vec![to, wing(-0.45), wing(0.45)], RIDGE, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ridge_clipped_to_outline() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let parts = inside(&sq, [-5.0, 5.0], [15.0, 5.0]);
        assert_eq!(parts.len(), 1);
        assert!((parts[0].0[0] - 0.0).abs() < 1e-9 && (parts[0].1[0] - 10.0).abs() < 1e-9);
        // a U shape cuts a crossing line in two
        let u = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [6.0, 9.0], [6.0, 3.0], [3.0, 3.0], [3.0, 9.0], [0.0, 9.0]];
        assert_eq!(inside(&u, [-1.0, 6.0], [10.0, 6.0]).len(), 2);
    }
}
