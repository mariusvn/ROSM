//! Roof lean (prototype). Imagery taken at an angle shows the ground where it is, and everything above it
//! shifted: a roof appears at `base + height × lean`, with one `lean` vector for the whole picture. Measured
//! once on a building of known height, that vector gives the base of a building traced on its roof, and the
//! height of a building from the shift between its roof and its base. No height model is needed.

use crate::app::App;
use b3d::mesher;
use egui::{Color32, PointerButton, Pos2, Shape, Stroke};
use i18n::tr;
use osm::{DataSet, Primitive};

const GHOST: Color32 = Color32::from_rgb(0x4d, 0xd0, 0xe1);
/// Shortest shift between the two clicks that is measured, in metres: below it the clicks say nothing.
const MIN_SHIFT_METRES: f64 = 0.3;

pub struct Lean {
    /// Metres of shift, east and north, per metre of height.
    pub per_metre: [f64; 2],
    /// Name of the imagery it was measured on: another picture leans another way.
    pub source: String,
    /// Where it was measured (Mercator metres).
    pub at: [f64; 2],
}

impl Lean {
    pub fn to_setting(&self) -> String {
        format!("{}\t{}\t{}\t{}\t{}", self.source, self.at[0], self.at[1], self.per_metre[0], self.per_metre[1])
    }

    pub fn from_setting(setting: &str) -> Option<Lean> {
        let mut fields = setting.split('\t');
        let source = fields.next()?.to_string();
        let numbers: Vec<f64> = fields.filter_map(|field| field.parse().ok()).collect();
        let [x, y, east, north] = numbers[..] else { return None };
        Some(Lean { per_metre: [east, north], source, at: [x, y] })
    }

    /// Height that explains `shift` (metres, from the base to the roof), or None when the shift does not
    /// follow the lean: more of it across the lean than along it, or against it.
    fn height_of(&self, shift: [f64; 2]) -> Option<f64> {
        let [east, north] = self.per_metre;
        let along = shift[0] * east + shift[1] * north;
        let across = shift[0] * north - shift[1] * east;
        (along > across.abs()).then(|| along / (east * east + north * north))
    }

