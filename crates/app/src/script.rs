//! `--script`: synthetic input for checks without touching the real mouse or keyboard.
//! Commands separated by ';': `click x y [mods]`, `drag x1 y1 x2 y2 [mods]`, `move x y`, `key K [mods]`,
//! `text …`, `wheel n`, `wait n`, `dump`. Coordinates are window points; mods like `ctrl+shift`.

use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput};
use std::collections::VecDeque;

enum Step {
    Events(Vec<Event>, Modifiers),
    Dump,
    /// Real time, for network loads (tiles): frames run as long as it lasts.
    Sleep(f64),
    Until(std::time::Instant),
}

pub struct Script {
    steps: VecDeque<Step>,
}

fn mods(s: Option<&str>) -> Modifiers {
    let mut m = Modifiers::NONE;
    for p in s.unwrap_or("").split('+') {
        match p {
            "ctrl" | "cmd" => m = m | Modifiers::COMMAND,
            "shift" => m = m | Modifiers::SHIFT,
            "alt" => m = m | Modifiers::ALT,
            _ => {}
        }
    }
    m
}

impl Script {
    pub fn parse(src: &str) -> Result<Script, String> {
        let mut steps = VecDeque::new();
        for cmd in src.split(';').map(str::trim).filter(|c| !c.is_empty()) {
            let w: Vec<&str> = cmd.split_whitespace().collect();
            let num = |i: usize| -> Result<f32, String> { w.get(i).and_then(|x| x.parse().ok()).ok_or(format!("nombre attendu : {cmd}")) };
            let pos = |i: usize| -> Result<Pos2, String> { Ok(Pos2::new(num(i)?, num(i + 1)?)) };
            let button = |p: Pos2, pressed: bool, m: Modifiers| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: m };
            match w[0] {
                "move" => steps.push_back(Step::Events(vec![Event::PointerMoved(pos(1)?)], Modifiers::NONE)),
                "click" => {
                    let (p, m) = (pos(1)?, mods(w.get(3).copied()));
                    steps.push_back(Step::Events(vec![Event::PointerMoved(p)], m));
                    steps.push_back(Step::Events(vec![button(p, true, m)], m));
                    steps.push_back(Step::Events(vec![button(p, false, m)], m));
                    steps.push_back(Step::Events(vec![], Modifiers::NONE));
                }
                "drag" => {
                    let (a, b, m) = (pos(1)?, pos(3)?, mods(w.get(5).copied()));
                    steps.push_back(Step::Events(vec![Event::PointerMoved(a)], m));
                    steps.push_back(Step::Events(vec![button(a, true, m)], m));
                    for k in 1..=8 {
                        steps.push_back(Step::Events(vec![Event::PointerMoved(a.lerp(b, k as f32 / 8.0))], m));
                    }
                    steps.push_back(Step::Events(vec![button(b, false, m)], m));
                    steps.push_back(Step::Events(vec![], Modifiers::NONE));
                }
                "key" => {
                    let key = Key::from_name(w.get(1).ok_or("touche attendue")?).ok_or(format!("touche inconnue : {cmd}"))?;
                    let m = mods(w.get(2).copied());
                    let ev = |pressed| Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: m };
                    steps.push_back(Step::Events(vec![ev(true)], m));
                    steps.push_back(Step::Events(vec![ev(false)], Modifiers::NONE));
                }
                "text" => steps.push_back(Step::Events(vec![Event::Text(cmd.get(5..).unwrap_or("").to_string())], Modifiers::NONE)),
                "wheel" => steps.push_back(Step::Events(
                    vec![Event::MouseWheel { unit: MouseWheelUnit::Line, delta: egui::vec2(0.0, num(1)?), modifiers: Modifiers::NONE, phase: egui::TouchPhase::Move }],
                    Modifiers::NONE,
                )),
                "wait" => {
                    for _ in 0..num(1)? as usize {
                        steps.push_back(Step::Events(vec![], Modifiers::NONE));
                    }
                }
                "dump" => steps.push_back(Step::Dump),
                "sleep" => steps.push_back(Step::Sleep(num(1)? as f64)),
                _ => return Err(format!("commande inconnue : {cmd}")),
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
            Some(Step::Events(ev, m)) => {
                raw.modifiers = m;
                raw.events.extend(ev);
                false
            }
            Some(Step::Dump) => true,
            Some(Step::Sleep(s)) => {
                self.steps.push_front(Step::Until(std::time::Instant::now() + std::time::Duration::from_secs_f64(s)));
                false
            }
            Some(Step::Until(t)) => {
                if std::time::Instant::now() < t {
                    std::thread::sleep(std::time::Duration::from_millis(15));
                    self.steps.push_front(Step::Until(t));
                }
                false
            }
            None => false,
        }
    }
}
