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

// Paging is discrete. Start a new gesture at half a notch, then require a full
// notch for each repeat so a split mouse tick does not advance twice.
#[derive(Default)]
pub struct Paging {
    last: Option<(MouseWheelUnit, f64, f32)>,
    distance: f32,
    pub pending: isize,
}
impl Paging {
    pub fn pages(&mut self, events: &[Event], now: f64) -> isize {
        let mut turns = 0;
        for e in events {
            let Event::MouseWheel {
                unit,
                delta,
                modifiers,
            } = e
            else {
                continue;
            };
            if modifiers.command
                || modifiers.ctrl
                || modifiers.mac_cmd
                || modifiers.shift
                || modifiers.alt
            {
                self.last = None;
                continue;
            }
            if !delta.y.is_finite() || delta.y == 0. || delta.y.abs() < delta.x.abs() {
                continue;
            }
            let direction = delta.y.signum();
            let (amount, gap) = match unit {
                MouseWheelUnit::Line => (delta.y.abs(), 0.075),
                MouseWheelUnit::Point => (delta.y.abs() / 60., 0.22),
                MouseWheelUnit::Page => (1., 0.),
            };
            if self
                .last
                .is_none_or(|(u, t, d)| u != *unit || d != direction || now - t > gap)
            {
                self.distance = 0.5;
            }
            self.last = Some((*unit, now, direction));
            self.distance += amount.min(10.);
            let n = self.distance.floor();
            self.distance -= n;
            turns -= direction as isize * n as isize;
        }
        turns.clamp(-10, 10)
    }
}

#[test]
fn discrete_pages_group_split_ticks_without_counting_inertia() {
    use eframe::egui::{Modifiers, vec2};
    let line = |y| Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., y),
        modifiers: Modifiers::NONE,
    };
    let mut p = Paging::default();
    assert_eq!(p.pages(&[line(-0.5)], 0.), 1);
    assert_eq!(p.pages(&[line(-0.5)], 0.012), 0);
    assert_eq!(p.pages(&[line(-0.5), line(-0.5)], 0.032), 1);
    assert_eq!(p.pages(&[line(-0.5)], 0.2), 1);
    assert_eq!(p.pages(&[line(0.5)], 0.205), -1);
    assert_eq!(p.pages(&[], 0.35), 0);
    assert_eq!(p.pages(&[line(-1.), line(-1.)], 0.4), 2);
    let point = |x, y| Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(x, y),
        modifiers: Modifiers::NONE,
    };
    assert_eq!(p.pages(&[point(70., -40.), point(0., -2.)], 0.6), 0);
    assert_eq!(p.pages(&[point(0., -28.)], 0.61), 1);
    assert_eq!(p.pages(&[point(0., -30.)], 0.62), 0);
    assert_eq!(p.pages(&[point(0., -30.)], 0.63), 1);
}
