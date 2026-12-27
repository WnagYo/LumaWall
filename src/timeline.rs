use super::*;
use crate::wall::Section;
#[derive(Default)]
pub struct Navigation {
    pub jump: Option<usize>,
    pub active: usize,
    follow: Option<usize>,
}
pub fn sections(items: &[Item], order: &[usize], years: bool) -> Vec<Section> {
    let mut groups: Vec<Section> = Vec::new();
    for (i, &id) in order.iter().enumerate() {
        let span = if items[id].w > items[id].h { 2 } else { 1 };
        let stamp = &items[id].time;
        let key = stamp
            .get(..if years { 4 } else { 7 })
            .filter(|s| s.is_ascii())
            .unwrap_or("");
        if let Some(g) = groups.last_mut().filter(|g| g.key == key) {
            g.spans += span;
            g.count += 1
        } else {
            groups.push(Section {
                start: i,
                count: 1,
                spans: span,
                key: key.to_owned(),
                y: 0.,
            });
        }
    }
    groups
}
fn label(key: &str) -> String {
    if key.is_empty() {
        return tr("时间未知", "Undated").into();
    }
    if let Some((y, m)) = key.split_once('.') {
        let month = m.parse::<usize>().unwrap_or(0);
        let names = [
            "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        if i18n::english() {
            format!("{} {y}", names[month.min(12)])
        } else {
            format!("{y} 年 {month} 月")
        }
    } else {
        fmt_tr!("{key} 年", "{key}")
    }
}
impl Gallery {
    pub fn timeline_rail(&mut self, ui: &mut Ui, mut area: Rect) -> Rect {
        let groups = &self.wall.sections;
        if groups.is_empty() {
            return area;
        }
        let t = self.opts.theme;
        let w = if area.width() < 790. { 83. } else { 102. };
        let rect = Rect::from_min_max(pos2(area.right() - w, area.top()), area.max);
        area.max.x -= w + 12.;
        let mut rail = ui.new_child(UiBuilder::new().id_salt("timeline").max_rect(rect));
        rail.set_clip_rect(rect);
        let p = rail.painter().clone();
        p.text(
            rect.min + vec2(11., 19.),
            Align2::LEFT_CENTER,
            if self.opts.sort == 5 {
                tr("年份", "Years")
            } else {
                tr("月份", "Months")
            },
            ui::title_font(13.),
            t.muted(),
        );
        rail.add_space(42.);
        rail.spacing_mut().item_spacing.y = 3.;
        let mut scroll = ScrollArea::vertical()
            .id_salt("dates")
            .auto_shrink([false, false]);
        let active = self.timeline.active.min(groups.len() - 1);
        if self.timeline.follow != Some(active)
            && !ui.input(|i| i.pointer.hover_pos().is_some_and(|p| rect.contains(p)))
        {
            scroll = scroll.vertical_scroll_offset(
                (active as f32 * 35. - (rect.height() - 76.) * 0.5).max(0.),
            );
            self.timeline.follow = Some(active);
        }
        scroll.show_rows(&mut rail, 32., groups.len(), |ui, rows| {
            for j in rows {
                let group = &groups[j];
                let (r, res) = ui.allocate_exact_size(vec2(w - 4., 32.), Sense::click());
                let hot = j == active;
                if hot || res.hovered() {
                    ui.painter()
                        .rect_filled(r, 8, if hot { settings::tint(t) } else { t.panel() });
                }
                let c = if hot { t.accent() } else { t.muted() };
                let display = if group.key.is_empty() {
                    tr("未知", "Undated")
                } else {
                    &group.key
                };
                ui.painter().text(
                    r.left_center() + vec2(11., 0.),
                    Align2::LEFT_CENTER,
                    display,
                    if hot {
                        ui::title_font(13.)
                    } else {
                        FontId::proportional(13.)
                    },
                    c,
                );
                if hot {
                    ui.painter()
                        .circle_filled(r.right_center() - vec2(10., 0.), 2.5, c);
                }
                if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.library.restore = None;
                    self.timeline.jump = Some(group.start);
                }
            }
        });
        area
    }
    pub fn wall_position(&mut self, ui: &mut Ui, viewport: Rect, offset: Vec2) {
        let t = self.opts.theme;
        let groups = &self.wall.sections;
        let active = groups
            .partition_point(|s| s.y <= viewport.top() + 8.)
            .saturating_sub(1);
        if self.timeline.active != active {
            self.timeline.active = active;
            ui.ctx().request_repaint();
        }
        for section in groups
            .iter()
            .skip(active)
            .take_while(|s| s.y <= viewport.bottom())
        {
            if section.y + 44. < viewport.top() {
                continue;
            }
            let left = pos2(0., section.y + 20.) + offset;
            let title = label(&section.key);
            let p = ui.painter();
            let title = p.text(
                left,
                Align2::LEFT_CENTER,
                title,
                ui::title_font(16.),
                t.fg(),
            );
            let count = if section.count == 1 {
                tr("1 张", "1 photo").into()
            } else {
                fmt_tr!("{} 张", "{} photos", section.count)
            };
            let count = p.text(
                title.right_center() + vec2(12., 0.),
                Align2::LEFT_CENTER,
                count,
                FontId::proportional(12.5),
                t.muted(),
            );
            p.hline(
                count.right() + 16. ..=left.x + viewport.width() - 4.,
                left.y,
                Stroke::new(1_f32, t.rule()),
            );
        }
        let mut target = None;
        if let Some(i) = self.timeline.jump.take() {
            target = Some(groups.iter().find(|s| s.start == i).map_or(0., |s| s.y));
        } else if self.reveal {
            if let Some(i) = self.order.iter().position(|&id| Some(id) == self.anchor) {
                target = Some(self.wall.rects[i].center().y - viewport.height() / 2.);
            }
        } else if self.loading.is_none() {
            if let Some(mark) = self.library.restore.take() {
                if let Some(i) = self
                    .order
                    .iter()
                    .position(|&id| self.items[id].path == mark.path)
                {
                    let rect = self.wall.rects[i];
                    target = Some(rect.top() + rect.height() * mark.offset);
                }
            }
        }
        if let Some(y) = target {
            ui.scroll_with_delta_animation(
                vec2(0., viewport.top() - y.max(0.)),
                style::ScrollAnimation::none(),
            );
            ui.ctx().request_repaint();
        } else if self.opts.history && self.search.is_empty() && !self.starred {
            let top = viewport.top();
            if let Some(&i) = self
                .wall
                .visible(top, viewport.bottom())
                .iter()
                .min_by(|&&a, &&b| {
                    (self.wall.rects[a].top() - top)
                        .abs()
                        .total_cmp(&(self.wall.rects[b].top() - top).abs())
                })
            {
                let r = self.wall.rects[i];
                self.library.last = Some(library::Mark {
                    path: self.items[self.order[i]].path.clone(),
                    offset: ((top - r.top()) / r.height().max(1.)).clamp(-2., 1.),
                });
            }
        }
    }
}
