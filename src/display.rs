use super::*;
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Scale {
    #[default]
    Fit,
    Small,
    Actual,
    Width,
}
impl Scale {
    pub fn factor(self, size: Vec2, area: Vec2, ppp: f32) -> f32 {
        let w = area.x / size.x;
        let fit = w.min(area.y / size.y);
        match self {
            Self::Fit => fit,
            Self::Small => fit.min(1. / ppp),
            Self::Actual => 1. / ppp,
            Self::Width => w,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub scale: Scale,
    pub double_zoom: bool,
    pub smooth: bool,
    pub idle_cursor: bool,
    pub disk: bool,
}
impl Default for Display {
    fn default() -> Self {
        Self {
            scale: Scale::Fit,
            double_zoom: false,
            smooth: true,
            idle_cursor: true,
            disk: true,
        }
    }
}
#[derive(Default)]
pub struct Motion {
    pub target: Option<f32>,
    pub anchor: Vec2,
    pub fitted: bool,
    pub positioned: bool,
    pub last_input: f64,
}
impl Motion {
    pub fn reset(&mut self) {
        self.target = None;
        self.fitted = false;
        self.positioned = false;
    }
}
impl Gallery {
    pub fn scale_by(&mut self, zoom: f32, factor: f32, fit: f32, anchor: Vec2) {
        let base = self.motion.target.unwrap_or(zoom);
        self.motion.target = Some((base * factor).clamp(fit.min(1.) * 0.1, fit.max(1.) * 24.));
        self.motion.anchor = anchor;
        self.zoom = zoom;
    }
    pub fn animate_zoom(&mut self, ctx: &Context) {
        let Some(target) = self.motion.target else {
            return;
        };
        let k = if self.opts.display.smooth {
            1. - (-ctx.input(|i| i.stable_dt.clamp(0.008, 0.05)) * 30.).exp()
        } else {
            1.
        };
        let mut next = self.zoom + (target - self.zoom) * k;
        if (target - next).abs() < target * 0.001 {
            next = target;
            self.motion.target = None;
        } else {
            ctx.request_repaint();
        }
        let point = self.motion.anchor;
        self.pan = point - (point - self.pan) * (next / self.zoom);
        self.zoom = next;
    }
    pub fn hide_pointer(&mut self, ui: &Ui, hit: Rect) -> bool {
        let (time, active) = ui.input(|i| {
            (
                i.time,
                i.pointer.any_down()
                    || i.pointer.hover_pos().is_none_or(|p| !hit.contains(p))
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            Event::PointerMoved(_) | Event::Key { .. } | Event::MouseWheel { .. }
                        )
                    }),
            )
        });
        if !self.full
            || !self.opts.display.idle_cursor
            || active
            || !ui.is_enabled()
            || ui.memory(|m| m.any_popup_open())
        {
            self.motion.last_input = time;
            return false;
        }
        let wait = 2. - (time - self.motion.last_input);
        if wait > 0. {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(wait));
            return false;
        }
        ui.ctx().set_cursor_icon(CursorIcon::None);
        true
    }
}
#[test]
fn display_scale_handles_hidpi() {
    let a = vec2(1200., 800.);
    let s = vec2(200., 400.);
    assert_eq!(Scale::Fit.factor(s, a, 2.), 2.);
    assert_eq!(Scale::Small.factor(s, a, 2.), 0.5);
    assert_eq!(Scale::Actual.factor(s, a, 2.), 0.5);
    assert_eq!(Scale::Width.factor(s, a, 2.), 6.);
    assert_eq!(Scale::Small.factor(s * 10., a, 2.), 0.2);
}
