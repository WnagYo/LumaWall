use super::*;
use controls::{Icon, icon};

#[derive(Clone, Copy)]
struct Camera {
    factor: f32,
    // Fraction of the image relative to its center, independent of resolution.
    offset: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            factor: 1.,
            offset: Vec2::ZERO,
        }
    }
}
impl Camera {
    fn change(&mut self, ratio: f32, point: Vec2, drag: Vec2, fit: Vec2) {
        let next = (self.factor * ratio).clamp(0.1, 64.);
        self.offset += (drag / next + point * (1. / next - 1. / self.factor)) / fit;
        self.offset = self.offset.clamp(Vec2::splat(-0.49), Vec2::splat(0.49));
        self.factor = next;
    }
}
pub struct Compare {
    pub(super) ids: [usize; 2],
    active: usize,
    linked: bool,
    cameras: [Camera; 2],
}
impl Compare {
    pub fn new(app: &Gallery) -> Res<Self> {
        let chosen: Vec<_> = app
            .order
            .iter()
            .copied()
            .filter(|id| app.selected.contains(id))
            .collect();
        if app.current.is_none() && chosen.len() > 2 {
            return Err(tr("请只选择两张图片", "Select just two images").into());
        }
        if app.order.len() < 2 {
            return Err(tr("至少需要两张图片", "At least two photos are required").into());
        }
        let first = app
            .current
            .or_else(|| chosen.first().copied())
            .unwrap_or(app.order[0]);
        let pos = app.order.iter().position(|&id| id == first).unwrap_or(0);
        let second = if chosen.len() == 2 && chosen.contains(&first) {
            *chosen.iter().find(|&&v| v != first).unwrap()
        } else {
            app.order
                .get(pos + 1)
                .copied()
                .unwrap_or(app.order[pos.saturating_sub(1)])
        };
        Ok(Self::pair([first, second]))
    }
    pub fn pair(ids: [usize; 2]) -> Self {
        Self {
            ids,
            active: 1,
            linked: true,
            cameras: Default::default(),
        }
    }
    pub(super) fn step(&mut self, order: &[usize], delta: isize) {
        let i = self.active;
        let Some(pos) = order.iter().position(|&id| id == self.ids[i]) else {
            return;
        };
        for n in 1..order.len() {
            let j = (pos as isize + delta * n as isize).rem_euclid(order.len() as _) as usize;
            if order[j] != self.ids[1 - i] {
                self.ids[i] = order[j];
                break;
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui, app: &mut Gallery) -> bool {
        let t = app.opts.theme;
        let r = ui.max_rect();
        let mut back = ui.input(|i| i.key_pressed(Key::Escape));
        let mut reset = ui.input(|i| i.key_pressed(Key::Num0));
        let mut ratio = 1.;
        if ui.input(|i| i.key_pressed(Key::Tab)) {
            self.active = 1 - self.active;
        }
        let mut step = ui.input(|i| {
            i.key_pressed(Key::ArrowRight) as isize - i.key_pressed(Key::ArrowLeft) as isize
        });
        let head = Rect::from_min_size(r.min, vec2(r.width(), 62.));
        ui.painter().rect_filled(head, 0, t.panel());
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(head.shrink2(vec2(16., 0.)))
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                back |= icon(ui, Icon::Back, tr("返回  Esc", "Back  Esc"), false).clicked();
                ui.label(RichText::new(tr("双图对比", "Compare")).font(ui::title_font(18.)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    reset |= icon(ui, Icon::Fit, tr("适应窗口  0", "Fit  0"), false).clicked();
                    if icon(ui, Icon::Plus, tr("放大", "Zoom in"), false).clicked() {
                        ratio = 1.25
                    }
                    if icon(ui, Icon::Minus, tr("缩小", "Zoom out"), false).clicked() {
                        ratio = 0.8
                    }
                    ui.separator();
                    if ui.button(tr("交换位置", "Swap sides")).clicked() {
                        self.ids.swap(0, 1);
                        self.cameras.swap(0, 1);
                        self.active = 1 - self.active;
                    }
                    ui.checkbox(&mut self.linked, tr("同步缩放与拖动", "Sync zoom and pan"));
                });
            },
        );
        let footer = Rect::from_min_size(pos2(r.left(), r.bottom() - 52.), vec2(r.width(), 52.));
        ui.scope_builder(UiBuilder::new().max_rect(footer.shrink2(vec2(18.,0.))).layout(Layout::left_to_right(Align::Center)),|ui|{
            ui.label(RichText::new(tr("单击选择一侧   ·   滚轮缩放   ·   拖动平移   ·   双击复位","Click to select   ·   Scroll to zoom   ·   Drag to pan   ·   Double-click to fit")).size(13.).color(t.muted()));
            ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                if icon(ui,Icon::Next,tr("下一张","Next"),false).clicked(){step=1;}
                ui.label(if self.active==0{tr("切换左图","Change A")}else{tr("切换右图","Change B")});
                if icon(ui,Icon::Back,tr("上一张","Previous"),false).clicked(){step=-1;}
            });
        });
        if step != 0 {
            self.step(&app.order, step);
            app.loader.refocus();
        }
        let width = (r.width() - 36.) / 2.;
        let panes = [0., 1.].map(|i| {
            Rect::from_min_size(
                r.min + vec2(12. + (width + 12.) * i, 74.),
                vec2(width, r.height() - 126.),
            )
        });
        let images = panes.map(|mut p| {
            p.min.y += 46.;
            p.shrink(2.)
        });
        let sizes = [0, 1].map(|i| {
            let item = &app.items[self.ids[i]];
            let s = vec2(item.w.max(1) as _, item.h.max(1) as _);
            if app.library.book.note(&item.path).rotation % 2 == 1 {
                vec2(s.y, s.x)
            } else {
                s
            }
        });
        let fit = [0, 1].map(|i| Scale::Fit.factor(sizes[i], images[i].size(), 1.));
        for i in 0..2 {
            let response =
                ui.interact(panes[i], ui.id().with(("pane", i)), Sense::click_and_drag());
            let wheel = if response.hovered() {
                ui.input(|s| s.smooth_scroll_delta.y / 240. + s.zoom_delta().ln())
            } else {
                0.
            };
            if response.clicked() || response.dragged() || wheel != 0. {
                self.active = i;
                reset |= response.double_clicked();
                let anchor =
                    response.hover_pos().unwrap_or(images[i].center()) - images[i].center();
                self.cameras[i].change(
                    wheel.exp(),
                    anchor,
                    response.drag_delta(),
                    sizes[i] * fit[i],
                );
            }
        }
        let i = self.active;
        if ratio != 1. {
            self.cameras[i].change(ratio, Vec2::ZERO, Vec2::ZERO, sizes[i] * fit[i]);
        }
        if reset {
            self.cameras[i] = Camera::default()
        }
        if self.linked {
            self.cameras[1 - i] = self.cameras[i];
        }
        for i in 0..2 {
            let item = &app.items[self.ids[i]];
            let pane = panes[i];
            let p = ui.painter();
            let active = i == self.active;
            let accent = if active { t.accent() } else { t.muted() };
            p.rect_filled(pane, 10, t.panel());
            p.rect_stroke(
                pane,
                10,
                Stroke::new(
                    if active { 1.6_f32 } else { 1_f32 },
                    if active { accent } else { t.rule() },
                ),
                StrokeKind::Inside,
            );
            let at = pane.min + vec2(24., 23.);
            p.rect_filled(
                Rect::from_center_size(at, Vec2::splat(24.)),
                6,
                if active {
                    settings::tint(t)
                } else {
                    t.surface()
                },
            );
            p.text(
                at,
                Align2::CENTER_CENTER,
                ["A", "B"][i],
                ui::title_font(13.),
                accent,
            );
            chrome::single_line(
                p,
                at + vec2(22., 0.),
                width - 202.,
                &item.display_name(),
                ui::title_font(14.),
                t.fg(),
            );
            let cam = self.cameras[i];
            let zoom = fit[i] * cam.factor;
            let size = sizes[i] * zoom;
            let percent = zoom * ui.ctx().pixels_per_point() * 100.;
            p.text(
                pane.right_top() + vec2(-14., 23.),
                Align2::RIGHT_CENTER,
                format!("{} × {}   ·   {:.0}%", item.w, item.h, percent),
                FontId::proportional(12.),
                t.muted(),
            );
            let area = images[i];
            let p = ui.painter_at(area);
            p.rect_filled(area, 8, t.surface());
            let full = app.loader.get(&item.path, true);
            if full.is_none() {
                ui.ctx().request_repaint_after(Duration::from_millis(60));
            }
            match full.or_else(|| app.loader.preview(&item.path)) {
                Some(Ok(tex)) => {
                    let dest = Rect::from_center_size(area.center() + cam.offset * size, size);
                    crate::viewer_tools::photo_mesh(
                        &p,
                        tex.id(),
                        dest.center(),
                        dest.size(),
                        app.library.book.note(&item.path).rotation,
                    );
                }
                Some(Err(_)) => {
                    p.text(
                        area.center(),
                        Align2::CENTER_CENTER,
                        tr("无法加载图片", "Cannot load image"),
                        FontId::proportional(14.),
                        t.muted(),
                    );
                }
                None => {
                    ui.put(
                        Rect::from_center_size(area.center(), Vec2::splat(24.)),
                        Spinner::new(),
                    );
                }
            }
        }
        !back
    }
}
#[test]
fn linked_zoom_keeps_anchor() {
    let mut camera = Camera::default();
    let fit = vec2(420., 280.);
    let point = vec2(120., 80.);
    camera.change(2., point, Vec2::ZERO, fit);
    assert!((camera.offset * fit * 2. + point).length() < 0.001);
    camera.change(0.5, point, Vec2::ZERO, fit);
    assert!(camera.offset.length() < 0.001);
}