    /// Degrees from the vertical, and the bearing the roofs lean towards.
    fn angle_and_bearing(&self) -> (f64, f64) {
        let [east, north] = self.per_metre;
        (east.hypot(north).atan().to_degrees(), east.atan2(north).to_degrees().rem_euclid(360.0))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum PickKind {
    Calibrate,
    Measure,
}

/// The two clicks of a measure: a roof corner, then the same corner on the ground.
pub struct Picking {
    kind: PickKind,
    /// The first click (Mercator metres), once made.
    roof_corner: Option<[f64; 2]>,
}

/// Height of the top of the walls of a building whose height is known (tags, not a default), in metres.
fn known_wall_top(dataset: &DataSet, building: Primitive) -> Option<f64> {
    mesher::hint(dataset, building, None).filter(|hint| hint.source != "default").map(|hint| hint.wall_top)
}

/// `value` rounded to half a metre, as written in a height tag.
fn height_tag(value: f64) -> String {
    format!("{}", (value * 2.0).round() / 2.0)
}

/// The two clicks, while a measure is going on. True then: the editing mode must not act on the pointer.
pub fn map_input(app: &mut App, ui: &egui::Ui, response: &egui::Response) -> bool {
    let Some(mut picking) = app.lean_pick.take() else { return false };
    if response.clicked_by(PointerButton::Secondary) || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        return true;
    }
    if !response.clicked_by(PointerButton::Primary) {
        app.lean_pick = Some(picking);
        return true;
    }
    let clicked = app.view.latlon_to_mercator(response.interact_pointer_pos().unwrap());
    let Some(roof_corner) = picking.roof_corner else {
        picking.roof_corner = Some(clicked);
        app.lean_pick = Some(picking);
        app.info(tr!("Now click the same corner where the wall meets the ground"));
        return true;
    };
    let metres_per_mercator = 1.0 / osm::mercator_scale_factor(clicked);
    let shift = [(roof_corner[0] - clicked[0]) * metres_per_mercator, (roof_corner[1] - clicked[1]) * metres_per_mercator];
    if shift[0].hypot(shift[1]) < MIN_SHIFT_METRES {
        app.error(tr!("The two points are too close to measure a lean: zoom in, or use a taller building"));
    } else if picking.kind == PickKind::Calibrate {
        app.calibrate_lean(clicked, shift);
    } else {
        app.height_from_lean(shift);
    }
    true
}

/// Over the map: the roof of the selected buildings where the imagery shows it, and the measure being made.
pub fn draw(app: &App, painter: &egui::Painter, hover_pos: Option<Pos2>) {
    if let (Some(Picking { roof_corner: Some(roof_corner), .. }), Some(hover)) = (&app.lean_pick, hover_pos) {
        painter.line_segment([app.view.to_screen(*roof_corner), hover], Stroke::new(2.0_f32, GHOST));
    }
    let (Some(lean), Some(layer)) = (&app.lean, app.layer().filter(|layer| layer.visible)) else { return };
    if app.imagery.active_source().map(|source| source.name.as_str()) != Some(lean.source.as_str()) || !app.imagery.visible {
        return;
    }
    for building in crate::building3d::targets(&layer.dataset, &layer.selection).into_iter().take(12) {
        let Some(hint) = mesher::hint(&layer.dataset, building, None).filter(|hint| hint.source != "default") else { continue };
        let roof_shift = [hint.wall_top * lean.per_metre[0], hint.wall_top * lean.per_metre[1]];
        let base: Vec<Pos2> = hint.outer.iter().map(|&corner| app.view.to_screen(hint.local.merc(corner))).collect();
        let mut roof: Vec<Pos2> = hint.outer.iter().map(|&corner| app.view.to_screen(hint.local.merc([corner[0] + roof_shift[0], corner[1] + roof_shift[1]]))).collect();
        // under two points on screen the roof is on its base: nothing to show
        if base.first().zip(roof.first()).is_none_or(|(base_corner, roof_corner)| (*roof_corner - *base_corner).length() < 2.0) {
            continue;
        }
        for (base_corner, roof_corner) in base.iter().zip(&roof) {
            painter.line_segment([*base_corner, *roof_corner], Stroke::new(1.0_f32, GHOST.gamma_multiply(0.6)));
        }
        roof.push(roof[0]);
        painter.add(Shape::dashed_line(&roof, Stroke::new(1.5_f32, GHOST), 6.0, 4.0));
    }
}

impl App {
    /// The lean, when it was measured on the imagery shown now; else says why not.
    fn lean_for_shown_imagery(&mut self) -> Option<[f64; 2]> {
        let Some(lean) = &self.lean else {
            self.error(tr!("Calibrate the roof lean first (Buildings menu), on a building whose height is known"));
            return None;
        };
        if self.imagery.active_source().map(|source| source.name.as_str()) != Some(lean.source.as_str()) {
            self.error(tr!("The roof lean was calibrated on “{imagery}”: calibrate it again on the imagery shown", imagery = lean.source));
            return None;
        }
        Some(lean.per_metre)
    }

    /// Starts the two clicks that measure the lean on the selected building, whose height must be known.
    pub fn start_lean_calibration(&mut self) {
        let Some(layer) = self.layer() else { return self.error(tr!("No active layer")) };
        let buildings = crate::building3d::targets(&layer.dataset, &layer.selection);
        if self.imagery.active_source().is_none() {
            return self.error(tr!("Show the imagery first: the lean is measured on it"));
        }
        if buildings.len() != 1 || known_wall_top(&layer.dataset, buildings[0]).is_none() {
            return self.error(tr!("Select one building with a height or levels: its height calibrates the lean"));
        }
        self.lean_pick = Some(Picking { kind: PickKind::Calibrate, roof_corner: None });
        self.info(tr!("Click a corner of the roof as the imagery shows it; right-click to cancel"));
    }

    /// Starts the two clicks that measure the height of the selected buildings.
    pub fn start_lean_measure(&mut self) {
        if self.lean_for_shown_imagery().is_none() {
            return;
        }
        if self.layer().is_none_or(|layer| crate::building3d::targets(&layer.dataset, &layer.selection).is_empty()) {
            return self.error(tr!("Select a building or a building part (map or 3D)"));
        }
        self.lean_pick = Some(Picking { kind: PickKind::Measure, roof_corner: None });
        self.info(tr!("Click a corner of the roof as the imagery shows it; right-click to cancel"));
    }

