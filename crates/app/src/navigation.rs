//! Moving in a map or a 3D view with a mouse wheel or a trackpad. A wheel zooms by notches, as in JOSM; on a
//! trackpad two fingers move what is under them, a pinch zooms and a twist turns.

use crate::view::View;
use egui::{Event, MouseWheelUnit, Pos2, TouchPhase, Ui, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};

/// Two-finger scroll worth one wheel notch when it zooms (Cmd or Ctrl held), in points.
const POINTS_PER_NOTCH: f32 = 50.0;
/// Set by macOS for a double tap with two fingers (`mac.rs`), which winit and egui do not pass on.
pub static TWO_FINGER_DOUBLE_TAP: AtomicBool = AtomicBool::new(false);

/// What the wheel and the trackpad did this frame.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Navigation {
    /// Two-finger scroll, in points: what is shown follows the fingers.
    pub scroll: Vec2,
    /// Whole notches of a mouse wheel, positive to zoom in.
    pub wheel_notches: i32,
    /// Two-finger scroll with Cmd or Ctrl held, counted in notches.
    pub scrolled_notches: f32,
    /// Pinch, in doublings of the scale: 1.0 shows everything twice as large.
    pub pinch: f32,
    /// Twist of two fingers, in radians, clockwise.
    pub twist: f32,
    pub double_tap: bool,
}

impl Navigation {
    /// The gestures of this frame, for the widget under the pointer.
    pub fn read(ui: &Ui) -> Navigation {
        let latch_id = egui::Id::new(("scroll_may_zoom", ui.ctx().viewport_id()));
        let mut scroll_may_zoom = ui.data(|data| data.get_temp(latch_id)).unwrap_or(true);
        let mut navigation = ui.input(|input| Navigation::of_events(&input.events, &mut scroll_may_zoom));
        ui.data_mut(|data| data.insert_temp(latch_id, scroll_may_zoom));
        navigation.double_tap = TWO_FINGER_DOUBLE_TAP.load(Ordering::Relaxed);
        navigation
    }

    /// `scroll_may_zoom`: false during a scroll begun without Cmd. macOS goes on scrolling after the fingers left:
    /// pressing Cmd+Z meanwhile must not zoom.
    fn of_events(events: &[Event], scroll_may_zoom: &mut bool) -> Navigation {
        let mut navigation = Navigation::default();
        for event in events {
            match *event {
                Event::MouseWheel { unit: MouseWheelUnit::Point, delta, modifiers, phase } => {
                    let zoom_key = modifiers.command || modifiers.ctrl;
                    if phase == TouchPhase::Start {
                        *scroll_may_zoom = zoom_key;
                    }
                    if zoom_key && *scroll_may_zoom {
                        navigation.scrolled_notches += delta.y / POINTS_PER_NOTCH;
                    } else {
                        navigation.scroll += delta;
                    }
                    if matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
                        *scroll_may_zoom = true;
                    }
                }
                // a sideways wheel has no vertical part, and f32::signum(0.0) is 1
                Event::MouseWheel { delta, .. } if delta.y != 0.0 => navigation.wheel_notches += delta.y.signum() as i32,
                Event::Zoom(factor) if factor > 0.0 => navigation.pinch += factor.log2(),
                Event::Rotate(radians) => navigation.twist += radians,
                _ => {}
            }
        }
        navigation
    }
}

impl Navigation {
    /// Moves and zooms a 2D map, the pointer being at `at`: by whole steps with a wheel, continuously with the
    /// fingers. `dragging`: a finger brushing the trackpad must not pull the map from under a drag.
    pub fn apply_to(&self, view: &mut View, at: Pos2, dragging: bool) {
        if !dragging {
            view.pan_points(self.scroll);
        }
        let steps_per_level = crate::view::STEPS_PER_LEVEL;
        let notches = self.wheel_notches + if self.double_tap { steps_per_level } else { 0 };
        if notches != 0 {
            view.zoom_at(notches, at);
        }
        let pinched_steps = self.scrolled_notches + self.pinch * steps_per_level as f32;
        if pinched_steps != 0.0 {
            view.zoom_smoothly(pinched_steps as f64, at);
        }
    }
}

/// To call at the end of a frame: a double tap nobody took is forgotten.
pub fn end_frame() {
    TWO_FINGER_DOUBLE_TAP.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Modifiers;

    fn wheel(unit: MouseWheelUnit, delta: Vec2, modifiers: Modifiers, phase: TouchPhase) -> Event {
        Event::MouseWheel { unit, delta, modifiers, phase }
    }

    #[test]
    fn wheel_zooms_and_fingers_move() {
        let (none, moved) = (Modifiers::NONE, TouchPhase::Move);
        let read = |events: &[Event]| Navigation::of_events(events, &mut true);
        assert_eq!(read(&[wheel(MouseWheelUnit::Line, Vec2::new(0.0, 0.3), none, moved)]).wheel_notches, 1);
        assert_eq!(read(&[wheel(MouseWheelUnit::Line, Vec2::new(4.0, 0.0), none, moved)]), Navigation::default());
        let scrolled = read(&[wheel(MouseWheelUnit::Point, Vec2::new(3.0, -8.0), none, moved)]);
        assert_eq!(scrolled, Navigation { scroll: Vec2::new(3.0, -8.0), ..Default::default() });
        let zoomed = read(&[wheel(MouseWheelUnit::Point, Vec2::new(3.0, 100.0), Modifiers::COMMAND, moved)]);
        assert_eq!(zoomed, Navigation { scrolled_notches: 2.0, ..Default::default() });
        assert_eq!(read(&[Event::Zoom(2.0), Event::Zoom(2.0)]).pinch, 2.0);
    }

    #[test]
    fn cmd_pressed_while_the_scroll_runs_out_does_not_zoom() {
        let mut scroll_may_zoom = true;
        let mut read = |modifiers, phase| Navigation::of_events(&[wheel(MouseWheelUnit::Point, Vec2::new(0.0, 60.0), modifiers, phase)], &mut scroll_may_zoom).scrolled_notches;
        assert_eq!(read(Modifiers::NONE, TouchPhase::Start), 0.0);
        assert_eq!(read(Modifiers::COMMAND, TouchPhase::Move), 0.0);
        assert_eq!(read(Modifiers::NONE, TouchPhase::End), 0.0);
        assert!(read(Modifiers::COMMAND, TouchPhase::Start) > 0.0);
    }

    #[test]
    fn wheel_zooms_by_steps_and_fingers_continuously() {
        let zoomed = |navigation: Navigation| {
            let mut view = View { zoom_step: 30.0, ..View::default() };
            navigation.apply_to(&mut view, Pos2::ZERO, false);
            view.zoom_step
        };
        assert_eq!(zoomed(Navigation { wheel_notches: -1, ..Default::default() }), 29.0);
        assert_eq!(zoomed(Navigation { double_tap: true, ..Default::default() }), 32.0);
        assert_eq!(zoomed(Navigation { pinch: 0.125, ..Default::default() }), 30.25);
        assert_eq!(zoomed(Navigation { scrolled_notches: -0.5, ..Default::default() }), 29.5);
    }
}
