//! `--script`: synthetic input for checks without touching the real mouse or keyboard.
//! Commands separated by ';': `click x y [mods]`, `drag x1 y1 x2 y2 [mods]`, `pan x1 y1 x2 y2` (right button), `move x y`, `key K [mods]`,
//! `text …`, `wheel n`, `scroll dx dy [mods]` (two fingers), `pinch factor`, `twist degrees` (clockwise), `doubletap` (two fingers), `wait n` (frames), `sleep s` (seconds), `dump`. Coordinates are window points; mods like `ctrl+shift`.

use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput};
use std::collections::VecDeque;

enum Step {
    Events(Vec<Event>, Modifiers),
    Dump,
    DoubleTap,
    /// Real time, for network loads (tiles): frames run as long as it lasts.
    Sleep(f64),
    Until(std::time::Instant),
}

pub struct Script {
    steps: VecDeque<Step>,
}

/// "ctrl+shift" -> modifiers; unknown names are ignored.
fn parse_modifiers(text: Option<&str>) -> Modifiers {
    let mut modifiers = Modifiers::NONE;
    for name in text.unwrap_or("").split('+') {
        match name {
            "ctrl" | "cmd" => modifiers = modifiers | Modifiers::COMMAND,
            "shift" => modifiers = modifiers | Modifiers::SHIFT,
            "alt" => modifiers = modifiers | Modifiers::ALT,
            _ => {}
        }
    }
    modifiers
}

impl Script {
    pub fn parse(source: &str) -> Result<Script, String> {
        let mut steps = VecDeque::new();
        for command in source.split(';').map(str::trim).filter(|command| !command.is_empty()) {
            let words: Vec<&str> = command.split_whitespace().collect();
            let number_at = |i: usize| -> Result<f32, String> { words.get(i).and_then(|word| word.parse().ok()).ok_or(format!("number expected: {command}")) };
            let position_at = |i: usize| -> Result<Pos2, String> { Ok(Pos2::new(number_at(i)?, number_at(i + 1)?)) };
            let button = if words[0] == "pan" { PointerButton::Secondary } else { PointerButton::Primary };
            let button_event = |pos: Pos2, pressed: bool, modifiers: Modifiers| Event::PointerButton { pos, button, pressed, modifiers };
            match words[0] {
                "move" => steps.push_back(Step::Events(vec![Event::PointerMoved(position_at(1)?)], Modifiers::NONE)),
                "click" => {
                    let (pos, modifiers) = (position_at(1)?, parse_modifiers(words.get(3).copied()));
                    steps.push_back(Step::Events(vec![Event::PointerMoved(pos)], modifiers));
                    steps.push_back(Step::Events(vec![button_event(pos, true, modifiers)], modifiers));
                    steps.push_back(Step::Events(vec![button_event(pos, false, modifiers)], modifiers));
                    steps.push_back(Step::Events(vec![], Modifiers::NONE));
                }
                "drag" | "pan" => {
                    let (start, end, modifiers) = (position_at(1)?, position_at(3)?, parse_modifiers(words.get(5).copied()));
                    steps.push_back(Step::Events(vec![Event::PointerMoved(start)], modifiers));
                    steps.push_back(Step::Events(vec![button_event(start, true, modifiers)], modifiers));
                    for k in 1..=8 {
                        steps.push_back(Step::Events(vec![Event::PointerMoved(start.lerp(end, k as f32 / 8.0))], modifiers));
                    }
                    steps.push_back(Step::Events(vec![button_event(end, false, modifiers)], modifiers));
                    steps.push_back(Step::Events(vec![], Modifiers::NONE));
                }
                "key" => {
                    let key = Key::from_name(words.get(1).ok_or("key expected")?).ok_or(format!("unknown key: {command}"))?;
                    let modifiers = parse_modifiers(words.get(2).copied());
                    let key_event = |pressed| Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers };
                    steps.push_back(Step::Events(vec![key_event(true)], modifiers));
                    steps.push_back(Step::Events(vec![key_event(false)], Modifiers::NONE));
                }
                "text" => steps.push_back(Step::Events(vec![Event::Text(command.get(5..).unwrap_or("").to_string())], Modifiers::NONE)),
                "wheel" => steps.push_back(Step::Events(
                    vec![Event::MouseWheel { unit: MouseWheelUnit::Line, delta: egui::vec2(0.0, number_at(1)?), modifiers: Modifiers::NONE, phase: egui::TouchPhase::Move }],
                    Modifiers::NONE,
                )),
                "scroll" | "pinch" | "twist" => {
                    // spread over a few frames, as fingers do
                    const FRAMES: f32 = 8.0;
                    let modifiers = if words[0] == "scroll" { parse_modifiers(words.get(3).copied()) } else { Modifiers::NONE };
                    let event = match words[0] {
                        "scroll" => Event::MouseWheel { unit: MouseWheelUnit::Point, delta: egui::vec2(number_at(1)?, number_at(2)?) / FRAMES, modifiers, phase: egui::TouchPhase::Move },
                        "pinch" => Event::Zoom(number_at(1)?.powf(1.0 / FRAMES)),
                        _ => Event::Rotate(number_at(1)?.to_radians() / FRAMES),
                    };
                    steps.extend((0..FRAMES as usize).map(|_| Step::Events(vec![event.clone()], modifiers)));
                }
                "doubletap" => steps.push_back(Step::DoubleTap),
                "wait" => {
                    for _ in 0..number_at(1)? as usize {
                        steps.push_back(Step::Events(vec![], Modifiers::NONE));
                    }
                }
                "dump" => steps.push_back(Step::Dump),
                "sleep" => steps.push_back(Step::Sleep(number_at(1)? as f64)),
                _ => return Err(format!("unknown command: {command}")),
            }
        }
        Ok(Script { steps })
    }

    pub fn done(&self) -> bool {
        self.steps.is_empty()
    }

    /// Feeds the next step into this frame's input. Returns true when the step asks for a state dump.
    pub fn feed(&mut self, raw: &mut RawInput) -> bool {
        match self.steps.pop_front() {
            Some(Step::Events(events, modifiers)) => {
                raw.modifiers = modifiers;
                raw.events.extend(events);
                false
            }
            Some(Step::Dump) => true,
            Some(Step::DoubleTap) => {
                crate::navigation::TWO_FINGER_DOUBLE_TAP.store(true, std::sync::atomic::Ordering::Relaxed);
                false
            }
            Some(Step::Sleep(seconds)) => {
                self.steps.push_front(Step::Until(std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds)));
                false
            }
            Some(Step::Until(deadline)) => {
                if std::time::Instant::now() < deadline {
                    std::thread::sleep(std::time::Duration::from_millis(15));
                    self.steps.push_front(Step::Until(deadline));
                }
                false
            }
            None => false,
        }
    }
}
