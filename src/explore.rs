//! Read-only, local views over the current filtered photo list.
use super::*;
use chrono::{Datelike, NaiveDate};
use controls::{Icon, draw};
use std::collections::BTreeMap;

mod atlas;
mod stats;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Map,
    Calendar,
    Memories,
    Statistics,
}
impl Page {
    const ALL: [Self; 4] = [Self::Map, Self::Calendar, Self::Memories, Self::Statistics];
    fn enabled(self, f: display::Features) -> bool {
        match self {
            Self::Map => f.map,
            Self::Calendar => f.calendar,
            Self::Memories => f.memories,
            Self::Statistics => f.statistics,
        }
    }
    fn annual(self) -> bool {
        matches!(self, Self::Calendar | Self::Memories)
    }
}
type Groups = BTreeMap<NaiveDate, Vec<usize>>;
struct Open {
    ids: Vec<usize>,
    play: bool,
}
fn open(ids: &[usize]) -> Option<Open> {
    (!ids.is_empty()).then(|| Open {
        ids: ids.to_vec(),
        play: false,
    })
}
pub struct Browser {
    page: Page,
    years: Vec<i32>,
    year: i32,
    month: u32,
    all: bool,
    days: Groups,
    months: BTreeMap<u32, Vec<usize>>,
    highlights: Vec<usize>,
    atlas: atlas::Atlas,
    stats: stats::Stats,
    modified: usize,
    samples: usize,
    unknown: usize,
    language: bool,
}
fn date(i: &Item) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(i.time.get(..10)?, "%Y.%m.%d").ok()
}
fn preference(app: &Gallery, id: usize) -> (bool, bool, u8, bool, u64) {
    let item = &app.items[id];
    let note = app.library.book.note(&item.path);
    let f = app.opts.display.features;
    (
        !f.ratings || note.flag != -1,
        f.favorites && app.opts.stars.contains(&item.path),
        if f.ratings { note.stars } else { 0 },
        f.ratings && note.flag == 1,
        u64::from(item.w) * u64::from(item.h),
    )
}
pub(super) fn center(c: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(c, vec2(w, h))
}
fn text(p: &Painter, pt: Pos2, s: impl ToString, size: f32, color: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s.to_string(),
        FontId::proportional(size),
        color,
    );
}
fn heading(p: &Painter, pt: Pos2, s: impl ToString, size: f32, color: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s.to_string(),
        ui::title_font(size),
        color,
    );
}
fn button(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn icon(ui: &Ui, r: Rect, symbol: Icon, label: &str, t: Theme) -> bool {
    let res = button(ui, r, ("explore-icon", label)).on_hover_text(label);
    ui.painter().rect_filled(
        r,
        8,
        if res.hovered() {
            settings::tint(t)
        } else {
            t.surface()
        },
    );
    draw(ui.painter(), center(r.center(), 17., 17.), symbol, t.fg());
    res.clicked()
}
fn empty(ui: &Ui, r: Rect, t: Theme, s: &str) {
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(15.),
        t.muted(),
    );
}
fn picture(ui: &Ui, app: &mut Gallery, id: usize, r: Rect, radius: u8) {
    if !ui.is_rect_visible(r) {
        return;
    }
    let it = &app.items[id];
    let p = ui.painter();
    p.rect_filled(r, radius, app.opts.theme.rule());
    if let Some(Ok(tex)) = app.loader.get(&it.path, false) {
        let a = app.library.book.note(&it.path).rotation % 4;
        let box_rect = if a % 2 == 0 {
            r
        } else {
            center(r.center(), r.height(), r.width())
        };
        let aspect = box_rect.aspect_ratio() / tex.aspect_ratio();
        let uv = center(pos2(0.5, 0.5), aspect.min(1.), (1. / aspect).min(1.));
        if a == 0 {
            Image::new(&tex)
                .uv(uv)
                .corner_radius(radius)
                .paint_at(ui, r);
        } else {
            let mut mesh = Mesh::with_texture(tex.id());
            mesh.add_rect_with_uv(box_rect, uv, Color32::WHITE);
            mesh.rotate(
                emath::Rot2::from_angle(a as f32 * std::f32::consts::FRAC_PI_2),
                r.center(),
            );
            p.add(mesh);
        }
    }
}
fn shade(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    let low = Color32::from_black_alpha(172);
    let high = Color32::from_black_alpha(12);
    for (pt, c) in [
        (r.left_top(), high),
        (r.right_top(), high),
        (r.left_bottom(), low),
        (r.right_bottom(), low),
    ] {
        m.colored_vertex(pt, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    p.add(m);
}
fn month_name(m: u32) -> String {
    if i18n::english() {
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][(m - 1) as usize]
            .into()
    } else {
        format!("{m} 月")
    }
}
impl Browser {
    pub fn new(app: &Gallery) -> Self {
        let mut b = Self {
            page: Page::Map,
            years: vec![],
            year: 0,
            month: 0,
            all: true,
            days: Groups::new(),
            months: BTreeMap::new(),
            highlights: vec![],
            atlas: Default::default(),
            stats: Default::default(),
            modified: 0,
            samples: 0,
            unknown: 0,
            language: i18n::english(),
        };
        b.refresh(app);
        let f = app.opts.display.features;
        if b.page == Page::Map && b.atlas.located() == 0 {
            if let Some(page) = Page::ALL
                .into_iter()
                .skip(1)
                .find(|p| p.enabled(f) && (!p.annual() || !b.years.is_empty()))
            {
                b.page = page;
                if page.annual() {
                    b.all = false;
                    b.rebuild(app);
                }
            }
        }
        b
    }
    pub fn refresh(&mut self, app: &Gallery) {
        let f = app.opts.display.features;
        if !self.page.enabled(f) {
            if let Some(page) = Page::ALL.into_iter().find(|p| p.enabled(f)) {
                self.page = page;
                self.all = !page.annual();
            }
        }
        self.days.clear();
        self.unknown = 0;
        for &i in &app.order {
            if let Some(d) = date(&app.items[i]) {
                self.days.entry(d).or_default().push(i);
            } else {
                self.unknown += 1;
            }
        }
        self.years = self.days.keys().rev().map(|d| d.year()).collect();
        self.years.dedup();
        if !self.years.contains(&self.year) {
            self.year = self.years.first().copied().unwrap_or(0);
            self.month = 0;
        }
        for ids in self.days.values_mut() {
            ids.sort_by_key(|&i| &app.items[i].time);
        }
        self.rebuild(app);
    }
    fn rebuild(&mut self, app: &Gallery) {
        self.language = i18n::english();
        self.months.clear();
        for (d, ids) in &self.days {
            if d.year() == self.year {
                self.months.entry(d.month()).or_default().extend(ids);
            }
        }
        if !self.months.contains_key(&self.month) {
            self.month = self.months.keys().next_back().copied().unwrap_or(1);
        }
        self.highlights.clear();
        if app.opts.display.features.memories {
            self.highlights.extend(
                self.months
                    .values()
                    .filter_map(|ids| ids.iter().copied().max_by_key(|&i| preference(app, i))),
            );
        }
        let annual;
        let scope = if self.all {
            &app.order
        } else {
            annual = self.months.values().flatten().copied().collect();
            &annual
        };
        self.modified = scope
            .iter()
            .filter(|&&i| app.items[i].source == "修改" && date(&app.items[i]).is_some())
            .count();
        self.samples = scope
            .iter()
            .filter(|&&i| app.items[i].source == "示例")
            .count();
        if app.opts.display.features.map {
            self.atlas.rebuild(app, scope);
        } else {
            self.atlas = Default::default();
        }
        self.stats.invalidate();
    }
    pub fn show(&mut self, ctx: &Context, app: &mut Gallery) -> bool {
        let t = app.opts.theme;
        let size = (ctx.screen_rect().size() - vec2(68., 68.)).min(vec2(1136., 760.));
        let mut out = None;
        let mut close = false;
        let modal = Modal::new(Id::new("explore"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(t.panel())
                    .inner_margin(20)
                    .corner_radius(18),
            )
            .show(ctx, |ui| {
                ui.set_min_size(size);
                let rect = Rect::from_min_size(ui.min_rect().min, size);
                let left = rect.left();
                let y = rect.top() + 17.;
                let old = (self.year, self.all);
                let p = ui.painter().clone();
                let slot = ((size.x - 182.) / 4.).min(138.);
                for (j, (page, sym, label)) in [
                    (Page::Map, Icon::Pin, tr("地图相册", "Map")),
                    (Page::Calendar, Icon::Calendar, tr("日历视图", "Calendar")),
                    (Page::Memories, Icon::Memories, tr("年度回忆", "Yearbook")),
                    (Page::Statistics, Icon::Chart, tr("摄影统计", "Statistics")),
                ]
                .into_iter()
                .filter(|(page, _, _)| page.enabled(app.opts.display.features))
                .enumerate()
                {
                    let r = center(pos2(left + slot * (j as f32 + 0.5), y), slot - 5., 34.);
                    let res = button(ui, r, ("page", j));
                    if res.clicked() && self.page != page {
                        self.page = page;
                        if matches!(page, Page::Calendar | Page::Memories) {
                            self.all = false;
                        }
                    }
                    let active = self.page == page;
                    if active || res.hovered() {
                        p.rect_filled(
                            r,
                            9,
                            if active {
                                settings::tint(t)
                            } else {
                                t.surface()
                            },
                        );
                    }
                    let c = if active { t.accent() } else { t.fg() };
                    let galley = p.layout_no_wrap(label.into(), ui::title_font(14.), c);
                    let x = r.center().x - (galley.size().x + 25.) / 2.;
                    draw(&p, center(pos2(x + 9., y), 18., 18.), sym, c);
                    p.galley(pos2(x + 25., y - galley.size().y / 2.), galley, c);
                }
                let scope = center(pos2(rect.right() - 105., y), 108., 32.);
                if !self.years.is_empty() {
                    let mut child = ui.new_child(UiBuilder::new().max_rect(scope));
                    child.spacing_mut().interact_size.y = 31.;
                    ComboBox::from_id_salt("explore-year")
                        .width(108.)
                        .selected_text(if self.all {
                            tr("全部年份", "All years").to_owned()
                        } else {
                            self.year.to_string()
                        })
                        .show_ui(&mut child, |ui| {
                            if matches!(self.page, Page::Map | Page::Statistics)
                                && ui
                                    .selectable_label(self.all, tr("全部年份", "All years"))
                                    .clicked()
                            {
                                self.all = true;
                            }
                            for &yr in &self.years {
                                if ui
                                    .selectable_label(!self.all && yr == self.year, yr.to_string())
                                    .clicked()
                                {
                                    self.year = yr;
                                    self.all = false;
                                }
                            }
                        });
                }
                if self.years.is_empty() && matches!(self.page, Page::Map | Page::Statistics) {
                    self.all = true;
                }
                if old != (self.year, self.all) || self.language != i18n::english() {
                    self.rebuild(app);
                }
                close = icon(
                    ui,
                    center(pos2(rect.right() - 16., y), 32., 32.),
                    Icon::Close,
                    tr("关闭", "Close"),
                    t,
                );
                p.hline(rect.x_range(), y + 33., Stroke::new(1_f32, t.rule()));
                let body = Rect::from_min_max(rect.min + vec2(0., 64.), rect.max - vec2(0., 32.));
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("explore", self.page as u8, self.year, self.all))
                        .max_rect(body),
                );
                child.set_clip_rect(body);
                if app.order.is_empty() {
                    empty(
                        &child,
                        body,
                        t,
                        tr("当前列表没有照片", "No photos in the current view"),
                    );
                } else if self.years.is_empty()
                    && matches!(self.page, Page::Calendar | Page::Memories)
                {
                    empty(
                        &child,
                        body,
                        t,
                        tr("没有可用的照片日期", "No dated photos in this view"),
                    );
                } else {
                    out = match self.page {
                        Page::Map => self.atlas.show(&mut child, body, app),
                        Page::Calendar => self.calendar(&mut child, body, app),
                        Page::Memories => self.yearbook(&mut child, body, app),
                        Page::Statistics => {
                            if self.stats.needs_data() {
                                if self.all {
                                    self.stats.rebuild(app, &app.order);
                                } else {
                                    let ids =
                                        self.months.values().flatten().copied().collect::<Vec<_>>();
                                    self.stats.rebuild(app, &ids);
                                }
                            }
                            self.stats.show(&mut child, body, app)
                        }
                    };
                }
                let n = self.modified;
                let mut notes = vec![];
                if self.samples > 0 {
                    notes.push(
                        tr(
                            "示例日期及地点仅作演示",
                            "Sample dates and places are illustrative",
                        )
                        .to_owned(),
                    );
                }
                if n > 0 {
                    notes.push(fmt_tr!(
                        "{n} 张采用修改时间",
                        "{n} dated by file modification"
                    ));
                }
                if self.unknown > 0 {
                    notes.push(fmt_tr!(
                        "列表中 {} 张无日期",
                        "{} undated in list",
                        self.unknown
                    ));
                }
                if notes.is_empty() {
                    notes.push(tr("按照片拍摄时间整理", "Grouped by capture time").into());
                }
                chrome::single_line(
                    &p,
                    rect.left_bottom() - vec2(0., 8.),
                    size.x - 92.,
                    &notes.join("   ·   "),
                    FontId::proportional(12.),
                    t.muted(),
                );
                p.text(
                    rect.right_bottom() - vec2(0., 8.),
                    Align2::RIGHT_CENTER,
                    "Esc",
                    FontId::proportional(12.),
                    t.muted(),
                );
            });
        if let Some(open) = out {
            app.dialog = None;
            app.details = false;
            app.order = open.ids;
            app.view(app.order[0]);
            app.play = open.play;
            ctx.request_repaint();
            return true;
        }
        if close || modal.should_close() {
            app.dialog = None;
            ctx.request_repaint();
            return false;
        }
        true
    }

    fn calendar(&mut self, ui: &mut Ui, r: Rect, app: &mut Gallery) -> Option<Open> {
        let t = app.opts.theme;
        let p = ui.painter();
        let y = r.top() + 17.;
        let slot = (r.width() - 50.) / 12.;
        for m in 1..=12 {
            let box_r = center(pos2(r.left() + slot * (m as f32 - 0.5), y), slot - 5., 32.);
            let n = self.months.get(&m).map_or(0, Vec::len);
            let res =
                button(ui, box_r, ("month", m)).on_hover_text(format!("{} · {n}", month_name(m)));
            if res.clicked() {
                self.month = m;
            }
            let active = m == self.month;
            if active || res.hovered() {
                p.rect_filled(box_r, 8, if active { t.accent() } else { t.surface() });
            }
            p.text(
                box_r.center(),
                Align2::CENTER_CENTER,
                if i18n::english() {
                    month_name(m)[..3].into()
                } else {
                    format!("{m}月")
                },
                ui::title_font(13.),
                if active {
                    t.panel()
                } else if n > 0 {
                    t.fg()
                } else {
                    t.muted().gamma_multiply(0.65)
                },
            );
        }
        if let Some(ids) = self.months.get(&self.month) {
            if icon(
                ui,
                center(pos2(r.right() - 16., y), 32., 32.),
                Icon::Play,
                tr("播放本月", "Play month"),
                t,
            ) {
                return Some(Open {
                    ids: ids.clone(),
                    play: true,
                });
            }
        }
        let day = NaiveDate::from_ymd_opt(self.year, self.month, 1)?;
        let offset = day.weekday().num_days_from_monday() as usize;
        let count = (28..=31).rev().find(|&d| day.with_day(d).is_some())? as usize;
        let rows = (offset + count).div_ceil(7);
        let w = r.width() / 7.;
        let h = (r.height() - 63.) / rows as f32;
        for (i, label) in (if i18n::english() {
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        } else {
            ["周一", "周二", "周三", "周四", "周五", "周六", "周日"]
        })
        .iter()
        .enumerate()
        {
            p.text(
                pos2(r.left() + (i as f32 + 0.5) * w, y + 32.),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.),
                if i >= 5 { t.accent() } else { t.muted() },
            );
        }
        for d in 1..=count {
            let k = d + offset - 1;
            let box_r = Rect::from_min_size(
                r.min + vec2(w * (k % 7) as f32, 63. + h * (k / 7) as f32),
                vec2(w, h),
            )
            .shrink(2.);
            let date = day.with_day(d as u32)?;
            if let Some(ids) = self.days.get(&date) {
                let resp = button(ui, box_r, ("day", d)).on_hover_text(format!(
                    "{}  ·  {}",
                    date,
                    ids.len()
                ));
                picture(ui, app, ids[0], box_r, 7);
                let chip = Rect::from_min_size(box_r.min + vec2(4., 4.), vec2(26., 21.));
                p.rect_filled(chip, 5, Color32::from_black_alpha(165));
                p.text(
                    chip.center(),
                    Align2::CENTER_CENTER,
                    d,
                    ui::title_font(13.),
                    Color32::WHITE,
                );
                if ids.len() > 1 {
                    let label = ids.len().to_string();
                    let g = p.layout_no_wrap(label, ui::title_font(12.), Color32::WHITE);
                    let at = box_r.max - g.size() - vec2(10., 7.);
                    p.rect_filled(
                        Rect::from_min_size(at, g.size()).expand2(vec2(5., 2.)),
                        5,
                        Color32::from_black_alpha(185),
                    );
                    p.galley(at, g, Color32::WHITE);
                }
                if resp.hovered() {
                    p.rect_stroke(box_r, 7, Stroke::new(2_f32, t.accent()), StrokeKind::Inside);
                }
                if resp.clicked() {
                    return open(ids);
                }
            } else {
                p.rect_filled(box_r, 7, t.surface());
                text(p, box_r.min + vec2(10., 15.), d, 13., t.muted());
            }
        }
        None
    }
    fn yearbook(&self, ui: &mut Ui, r: Rect, app: &mut Gallery) -> Option<Open> {
        let t = app.opts.theme;
        let &hero = self
            .highlights
            .iter()
            .max_by_key(|&&id| preference(app, id))?;
        let n: usize = self.months.values().map(Vec::len).sum();
        let count = self.months.len();
        let left = Rect::from_min_size(r.min, vec2(r.width() * 0.397, r.height()));
        picture(ui, app, hero, left, 12);
        let p = ui.painter().clone();
        shade(&p, left.shrink(1.));
        let white = Color32::WHITE;
        let base = left.left_bottom() + vec2(20., -134.);
        heading(&p, base, format!("{}", self.year), 44., white);
        heading(
            &p,
            base + vec2(0., 42.),
            fmt_tr!(
                "{count} 个月   ·   {n} 张照片",
                "{count} months   ·   {n} photos"
            ),
            15.,
            white,
        );
        let play = Rect::from_min_size(left.left_bottom() + vec2(20., -61.), vec2(162., 38.));
        let res = button(ui, play, "play-picks").on_hover_text(tr(
            "每月选一张代表照片，按时间播放",
            "One highlight per month in chronological order",
        ));
        p.rect_filled(
            play,
            19,
            if res.hovered() {
                Color32::from_gray(222)
            } else {
                white
            },
        );
        draw(
            &p,
            center(play.left_center() + vec2(22., 0.), 17., 17.),
            Icon::Play,
            Color32::BLACK,
        );
        heading(
            &p,
            play.left_center() + vec2(40., 0.),
            tr("播放年度回忆", "Play highlights"),
            14.,
            Color32::BLACK,
        );
        if res.clicked() {
            return Some(Open {
                ids: self.highlights.clone(),
                play: true,
            });
        }
        let area = Rect::from_min_max(left.right_top() + vec2(18., 0.), r.max);
        heading(
            &p,
            area.min + vec2(0., 15.),
            tr("每月印象", "Month by month"),
            18.,
            t.fg(),
        );
        let all = center(area.right_top() + vec2(-53., 16.), 106., 31.);
        p.rect_filled(all, 8, settings::tint(t));
        p.text(
            all.center(),
            Align2::CENTER_CENTER,
            tr("查看全年", "View all"),
            ui::title_font(13.),
            t.accent(),
        );
        if button(ui, all, "all-year").clicked() {
            return open(&self.months.values().flatten().copied().collect::<Vec<_>>());
        }
        let area = Rect::from_min_max(area.min + vec2(0., 44.), area.max);
        let cols = if area.width() > 510. { 3 } else { 2 };
        let card_w = (area.width() - 12. * (cols - 1) as f32 - 14.) / cols as f32;
        let card_h = (card_w * 0.66).min(160.);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        let mut out = None;
        ScrollArea::vertical()
            .id_salt("months")
            .max_height(area.height())
            .show(&mut child, |ui| {
                for (row, group) in self
                    .months
                    .iter()
                    .zip(self.highlights.iter())
                    .collect::<Vec<_>>()
                    .chunks(cols)
                    .enumerate()
                {
                    let (slot, _) = ui.allocate_exact_size(
                        vec2(area.width() - 14., card_h + 31.),
                        Sense::hover(),
                    );
                    if !ui.is_rect_visible(slot) {
                        continue;
                    }
                    for (col, &((&month, ids), &cover)) in group.iter().enumerate() {
                        let photo = Rect::from_min_size(
                            slot.min + vec2((card_w + 12.) * col as f32, 0.),
                            vec2(card_w, card_h),
                        );
                        picture(ui, app, cover, photo, 9);
                        let res = button(ui, photo, ("cover", row, col))
                            .on_hover_text(app.items[cover].location());
                        if res.clicked() {
                            out = open(ids);
                        }
                        heading(
                            ui.painter(),
                            photo.left_bottom() + vec2(1., 15.),
                            month_name(month),
                            14.,
                            if res.hovered() { t.accent() } else { t.fg() },
                        );
                        ui.painter().text(
                            photo.right_bottom() + vec2(0., 15.),
                            Align2::RIGHT_CENTER,
                            ids.len(),
                            FontId::proportional(12.),
                            t.muted(),
                        );
                    }
                }
            });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Directory;
    pub(super) fn fixture() -> (Directory, Context, Gallery) {
        let dir = Directory::new();
        for n in 0..5 {
            image::DynamicImage::new_rgb8(80 + n, 60)
                .save(dir.0.join(format!("{n}.png")))
                .unwrap();
        }
        let ctx = Context::default();
        ui::style(&ctx);
        let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
        app.items = app.loading.take().unwrap().iter().flatten().collect();
        for (id, (it, time)) in app
            .items
            .iter_mut()
            .zip([
                "2024.02.29   10:45",
                "2024.02.29   08:12",
                "2024.01.13   20:07",
                "2023.12.31   23:30",
                "",
            ])
            .enumerate()
        {
            it.time = time.into();
            it.w = 500 - id as u32;
            it.coords = match id {
                0 | 1 => Some((39.9, 116.4)),
                3 => Some((91., 120.)),
                4 => Some((0., f64::NAN)),
                _ => None,
            };
            if id < 2 {
                it.camera = "Test camera".into();
                it.exposure = vec![
                    (exif::Tag::LensModel, "Prime".into()),
                    (exif::Tag::PhotographicSensitivity, "200".into()),
                ];
            }
        }
        app.opts.display.features = display::Features {
            map: true,
            calendar: true,
            memories: true,
            statistics: true,
            ..Default::default()
        };
        app.filter();
        (dir, ctx, app)
    }
    #[test]
    fn upgrades_and_all_explore_switch_combinations() {
        let (_dir, ctx, mut app) = fixture();
        let old: display::Features = serde_json::from_str(
            r#"{"favorites":true,"albums":true,"ratings":false,"similar":true}"#,
        )
        .unwrap();
        assert!(old.favorites && old.albums && old.similar && !old.allows(Cmd::Explore));
        for mask in 0u8..16 {
            let f = display::Features {
                map: mask & 1 != 0,
                calendar: mask & 2 != 0,
                memories: mask & 4 != 0,
                statistics: mask & 8 != 0,
                ..old
            };
            app.opts.display.features = f;
            app.explorer = None;
            app.dialog = None;
            app.action(&ctx, Cmd::Explore).unwrap();
            assert_eq!(app.dialog == Some(Cmd::Explore), mask != 0);
            assert_eq!(app.explorer.is_some(), mask != 0);
            if let Some(browser) = app.explorer.as_ref() {
                assert!(browser.page.enabled(f));
                assert!(browser.page == Page::ALL[mask.trailing_zeros() as usize]);
                assert_eq!(browser.atlas.located() > 0, f.map);
                assert_eq!(!browser.highlights.is_empty(), f.memories);
                assert_eq!(browser.all, !browser.page.annual());
            }
        }
        app.opts.display.features = display::Features {
            calendar: true,
            ..old
        };
        app.features_changed(&ctx);
        assert!(app.explorer.as_ref().unwrap().page == Page::Calendar);
        app.opts.display.features = old;
        app.features_changed(&ctx);
        assert!(app.dialog.is_none() && app.explorer.is_none());
    }
    #[test]
    fn dated_groups_respect_scope_and_feature_switches() {
        let (_dir, _ctx, mut app) = fixture();
        app.library
            .book
            .notes
            .entry(app.items[1].path.clone())
            .or_default()
            .stars = 5;
        let mut b = Browser::new(&app);
        assert_eq!(b.years, [2024, 2023]);
        assert_eq!(b.unknown, 1);
        assert_eq!(b.atlas.located(), 2);
        assert_eq!(b.month, 2);
        assert_eq!(b.months[&2], [1, 0]);
        assert_eq!(b.highlights, [2, 0]);
        app.opts.display.features.ratings = true;
        b.refresh(&app);
        assert_eq!(b.highlights, [2, 1]);
        b.year = 2023;
        b.all = false;
        b.rebuild(&app);
        assert_eq!(b.atlas.located(), 0);
        assert_eq!(b.highlights, [3]);
        app.order = vec![2, 4];
        let b = Browser::new(&app);
        assert!(b.page == Page::Calendar);
        assert_eq!(b.highlights, [2]);
        app.order = vec![4];
        let b = Browser::new(&app);
        assert!(b.years.is_empty() && b.highlights.is_empty());
    }
    #[test]
    fn click_through_and_return_at_minimum_size() {
        let (_dir, ctx, mut app) = fixture();
        let frame = |app: &mut Gallery, events| {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 510.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.dialogs(ctx),
            );
        };
        let click = |app: &mut Gallery, x, y| {
            for _ in 0..3 {
                frame(app, vec![]);
            }
            let pos = pos2(x, y);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        let back = |app: &mut Gallery| {
            app.action(&ctx, Cmd::Close).unwrap();
            assert!(app.current.is_none() && !app.play && app.dialog == Some(Cmd::Explore));
            assert_eq!(app.order.len(), 5);
        };
        app.action(&ctx, Cmd::Explore).unwrap();
        assert!(app.explorer.as_ref().unwrap().stats.needs_data());
        click(&mut app, 428., 218.);
        assert!(app.current.is_some() && app.order.len() == 2, "map cluster");
        back(&mut app);
        click(&mut app, 630., 178.);
        assert!(app.current.is_some() && app.order.len() == 2, "map");
        back(&mut app);
        click(&mut app, 220., 51.);
        assert!(app.explorer.as_ref().unwrap().page == Page::Calendar);
        click(&mut app, 380., 415.);
        assert_eq!(app.order, [1, 0], "leap day");
        back(&mut app);
        click(&mut app, 350., 51.);
        click(&mut app, 120., 400.);
        assert!(app.play);
        assert_eq!(app.order, [2, 0], "yearbook");
        back(&mut app);
        click(&mut app, 480., 51.);
        click(&mut app, 430., 245.);
        assert!(app.current.is_some() && app.order.len() == 2, "camera");
        back(&mut app);
        click(&mut app, 710., 51.);
        assert!(app.dialog.is_none() && app.explorer.is_none());
    }
}