    fn calibrate_lean(&mut self, base_corner: [f64; 2], shift: [f64; 2]) {
        let wall_top = self.layer().and_then(|layer| {
            let buildings = crate::building3d::targets(&layer.dataset, &layer.selection);
            known_wall_top(&layer.dataset, *buildings.first()?)
        });
        let (Some(wall_top), Some(source)) = (wall_top.filter(|&height| height > 0.0), self.imagery.active_source().map(|source| source.name.clone())) else {
            return self.error(tr!("Select one building with a height or levels: its height calibrates the lean"));
        };
        let lean = Lean { per_metre: [shift[0] / wall_top, shift[1] / wall_top], source, at: base_corner };
        let (angle, bearing) = lean.angle_and_bearing();
        self.info(tr!("Roof lean calibrated: {angle}° from the vertical, towards {bearing}°", angle = i18n::format_decimal(angle, 1), bearing = bearing.round()));
        self.lean = Some(lean);
    }

    /// Writes the height that explains `shift` (metres, base to roof) on the selected buildings.
    fn height_from_lean(&mut self, shift: [f64; 2]) {
        let Some(wall_top) = self.lean.as_ref().and_then(|lean| lean.height_of(shift)) else {
            return self.error(tr!("These two points do not follow the calibrated lean: check them, or calibrate again here"));
        };
        let mut written_height = None;
        self.op(tr!("Height from Roof Lean"), |edit, selection| {
            for building in crate::building3d::targets(edit.dataset(), selection) {
                // the clicks measure the top of the walls: a pitched roof adds its own height
                let roof_height = mesher::hint(edit.dataset(), building, None).map(|hint| hint.top - hint.wall_top).unwrap_or(0.0);
                let height = height_tag(wall_top + roof_height);
                edit.set_tag(building, "height", Some(&height));
                written_height = Some(height);
            }
            Ok(())
        });
        if let Some(height) = written_height {
            self.info(tr!("Height from Roof Lean: height={height}", height = height));
        }
    }

    /// Moves the selected buildings, traced on their roofs, to where they stand: each by its own height.
    pub fn move_roof_outlines_to_base(&mut self) {
        let Some(lean) = self.lean_for_shown_imagery() else { return };
        let (mut moved, mut skipped) = (0, 0);
        self.op(tr!("Move Roof Outline to Base"), |edit, selection| {
            // shortcut: a node shared by two buildings follows the first one, and buildings mapped as
            // multipolygons are left alone; give shared walls and relations their own rule if the tool stays
            let mut moved_nodes = ahash::AHashSet::new();
            for building in crate::building3d::targets(edit.dataset(), selection) {
                let (Primitive::Way(way), Some(wall_top)) = (building, known_wall_top(edit.dataset(), building)) else {
                    skipped += 1;
                    continue;
                };
                moved += 1;
                for node in edit.dataset().ways[way as usize].nodes.clone() {
                    if moved_nodes.insert(node) {
                        let position = edit.dataset().nodes[node as usize].pos;
                        let mercator_per_metre = osm::mercator_scale_factor(position);
                        edit.move_node(node, [position[0] - wall_top * lean[0] * mercator_per_metre, position[1] - wall_top * lean[1] * mercator_per_metre]);
                    }
                }
            }
            if moved == 0 { Err(tr!("no selected building has a height or levels").into()) } else { Ok(()) }
        });
        if moved > 0 && skipped > 0 {
            self.info(tr!("Move Roof Outline to Base: {moved} moved, {skipped} without a height left in place", moved = moved, skipped = skipped));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_follows_the_lean_and_refuses_what_goes_across_it() {
        // a 10 m roof seen 3 m east and 4 m north of its base
        let lean = Lean { per_metre: [0.3, 0.4], source: "Esri".into(), at: [1.0, 2.0] };
        assert!((lean.height_of([3.0, 4.0]).unwrap() - 10.0).abs() < 1e-9);
        assert!((lean.height_of([6.3, 7.9]).unwrap() - 20.2).abs() < 1e-9);
        // against the lean, and mostly across it
        assert!(lean.height_of([-3.0, -4.0]).is_none());
        assert!(lean.height_of([4.0, -3.0]).is_none());
        let (angle, bearing) = lean.angle_and_bearing();
        assert!((angle - 0.5f64.atan().to_degrees()).abs() < 1e-9 && (bearing - 36.87).abs() < 0.01);
        let restored = Lean::from_setting(&lean.to_setting()).unwrap();
        assert_eq!((restored.per_metre, restored.at, restored.source.as_str()), ([0.3, 0.4], [1.0, 2.0], "Esri"));
        assert_eq!((height_tag(12.26), height_tag(12.0)), ("12.5".to_string(), "12".to_string()));
    }
}
