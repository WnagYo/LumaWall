use super::*;

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, Eq, PartialEq)]
pub enum Theme {
    #[default]
    Paper,
    Dark,
    Edge,
}
impl Theme {
    pub const ALL: [Self; 3] = [Self::Paper, Self::Dark, Self::Edge];
    pub fn label(self) -> &'static str {
        match self {
            Self::Paper => tr("留白", "Paper"),
            Self::Dark => tr("暗房", "Darkroom"),
            Self::Edge => tr("无界", "Edge"),
        }
    }
    pub fn surface(self) -> Color32 {
        match self {
            Self::Paper => Color32::from_rgb(249, 249, 247),
            Self::Dark => Color32::from_rgb(24, 25, 27),
            Self::Edge => Color32::from_rgb(9, 10, 12),
        }
    }
    pub fn accent(self) -> Color32 {
        match self {
            Self::Paper => Color32::from_rgb(21, 100, 88),
            Self::Dark => Color32::from_rgb(255, 175, 108),
            Self::Edge => Color32::from_rgb(164, 203, 255),
        }
    }
    pub fn muted(self) -> Color32 {
        if self == Self::Paper {
            Color32::from_rgb(96, 102, 103)
        } else {
            Color32::from_gray(175)
        }
    }
    pub fn panel(self) -> Color32 {
        match self {
            Self::Paper => Color32::WHITE,
            Self::Dark => Color32::from_rgb(41, 42, 45),
            Self::Edge => Color32::from_rgb(30, 31, 34),
        }
    }
    pub fn fg(self) -> Color32 {
        if self == Self::Paper {
            Color32::from_gray(32)
        } else {
            Color32::from_gray(242)
        }
    }
    pub fn gap(self) -> f32 {
        match self {
            Self::Paper => 16.,
            Self::Dark => 9.,
            Self::Edge => 3.,
        }
    }
    pub fn radius(self) -> u8 {
        match self {
            Self::Paper => 6,
            Self::Dark => 10,
            Self::Edge => 1,
        }
    }
    pub fn rule(self) -> Color32 {
        if self == Self::Paper {
            Color32::from_rgb(228, 231, 233)
        } else {
            Color32::from_rgb(62, 64, 68)
        }
    }
    pub fn set(self, ctx: &Context) {
        let light = self == Self::Paper;
        let mut v = if light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.panel_fill = self.surface();
        v.window_fill = self.panel();
        v.extreme_bg_color = self.surface();
        v.override_text_color = Some(self.fg());
        v.selection.bg_fill = if light {
            Color32::from_rgb(200, 228, 221)
        } else {
            Color32::from_gray(75)
        };
        v.selection.stroke = Stroke::new(1.5f32, self.accent());
        let hover = if light {
            Color32::from_gray(223)
        } else {
            Color32::from_gray(66)
        };
        v.widgets.inactive.weak_bg_fill = if light {
            Color32::from_gray(235)
        } else {
            Color32::from_gray(50)
        };
        v.widgets.hovered.weak_bg_fill = hover;
        v.widgets.active.weak_bg_fill = hover;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = 7.into();
            w.bg_stroke = Stroke::NONE;
        }
        v.menu_corner_radius = 12.into();
        v.window_stroke = Stroke::new(1_f32, self.rule());
        v.popup_shadow = epaint::Shadow {
            offset: [0, 7],
            blur: 26,
            spread: 0,
            color: Color32::from_black_alpha(if light { 36 } else { 88 }),
        };
        ctx.set_visuals(v);
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default = "enabled_by_default")]
    pub autoplay: bool,
    #[serde(default = "enabled_by_default")]
    pub auto_hide_bars: bool,
    #[serde(default)]
    pub compact: bool,
    #[serde(default)]
    pub display: Display,
    pub theme: Theme,
    pub wheel: wheel::Action,
    #[serde(default)]
    pub language: Language,
}
fn enabled_by_default() -> bool {
    true
}
impl Preferences {
    pub fn of(opts: &Options) -> Self {
        Self {
            theme: opts.theme,
            compact: opts.compact,
            display: opts.display,
            autoplay: opts.autoplay,
            auto_hide_bars: opts.auto_hide_bars,
            wheel: opts.wheel,
            language: opts.language,
        }
    }
    pub fn read(dir: &std::path::Path) -> Option<Self> {
        serde_json::from_slice(&fs::read(dir.join("view.json")).ok()?).ok()
    }
    pub fn apply(self, opts: &mut Options) {
        opts.theme = self.theme;
        opts.compact = self.compact;
        opts.display = self.display;
        opts.autoplay = self.autoplay;
        opts.auto_hide_bars = self.auto_hide_bars;
        opts.wheel = self.wheel;
        opts.language = self.language;
    }
    pub fn store(self, dir: &std::path::Path) -> std::io::Result<()> {
        // Keep older portable clients and stale windows from undoing these preferences on exit.
        let tmp = dir.join(format!("view-{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec(&self)?)?;
        fs::rename(tmp, dir.join("view.json"))
    }
}
impl Gallery {
    pub fn check_collection(&mut self, ctx: &Context) {
        let f = self.opts.display.features;
        if (!f.favorites && self.starred || !f.albums && self.desk.album.is_some())
            && matches!(self.dialog, None | Some(Cmd::Settings))
            && self.comparison.is_none()
        {
            self.switch_collection(ctx, false);
        }
    }
    pub(super) fn features_changed(&mut self, ctx: &Context) {
        let f = self.opts.display.features;
        // An already confirmed move must finish updating the library.
        if !self.similar.as_ref().is_some_and(|s| s.moving) {
            if self.dialog.is_some_and(|c| !f.allows(c)) {
                self.dialog = None;
            }
            if !f.similar {
                self.similar = None;
            }
        }
        if f.ratings != self.last_view.display.features.ratings {
            if !f.ratings {
                for filter in [&mut self.desk.filter, &mut self.desk.draft] {
                    filter.stars = 0;
                    filter.color = 0;
                    filter.flag = 0;
                    filter.tag.clear();
                }
            }
            self.filter();
            if self.current.is_some_and(|i| !self.order.contains(&i)) {
                self.search.clear();
                self.filter();
            }
        }
        if !f.allows(Cmd::Explore) {
            if self.explorer.take().is_some() {
                self.play = false;
                self.filter();
            }
        } else if self.dialog == Some(Cmd::Explore) {
            if let Some(mut browser) = self.explorer.take() {
                browser.refresh(self);
                self.explorer = Some(browser);
            }
        }
        self.check_collection(ctx);
    }
    pub fn sync_view(&mut self, ctx: &Context) {
        let view = Preferences::of(&self.opts);
        if view != self.last_view {
            if view.display.features != self.last_view.display.features {
                self.features_changed(ctx);
            }
            if view.wheel != self.last_view.wheel {
                self.paging = wheel::Paging::default();
            }
            if view.display.scale != self.last_view.display.scale {
                self.motion.reset();
                self.zoom = 0.;
                self.pan = Vec2::ZERO;
            }
            if let Err(e) = view.store(&home()) {
                self.notify(fmt_tr!(
                    "偏好保存失败：{e}",
                    "Could not save preferences. {e}"
                ));
            }
            self.opts.save();
            if view.language != self.last_view.language {
                view.language.activate(ctx);
                self.filter();
            }
            self.last_view = view;
            view.theme.set(ctx);
            ctx.request_repaint();
        } else if self.last_check.elapsed() >= Duration::from_millis(400) {
            self.last_check = Instant::now();
            if let Some(other) = Preferences::read(&home()).filter(|v| *v != view) {
                if other.display.scale != view.display.scale {
                    self.motion.reset();
                    self.zoom = 0.;
                    self.pan = Vec2::ZERO;
                }
                other.apply(&mut self.opts);
                if other.display.features != self.last_view.display.features {
                    self.features_changed(ctx);
                }
                if other.autoplay != self.last_view.autoplay {
                    if let Some(p) = self
                        .player
                        .as_mut()
                        .filter(|p| p.active() && p.paused() == other.autoplay)
                    {
                        p.toggle(Instant::now());
                    }
                }
                if other.language != self.last_view.language {
                    other.language.activate(ctx);
                    self.filter();
                }
                self.last_view = other;
                self.wheel = wheel::Wheel::default();
                self.paging = wheel::Paging::default();
                other.theme.set(ctx);
                ctx.request_repaint();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_window_does_not_reset_new_preferences() {
        let dir = std::env::temp_dir().join(format!("lw-prefs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut opts = Options::default();
        let desired = Preferences {
            theme: Theme::Edge,
            compact: true,
            display: Display {
                scale: Scale::Small,
                ..Default::default()
            },
            autoplay: false,
            auto_hide_bars: false,
            wheel: wheel::Action::Navigate,
            language: Language::English,
        };
        Preferences::of(&opts).store(&dir).unwrap();
        desired.store(&dir).unwrap();
        fs::write(dir.join("settings.json"), b"{}").unwrap();
        Preferences::read(&dir).unwrap().apply(&mut opts);
        assert_eq!(desired, Preferences::of(&opts));
        let _ = fs::remove_dir_all(dir);
    }
}
