use eframe::egui::{Event, MouseWheelUnit};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Action {
    #[default]
    Zoom,
    Navigate,
}

#[derive(Default)]
pub struct Wheel {
    rest: f32,
    last: f64,
    modified: bool,
}
impl Wheel {
    // Read physical wheel events rather than counting frames of scroll inertia.
    pub fn steps(&mut self, events: &[Event], now: f64, modified: bool) -> i32 {
        if now - self.last > 0.32 || self.modified != modified {
            self.rest = 0.;
        }
        self.modified = modified;
        let mut steps = 0;
        for e in events {
            let Event::MouseWheel {
                unit,
                delta,
                modifiers,
            } = e
            else {
                continue;
            };
            if modified != (modifiers.ctrl || modifiers.command || modifiers.mac_cmd)
                || modifiers.shift
            {
                continue;
            }
            let d = match unit {
                MouseWheelUnit::Line => delta.y,
                MouseWheelUnit::Page => delta.y.signum(),
                MouseWheelUnit::Point => delta.y / 60.,
            };
            if d == 0. || delta.y == 0. {
                continue;
            }
            if self.rest * d < 0. {
                self.rest = 0.;
            }
            self.last = now;
            self.rest += d;
            let n = self.rest.trunc();
            self.rest -= n;
            steps += n as i32;
        }
        steps.clamp(-10, 10)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Modifiers, vec2};
    #[test]
    fn wheel_and_trackpad() {
        let mut wheel = Wheel::default();
        let event = |delta, ctrl| Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0., delta),
            modifiers: Modifiers {
                ctrl,
                ..Default::default()
            },
        };
        assert_eq!(wheel.steps(&[event(-1., false)], 0., false), -1);
        assert_eq!(wheel.steps(&[], 0.02, false), 0);
        assert_eq!(wheel.steps(&[event(1., false)], 0.03, true), 0);
        assert_eq!(wheel.steps(&[event(1., true)], 0.04, true), 1);
        assert_eq!(wheel.steps(&[event(-0.5, false)], 0.1, false), 0);
        assert_eq!(wheel.steps(&[event(-0.5, false)], 0.2, false), -1);
        assert_eq!(wheel.steps(&[event(-0.5, false)], 0.3, false), 0);
        assert_eq!(wheel.steps(&[event(-0.5, false)], 1.1, false), 0);
    }
}
