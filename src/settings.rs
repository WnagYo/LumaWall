//! Settings uses shared row and column geometry so both languages align at every scale.
use super::*;
use controls::{Icon, draw};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Page {
    #[default]
    General,
    Wall,
    Viewer,
    #[cfg(windows)]
    Types,
    Shortcuts,
    Screen,
    Cards,
    Tools,
    Storage,
    Features,
}

impl Page {
    fn menu(self) -> (Icon, &'static str) {
        match self {
            Self::Features => (Icon::Select, tr("功能开关", "Features")),
            Self::General => (Icon::Edit, tr("通用设置", "General")),
            Self::Wall => (Icon::Grid, tr("照片墙", "Gallery")),
            Self::Viewer => (Icon::Image, tr("看图与播放", "Viewer")),
            #[cfg(windows)]
            Self::Types => (Icon::Folder, tr("文件关联", "File types")),
            Self::Cards => (Icon::Layers, tr("照片墙样式", "Gallery style")),
            Self::Tools => (Icon::Adjust, tr("单图工具", "Viewer tools")),
            Self::Storage => (Icon::Save, tr("缓存管理", "Storage")),
            Self::Screen => (Icon::Monitor, tr("显示与性能", "Display")),
            Self::Shortcuts => (Icon::Info, tr("快捷键", "Shortcuts")),
        }
    }
}

fn centered(c: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(c, vec2(w, h))
}
fn click(ui: &Ui, r: Rect, key: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn text(p: &Painter, at: Pos2, label: &str, size: f32, color: Color32) {
    p.text(
        at,
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(size),
        color,
    );
}
fn heading(p: &Painter, at: Pos2, label: &str, size: f32, color: Color32) {
    p.text(at, Align2::LEFT_CENTER, label, ui::title_font(size), color);
}
pub(crate) fn tint(t: Theme) -> Color32 {
    match t {
        Theme::Paper => Color32::from_rgb(224, 239, 235),
        Theme::Dark => Color32::from_rgb(65, 52, 42),
        Theme::Edge => Color32::from_rgb(38, 50, 68),
    }
}

struct LayoutBox {
    t: Theme,
    body: Rect,
    stroke: Color32,
    quiet: Color32,
}
impl LayoutBox {
    fn at(&self, y: f32) -> Pos2 {
        self.body.left_top() + vec2(0., y)
    }
    fn end(&self, y: f32) -> Pos2 {
        self.body.right_top() + vec2(0., y)
    }
    fn rule(&self, ui: &Ui, y: f32) {
        ui.painter().hline(
            self.body.x_range(),
            self.at(y).y,
            Stroke::new(1_f32, self.stroke),
        );
    }
    fn row(&self, ui: &Ui, y: f32, label: &str, detail: &str) {
        if detail.is_empty() {
            text(ui.painter(), self.at(y), label, 14., self.t.fg());
        } else {
            text(ui.painter(), self.at(y - 10.), label, 14., self.t.fg());
            text(ui.painter(), self.at(y + 12.), detail, 12., self.t.muted());
        }
    }
    fn toggle(&self, ui: &Ui, y: f32, label: &str, detail: &str, on: &mut bool) {
        self.row(ui, y, label, detail);
        let area = Rect::from_min_max(self.at(y - 23.), self.end(y + 23.));
        let r = centered(self.end(y) - vec2(18., 0.), 36., 20.);
        let response = click(ui, area, ("switch", y.to_bits()));
        if response.clicked() {
            *on = !*on;
        }
        response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *on, label));
        let pos = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
        let p = ui.painter();
        let fill = if *on {
            self.t.accent()
        } else if self.t == Theme::Paper {
            Color32::from_gray(191)
        } else {
            Color32::from_gray(88)
        };
        p.rect_filled(r, 10, fill);
        p.circle_filled(
            r.left_center() + vec2(10. + 16. * pos, 0.),
            7.,
            if *on { self.t.panel() } else { Color32::WHITE },
        );
        if response.has_focus() {
            p.rect_stroke(
                r.expand(2.),
                12,
                Stroke::new(1_f32, self.t.accent()),
                StrokeKind::Outside,
            );
        }
    }
    fn tabs<T: Copy + PartialEq>(&self, ui: &Ui, y: f32, value: &mut T, options: &[(T, &str)]) {
        let w = if options.len() == 3 { 250. } else { 194. };
        let r = centered(self.end(y) - vec2(w / 2., 0.), w, 34.);
        let p = ui.painter();
        p.rect_filled(r, 9, self.quiet);
        let slot = (w - 6.) / options.len() as f32;
        for (i, &(choice, label)) in options.iter().enumerate() {
            let cell = Rect::from_min_size(r.min + vec2(3. + slot * i as f32, 3.), vec2(slot, 28.));
            let response = click(ui, cell, ("tab", y.to_bits(), i));
            if response.clicked() {
                *value = choice;
            }
            let selected = *value == choice;
            response.widget_info(|| {
                WidgetInfo::selected(WidgetType::RadioButton, true, selected, label)
            });
            if selected || response.has_focus() {
                p.rect_filled(
                    cell,
                    7,
                    if self.t == Theme::Paper {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(66)
                    },
                );
                p.rect_stroke(cell, 7, Stroke::new(1_f32, self.stroke), StrokeKind::Inside);
            }
            p.text(
                cell.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.),
                if selected || response.hovered() {
                    self.t.fg()
                } else {
                    self.t.muted()
                },
            );
        }
    }
    fn language(&self, ui: &Ui, y: f32, opts: &mut Options) {
        self.row(ui, y, "语言 / Language", "");
        self.tabs(
            ui,
            y,
            &mut opts.language,
            &[
                (Language::System, tr("跟随系统", "System")),
                (Language::Chinese, "简体中文"),
                (Language::English, "English"),
            ],
        );
    }
    fn slider<T: emath::Numeric + std::fmt::Display>(
        &self,
        ui: &mut Ui,
        y: f32,
        val: &mut T,
        range: std::ops::RangeInclusive<T>,
        suffix: &str,
    ) {
        let rect = centered(self.end(y) - vec2(157., 0.), 160., 30.);
        let readout = centered(self.end(y) - vec2(32., 0.), 64., 30.);
        let mut slot = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        slot.spacing_mut().slider_width = rect.width();
        slot.visuals_mut().selection.bg_fill = self.t.accent();
        slot.add(
            Slider::new(val, range.clone())
                .show_value(false)
                .trailing_fill(true)
                .fixed_decimals(0),
        );
        let mut field = ui.new_child(
            UiBuilder::new()
                .max_rect(readout)
                .layout(Layout::centered_and_justified(Direction::LeftToRight)),
        );
        field.add(
            DragValue::new(val)
                .range(range)
                .fixed_decimals(0)
                .suffix(suffix),
        );
    }
    fn general(&self, ui: &Ui, opts: &mut Options, sheet: Option<&TextureHandle>) {
        let p = ui.painter();
        text(
            p,
            self.at(92.),
            tr("外观主题", "Appearance"),
            14.,
            self.t.fg(),
        );
        let gap = 14.;
        let w = (self.body.width() - 2. * gap) / 3.;
        for (i, t) in Theme::ALL.into_iter().enumerate() {
            let tile = Rect::from_min_size(
                self.at(114.) + vec2(i as f32 * (w + gap), 0.),
                vec2(w, 115.),
            );
            let res = click(ui, tile, ("style", i));
            if res.clicked() {
                opts.theme = t;
            }
            let selected = opts.theme == t;
            res.widget_info(|| {
                WidgetInfo::selected(WidgetType::RadioButton, true, selected, t.label())
            });
            let art = Rect::from_min_size(tile.min, vec2(w, 82.));
            p.rect_filled(art, 9, t.surface());
            let b = art.shrink(if t == Theme::Edge { 4. } else { 8. });
            let offset = if t == Theme::Edge { 0. } else { 12. };
            if offset > 0. {
                for dot in 0..3 {
                    p.circle_filled(
                        b.min + vec2(2. + dot as f32 * 6., 2.),
                        1.7,
                        t.muted().gamma_multiply(0.7),
                    );
                }
                p.rect_filled(
                    Rect::from_min_size(b.right_top() - vec2(20., 0.), vec2(20., 5.)),
                    2,
                    t.accent(),
                );
            }
            let gap = match t {
                Theme::Paper => 5.,
                Theme::Dark => 3.,
                Theme::Edge => 1.5,
            };
            let col = (b.width() - gap * 2.) / 3.;
            let h = b.height() - offset;
            for (id, x, y, cw, ch) in [
                (0, 0., 0., col, h),
                (1, col + gap, 0., col, h * 0.62),
                (5, col + gap, h * 0.62 + gap, col, h * 0.38 - gap),
                (3, 2. * (col + gap), 0., col, h),
            ] {
                let r = Rect::from_min_size(b.min + vec2(x, y + offset), vec2(cw, ch));
                if let Some(sheet) = sheet {
                    sample(p, sheet, r, id, if t == Theme::Edge { 1 } else { 3 });
                }
            }
            p.rect_stroke(art, 9, Stroke::new(1_f32, self.stroke), StrokeKind::Inside);
            if selected || res.hovered() || res.has_focus() {
                p.rect_stroke(
                    art.expand(3.),
                    12,
                    Stroke::new(
                        if selected { 2_f32 } else { 1_f32 },
                        if selected {
                            self.t.accent()
                        } else {
                            self.t.muted()
                        },
                    ),
                    StrokeKind::Inside,
                );
            }
            let c = tile.left_bottom() + vec2(8., -11.);
            if selected {
                p.circle_filled(c, 7.5, self.t.accent());
                draw(p, centered(c, 14., 14.), Icon::Check, self.t.panel());
            } else {
                p.circle_stroke(c, 6.5, Stroke::new(1_f32, self.t.muted()));
            }
            text(
                p,
                c + vec2(15., 0.),
                t.label(),
                13.,
                if selected {
                    self.t.accent()
                } else {
                    self.t.muted()
                },
            );
        }
        self.rule(ui, 248.);
        self.language(ui, 282., opts);
        self.rule(ui, 316.);
        self.toggle(
            ui,
            354.,
            tr("启动时打开上次的文件夹", "Reopen the last folder"),
            tr(
                "关闭后，启动时显示示例画廊",
                "When off, LumaWall opens the sample gallery.",
            ),
            &mut opts.remember,
        );
    }
    fn screen(&self, ui: &mut Ui, app: &mut Gallery) {
        let d = &mut app.opts.display;
        self.row(ui, 91., tr("打开图片时", "Initial view"), "");
        let r = centered(self.end(91.) - vec2(78., 0.), 156., 34.);
        let modes = [
            (Scale::Fit, tr("适应窗口", "Fit window")),
            (Scale::Small, tr("小图不放大", "Shrink only")),
            (Scale::Actual, tr("原始大小", "Actual size")),
            (Scale::Width, tr("适应宽度", "Fit width")),
        ];
        let b = click(ui, r, "scale-policy");
        let painter = ui.painter().clone();
        let p = &painter;
        p.rect_filled(r, 8, self.quiet);
        text(
            p,
            r.left_center() + vec2(12., 0.),
            modes.iter().find(|m| m.0 == d.scale).unwrap().1,
            13.5,
            self.t.fg(),
        );
        draw(
            p,
            centered(r.right_center() - vec2(18., 0.), 16., 16.),
            Icon::Down,
            self.t.muted(),
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(r));
        controls::popup(&mut child, &b, |ui| {
            for (m, name) in modes {
                if ui.selectable_value(&mut d.scale, m, name).clicked() {
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        self.rule(ui, 123.);
        self.row(ui, 156., tr("双击图片", "Double-click"), "");
        self.tabs(
            ui,
            156.,
            &mut d.double_zoom,
            &[
                (false, tr("切换全屏", "Full screen")),
                (true, tr("原图 / 适应", "100% / fit")),
            ],
        );
        self.rule(ui, 189.);
        self.toggle(
            ui,
            221.,
            tr("平滑缩放", "Smooth zoom"),
            tr("以鼠标位置为中心缩放", "Zoom around the pointer."),
            &mut d.smooth,
        );
        self.rule(ui, 254.);
        self.toggle(
            ui,
            287.,
            tr("全屏隐藏鼠标", "Hide cursor in full screen"),
            tr(
                "静止 2 秒后隐藏，移动时恢复",
                "Hide after two seconds of inactivity.",
            ),
            &mut d.idle_cursor,
        );
        self.rule(ui, 320.);
        self.toggle(
            ui,
            351.,
            tr("缓存缩略图", "Cache thumbnails"),
            tr(
                "仅保存在本机，关闭后停止读写",
                "Store locally. Disable to stop reading and writing thumbnails.",
            ),
            &mut d.disk,
        );
        let link = Rect::from_min_size(self.end(377.) - vec2(172., 0.), vec2(172., 28.));
        ui.painter().text(
            link.right_center(),
            Align2::RIGHT_CENTER,
            tr("管理缓存与索引", "Manage storage"),
            FontId::proportional(13.),
            self.t.accent(),
        );
        if click(ui, link, "storage-link").clicked() {
            app.page = Page::Storage;
            app.storage.refresh(None, false);
        }
    }
    fn tools(&self, ui: &mut Ui, opts: &mut Options) {
        use display::{Backdrop, StripMode};
        let tools = &mut opts.display.tools;
        self.row(ui, 94., tr("底部胶片栏", "Filmstrip"), "");
        self.tabs(
            ui,
            94.,
            &mut tools.strip,
            &[
                (StripMode::Auto, tr("自动隐藏", "Auto")),
                (StripMode::Pinned, tr("常驻", "Pinned")),
                (StripMode::Off, tr("关闭", "Off")),
            ],
        );
        self.rule(ui, 127.);
        self.toggle(
            ui,
            161.,
            tr("大图导航器", "Zoom navigator"),
            tr(
                "放大后在右下角拖动小图定位",
                "Drag the miniature to pan when zoomed in.",
            ),
            &mut tools.map,
        );
        self.rule(ui, 195.);
        self.toggle(
            ui,
            230.,
            tr("智能预加载", "Smart preloading"),
            tr(
                "根据翻页方向与速度预读相邻图片",
                "Preload nearby photos based on browsing speed and direction.",
            ),
            &mut tools.prefetch,
        );
        self.rule(ui, 265.);
        self.row(ui, 291., tr("单图背景", "Viewer background"), "");
        let choices = [
            (Backdrop::Theme, tr("跟随主题", "Theme")),
            (Backdrop::Adaptive, tr("取自图片", "Adaptive")),
            (Backdrop::Checks, tr("棋盘格", "Checker")),
            (Backdrop::White, tr("白色", "White")),
            (Backdrop::Black, tr("黑色", "Black")),
            (Backdrop::Custom, tr("自定义", "Custom")),
        ];
        let slot = (self.body.width() + 8.) / 6.;
        for (k, (kind, name)) in choices.into_iter().enumerate() {
            let r = Rect::from_min_size(
                self.at(316.) + vec2(slot * k as f32, 0.),
                vec2(slot - 8., 38.),
            );
            let b = click(ui, r, ("background", k));
            if b.clicked() {
                tools.background = kind
            }
            let p = ui.painter();
            p.rect_filled(r, 7, self.quiet);
            match kind {
                Backdrop::Checks => crate::viewer_tools::checker(p, r.shrink(3.), 8.),
                Backdrop::Adaptive => {
                    for (i, c) in [
                        Color32::from_rgb(64, 80, 85),
                        Color32::from_rgb(92, 115, 117),
                        Color32::from_rgb(147, 166, 160),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let mut tile = r.shrink(3.);
                        let w = tile.width() / 3.;
                        tile.min.x += i as f32 * w;
                        tile.max.x = tile.min.x + w;
                        p.rect_filled(tile, 2, c);
                    }
                }
                other => {
                    p.rect_filled(
                        r.shrink(3.),
                        5,
                        crate::viewer_tools::solid(other, self.t, tools.custom, None),
                    );
                }
            }
            let selected = tools.background == kind;
            p.rect_stroke(
                r,
                7,
                Stroke::new(
                    if selected { 2_f32 } else { 1_f32 },
                    if selected || b.hovered() {
                        self.t.accent()
                    } else {
                        self.stroke
                    },
                ),
                StrokeKind::Inside,
            );
            p.text(
                r.center_bottom() + vec2(0., 13.),
                Align2::CENTER_CENTER,
                name,
                FontId::proportional(12.5),
                if selected {
                    self.t.accent()
                } else {
                    self.t.muted()
                },
            );
        }
        if tools.background == Backdrop::Custom {
            let r = centered(self.end(399.) - vec2(22., 0.), 44., 24.);
            let mut child = ui.new_child(UiBuilder::new().max_rect(r));
            child.spacing_mut().interact_size = r.size();
            child.color_edit_button_srgb(&mut tools.custom);
            text(
                ui.painter(),
                self.at(399.),
                tr("选择自定义背景色", "Choose custom color"),
                12.,
                self.t.muted(),
            );
        }
    }
    fn storage(&self, ui: &mut Ui, app: &mut Gallery) {
        let d = &mut app.opts.display;
        let cache = &mut app.storage;
        if cache.usage.is_none() && !cache.busy() && !cache.error {
            cache.refresh(None, false);
        }
        let stats = cache.usage.unwrap_or_default();
        let ram = storage::units(app.loader.usage());
        self.row(
            ui,
            99.,
            tr("图片内存预算", "Texture budget"),
            &fmt_tr!("已用 {ram}", "In use  {ram}"),
        );
        self.tabs(
            ui,
            99.,
            &mut d.tools.memory_mb,
            &[(128, "128 MB"), (256, "256 MB"), (512, "512 MB")],
        );
        self.rule(ui, 136.);
        self.row(
            ui,
            173.,
            tr("缩略图上限", "Thumbnail limit"),
            tr("磁盘空间", "On disk"),
        );
        let old = d.tools.disk_mb;
        self.tabs(
            ui,
            173.,
            &mut d.tools.disk_mb,
            &[(128, "128 MB"), (512, "512 MB"), (2048, "2 GB")],
        );
        if old != d.tools.disk_mb {
            cache.refresh(Some(d.tools.disk_bytes()), false);
        }
        self.rule(ui, 210.);
        self.toggle(
            ui,
            245.,
            tr("本地照片索引", "Local photo index"),
            tr(
                "缓存路径和拍摄信息，重开文件夹时复用",
                "Reuse file paths and metadata when reopening folders.",
            ),
            &mut d.index,
        );
        self.rule(ui, 280.);
        let disk = storage::units(stats.thumbnails);
        let sql = storage::units(stats.index);
        self.row(
            ui,
            310.,
            tr("缩略图", "Thumbnails"),
            &fmt_tr!("{} 张   ·   {disk}", "{} files   ·   {disk}", stats.files),
        );
        self.row(
            ui,
            370.,
            tr("照片索引", "Photo index"),
            &fmt_tr!("{} 条   ·   {sql}", "{} entries   ·   {sql}", stats.rows),
        );
        let busy = cache.busy() || app.loading.is_some();
        for (k, y) in [310., 370.].into_iter().enumerate() {
            let label = if k == 0 {
                tr("清理缩略图", "Clear thumbnails")
            } else {
                tr("清理索引", "Clear index")
            };
            let r = centered(self.end(y) - vec2(73., 0.), 146., 32.);
            let response = click(ui, r, ("purge", k));
            ui.painter().rect_filled(
                r,
                8,
                if response.hovered() && !busy {
                    tint(self.t)
                } else {
                    self.quiet
                },
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.),
                if busy {
                    self.t.muted()
                } else {
                    self.t.accent()
                },
            );
            if !busy && response.clicked() {
                cache.refresh((k == 0).then_some(0), k == 1);
            }
        }
        let status = if cache.error {
            tr(
                "缓存访问失败，点击重试",
                "Cache unavailable. Click to retry.",
            )
        } else if busy {
            tr("正在更新…", "Updating…")
        } else {
            tr("刷新用量", "Refresh usage")
        };
        let y = self.body.height() - 36.;
        let r = Rect::from_min_size(self.at(y - 12.), vec2(240., 24.));
        if !busy && click(ui, r, "update-usage").clicked() {
            cache.refresh(None, false)
        }
        text(ui.painter(), self.at(y), status, 13., self.t.accent());
    }
    fn features(&self, ui: &mut Ui, f: &mut display::Features, explore: &mut bool) {
        let tabs = Self {
            body: Rect::from_min_max(self.body.min, self.body.max - vec2(38., 0.)),
            ..*self
        };
        tabs.tabs(
            ui,
            39.,
            explore,
            &[
                (false, tr("照片管理", "Organize")),
                (true, tr("探索照片", "Explore")),
            ],
        );
        text(
            ui.painter(),
            self.at(78.),
            if *explore {
                tr(
                    "开启任意一项后，可从侧栏「探索」或按 Ctrl + J 进入。",
                    "Enable a view to open Explore from the sidebar or with Ctrl + J.",
                )
            } else {
                tr(
                    "关闭功能会隐藏入口和快捷键，保留已有数据。",
                    "Turning features off hides controls and shortcuts, keeping your data.",
                )
            },
            12.5,
            self.t.muted(),
        );
        let rows = if *explore {
            [
                (
                    Icon::Pin,
                    tr("地图相册", "Map"),
                    tr(
                        "在离线地图上按拍摄地点浏览照片",
                        "Browse geotagged photos on an offline map.",
                    ),
                    &mut f.map,
                ),
                (
                    Icon::Calendar,
                    tr("日历视图", "Calendar"),
                    tr(
                        "按日期查看照片，或播放整月照片",
                        "Open a day or play a month of photos.",
                    ),
                    &mut f.calendar,
                ),
                (
                    Icon::Memories,
                    tr("年度回忆", "Yearbook"),
                    tr(
                        "每月选取一张代表照片，按时间播放",
                        "Play a year of highlights, one photo per month.",
                    ),
                    &mut f.memories,
                ),
                (
                    Icon::Chart,
                    tr("摄影统计", "Statistics"),
                    tr(
                        "按相机、镜头、拍摄参数等查看照片分布",
                        "Explore cameras, lenses and exposure settings.",
                    ),
                    &mut f.statistics,
                ),
            ]
        } else {
            [
                (
                    Icon::Heart,
                    tr("我的收藏", "Favorites"),
                    tr(
                        "在照片墙和看图时收藏照片",
                        "Save favorites from the gallery or viewer.",
                    ),
                    &mut f.favorites,
                ),
                (
                    Icon::Album,
                    tr("我的相册", "Albums"),
                    tr(
                        "把不同文件夹中的照片整理到同一相册",
                        "Group photos across folders without copying files.",
                    ),
                    &mut f.albums,
                ),
                (
                    Icon::Similar,
                    tr("相似图片", "Similar photos"),
                    tr(
                        "在本机查找并对比相似照片",
                        "Find and compare similar photos locally.",
                    ),
                    &mut f.similar,
                ),
                (
                    Icon::Label,
                    tr("评分与标记", "Ratings and labels"),
                    tr(
                        "使用星级、颜色、精选和文字标签筛选照片",
                        "Rate, flag and tag photos, then filter by these labels.",
                    ),
                    &mut f.ratings,
                ),
            ]
        };
        for (i, (icon, label, hint, on)) in rows.into_iter().enumerate() {
            let y = 132. + i as f32 * 76.;
            if i != 0 {
                self.rule(ui, y - 38.);
            }
            let pos = self.at(y) + vec2(18., 0.);
            ui.painter().rect_filled(
                centered(pos, 36., 36.),
                10,
                if *on { tint(self.t) } else { self.quiet },
            );
            draw(
                ui.painter(),
                centered(pos, 20., 20.),
                icon,
                if *on { self.t.accent() } else { self.t.muted() },
            );
            let row = Self {
                body: Rect::from_min_max(self.body.min + vec2(50., 0.), self.body.max),
                ..*self
            };
            row.toggle(ui, y, label, hint, on);
        }
    }
    fn viewer(&self, ui: &mut Ui, opts: &mut Options) {
        self.row(
            ui,
            98.,
            tr("鼠标滚轮", "Mouse wheel"),
            tr("按住 Ctrl 滚动始终缩放图片", "Ctrl + wheel always zooms."),
        );
        self.tabs(
            ui,
            98.,
            &mut opts.wheel,
            &[
                (wheel::Action::Zoom, tr("缩放图片", "Zoom")),
                (wheel::Action::Navigate, tr("切换图片", "Browse")),
            ],
        );
        self.rule(ui, 126.);
        self.toggle(
            ui,
            154.,
            tr("自动隐藏工具栏", "Auto-hide toolbars"),
            tr(
                "鼠标移到图片窗口顶部或底部时显示对应工具栏",
                "Move to the top or bottom edge to show that toolbar.",
            ),
            &mut opts.auto_hide_bars,
        );
        self.rule(ui, 182.);
        self.toggle(
            ui,
            210.,
            tr("循环浏览", "Loop through photos"),
            tr(
                "浏览到最后一张时回到第一张",
                "Wrap to the first photo after the last one.",
            ),
            &mut opts.cycle,
        );
        self.rule(ui, 238.);
        self.toggle(
            ui,
            266.,
            tr("翻页保留缩放和位置", "Keep zoom and position"),
            tr(
                "手动缩放后，切换图片时保留倍率与相对位置",
                "Keep manual zoom and relative focus between photos.",
            ),
            &mut opts.display.keep_zoom,
        );
        self.rule(ui, 294.);
        self.row(
            ui,
            322.,
            tr("幻灯片间隔", "Slideshow interval"),
            tr("空格键开始或停止放映", "Press Space to start or stop."),
        );
        self.slider(ui, 322., &mut opts.delay, 1..=60, tr(" 秒", " s"));
        self.rule(ui, 350.);
        self.toggle(
            ui,
            378.,
            tr("自动播放动图", "Autoplay animations"),
            tr(
                "适用于 GIF、动态 WebP 和 APNG",
                "GIF, animated WebP and APNG",
            ),
            &mut opts.autoplay,
        );
    }
    fn card_style(&self, ui: &mut Ui, opts: &mut Options, sheet: Option<&TextureHandle>) {
        let mut custom = opts.cards.is_some();
        self.toggle(
            ui,
            96.,
            tr("自定义照片墙", "Customize gallery"),
            tr(
                "关闭后使用当前主题的默认样式",
                "Turn off to restore the theme defaults.",
            ),
            &mut custom,
        );
        let mut style = opts.cards.unwrap_or_else(|| cards::Cards::theme(self.t));
        let mut sliders = ui.new_child(UiBuilder::new().max_rect(self.body));
        if !custom {
            sliders.disable();
        }
        for (y, label, val, min, max) in [
            (162., tr("照片间距", "Spacing"), &mut style.gap, 0u8, 28u8),
            (
                216.,
                tr("圆角半径", "Corner radius"),
                &mut style.radius,
                0,
                22,
            ),
            (
                270.,
                tr("地点字号", "Location size"),
                &mut style.title,
                12,
                21,
            ),
        ] {
            self.rule(ui, y - 27.);
            self.row(&sliders, y, label, "");
            self.slider(&mut sliders, y, val, min..=max, " px");
        }
        opts.cards = custom.then_some(style);
        if let Some(sheet) = sheet {
            let gap = style.gap as f32;
            let w = (self.body.width() - gap * 2.) / 3.;
            let p = ui.painter();
            for (i, label) in [
                tr("喜马拉雅山", "Himalayas"),
                tr("太平洋", "Pacific"),
                tr("富士山", "Mount Fuji"),
            ]
            .iter()
            .enumerate()
            {
                let r = Rect::from_min_size(
                    self.at(307.) + vec2(i as f32 * (w + gap), 0.),
                    vec2(w, 94.),
                );
                sample(p, sheet, r, i, style.radius);
                p.rect_filled(r, style.radius, Color32::from_black_alpha(90));
                chrome::single_line(
                    p,
                    r.left_bottom() + vec2(12., -23.),
                    w - 24.,
                    label,
                    ui::title_font(style.title as f32),
                    WHITE,
                );
            }
        }
    }
    fn wall(&self, ui: &mut Ui, opts: &mut Options) {
        self.row(
            ui,
            102.,
            tr("照片墙列宽", "Column width"),
            tr(
                "按住 Ctrl 滚动可调整大小",
                "Ctrl + wheel resizes the gallery.",
            ),
        );
        self.slider(ui, 102., &mut opts.size, wall::MIN..=wall::MAX, " px");
        self.rule(ui, 136.);
        self.toggle(
            ui,
            170.,
            tr("显示地点和时间", "Show location and date"),
            tr(
                "没有拍摄时间的照片显示修改时间",
                "Missing capture dates use the modification time.",
            ),
            &mut opts.meta,
        );
        self.rule(ui, 204.);
        self.toggle(
            ui,
            238.,
            tr("包含子文件夹", "Include subfolders"),
            tr("重新扫描后生效", "Rescan to apply this setting."),
            &mut opts.recursive,
        );
        self.rule(ui, 272.);
        self.toggle(
            ui,
            306.,
            tr("记住浏览位置", "Remember position"),
            tr(
                "按文件夹记住位置，保留最近 12 个文件夹",
                "Remember a position in each of 12 recent folders.",
            ),
            &mut opts.history,
        );
        self.rule(ui, 340.);
        self.toggle(
            ui,
            374.,
            tr("自动刷新文件夹", "Refresh automatically"),
            tr(
                "检测新增、修改和删除，保留当前浏览位置",
                "Check for changes while keeping your place.",
            ),
            &mut opts.watch,
        );
    }
}
fn sample(p: &Painter, sheet: &TextureHandle, r: Rect, id: usize, radius: u8) {
    let aspect = sheet.aspect_ratio();
    let center = pos2((id % 4) as f32 / 4. + 0.125, (id / 4) as f32 / 3. + 1. / 6.);
    let w = 0.244_f32.min(0.32 * r.aspect_ratio() / aspect);
    let uv = centered(center, w, w * aspect / r.aspect_ratio());
    let mut shape = epaint::RectShape::filled(r, radius, Color32::WHITE);
    shape = shape.with_texture(sheet.id(), uv);
    p.add(shape);
}

impl LayoutBox {
    fn shortcuts(&self, ui: &Ui, keys: &bindings::Bindings) {
        let p = ui.painter();
        for (i, (name, key)) in [
            (tr("打开图片", "Open image"), "Ctrl + O"),
            (tr("上一张 / 下一张", "Previous / next"), "←   →"),
            (
                tr("缩放图片或照片墙", "Zoom photo or gallery"),
                tr("Ctrl + 滚轮", "Ctrl + wheel"),
            ),
            (tr("全屏", "Full screen"), "F11"),
            (tr("播放幻灯片", "Slideshow"), tr("空格", "Space")),
            (
                tr("图片信息侧栏", "Photo information"),
                keys.hint(Cmd::Info).unwrap(),
            ),
            (
                tr("常驻 / 自动隐藏胶片栏", "Pin / auto-hide filmstrip"),
                "F",
            ),
            (
                tr("双图对比", "Compare photos"),
                keys.hint(Cmd::Compare).unwrap(),
            ),
            (tr("查找重复图片", "Find duplicates"), "Ctrl + D"),
            (
                tr("窗口置顶", "Always on top"),
                keys.hint(Cmd::Top).unwrap(),
            ),
            (tr("重新扫描", "Rescan"), "F5"),
            (tr("返回", "Back"), "Esc"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 82. + i as f32 * 28.;
            text(p, self.at(y), name, 13.5, self.t.fg());
            let size = p
                .layout_no_wrap(key.into(), FontId::proportional(12.), self.t.fg())
                .size()
                .x
                + 20.;
            let cap = centered(self.end(y) - vec2(size / 2., 0.), size, 23.);
            p.rect_filled(cap, 6, self.quiet);
            p.text(
                cap.center(),
                Align2::CENTER_CENTER,
                key,
                FontId::proportional(12.),
                self.t.muted(),
            );
        }
    }

    #[cfg(windows)]
    fn file_types(&self, ui: &Ui, app: &mut Gallery) {
        let formats = &mut app.formats;
        self.row(
            ui,
            90.,
            tr("打开方式", "Open with LumaWall"),
            tr(
                "勾选格式后，映廊会出现在 Windows 的「打开方式」菜单中",
                "Choose which formats list LumaWall in the Windows Open with menu.",
            ),
        );
        self.rule(ui, 121.);
        let p = ui.painter();
        text(
            p,
            self.at(145.),
            &fmt_tr!(
                "已选择 {} 种格式",
                "{} file types selected",
                formats.extensions.len()
            ),
            14.,
            self.t.fg(),
        );
        for (key, dx, label) in [
            (0, 106., tr("全选", "Select all")),
            (1, 30., tr("清空", "Clear all")),
        ] {
            let r = centered(self.end(145.) - vec2(dx, 0.), 68., 27.);
            let res = click(ui, r, ("types", key));
            if res.hovered() {
                p.rect_filled(r, 6, self.quiet);
            }
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.),
                self.t.accent(),
            );
            if res.clicked() {
                formats.extensions.clear();
                if key == 0 {
                    formats
                        .extensions
                        .extend(catalog::FORMATS.iter().map(|e| e.to_string()));
                }
            }
        }
        let w = (self.body.width() - 40.) / 6.;
        for (i, &ext) in catalog::FORMATS.iter().enumerate() {
            let r = Rect::from_min_size(
                self.at(164. + (i / 6) as f32 * 32.) + vec2((i % 6) as f32 * (w + 8.), 0.),
                vec2(w, 27.),
            );
            let res = click(ui, r, ("ext", ext));
            if res.clicked() && !formats.extensions.remove(ext) {
                formats.extensions.insert(ext.to_owned());
            }
            let on = formats.extensions.contains(ext);
            res.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, ext));
            let c = if on { self.t.accent() } else { self.t.muted() };
            p.rect_filled(r, 7, if on { tint(self.t) } else { self.quiet });
            if res.hovered() || res.has_focus() {
                p.rect_stroke(r, 7, Stroke::new(1_f32, c), StrokeKind::Inside);
            }
            if on {
                draw(
                    p,
                    centered(r.left_center() + vec2(13., 0.), 14., 14.),
                    Icon::Check,
                    c,
                );
            }
            p.text(
                r.center() + vec2(if on { 7. } else { 0. }, 0.),
                Align2::CENTER_CENTER,
                ext.to_uppercase(),
                FontId::proportional(12.),
                c,
            );
        }
        self.rule(ui, 333.);
        if formats.extensions.is_empty() {
            formats.defaults = false;
            self.row(
                ui,
                368.,
                tr("设为默认图片浏览器", "Default photo viewer"),
                tr(
                    "请先选择至少一种图片格式",
                    "Select one or more file types first.",
                ),
            );
        } else {
            self.toggle(
                ui,
                368.,
                tr("设为默认图片浏览器", "Set as default photo viewer"),
                tr(
                    "保存后在 Windows 中确认，取消勾选不改变已有默认应用",
                    "Confirm in Windows. Unchecking keeps your existing defaults.",
                ),
                &mut formats.defaults,
            );
        }
    }
}

impl Gallery {
    pub fn settings(&mut self, ctx: &Context) {
        use Page::*;
        let theme = self.opts.theme;
        let light = theme == Theme::Paper;
        let size = vec2(
            (ctx.screen_rect().width() - 32.).min(758.),
            (ctx.screen_rect().height() - 30.).min(490.),
        );
        let mut close = false;
        let mut rescan = false;

        let mut frame = Frame::NONE.corner_radius(17).fill(theme.panel());
        frame.shadow = epaint::Shadow {
            offset: [0, 14],
            blur: 44,
            spread: 0,
            color: Color32::from_black_alpha(70),
        };
        let modal = Modal::new(Id::new("preferences"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(if light { 78 } else { 132 }))
            .show(ctx, |ui| {
                ui.set_min_size(size);
                let r = Rect::from_min_size(ui.min_rect().min, size);
                let sidebar = Rect::from_min_size(r.min, vec2(176., size.y));
                let body =
                    Rect::from_min_max(sidebar.right_top() + vec2(32., 0.), r.max - vec2(32., 0.));
                let lay = LayoutBox {
                    t: theme,
                    body,
                    stroke: theme.rule(),
                    quiet: if light {
                        Color32::from_rgb(241, 243, 245)
                    } else {
                        Color32::from_black_alpha(60)
                    },
                };
                let p = ui.painter().clone();
                let bg = if light {
                    Color32::from_rgb(246, 247, 248)
                } else {
                    theme.surface()
                };
                p.rect_filled(
                    sidebar,
                    CornerRadius {
                        nw: 17,
                        sw: 17,
                        ne: 0,
                        se: 0,
                    },
                    bg,
                );
                p.vline(
                    sidebar.right(),
                    sidebar.y_range(),
                    Stroke::new(1_f32, lay.stroke),
                );
                let origin = sidebar.min;
                ui::mark(&p, origin + vec2(34., 39.), 0.85);
                heading(
                    &p,
                    origin + vec2(55., 39.),
                    tr("映廊", "LumaWall"),
                    17.,
                    theme.fg(),
                );
                for (i, page) in [
                    General,
                    Wall,
                    Viewer,
                    #[cfg(windows)]
                    Types,
                    Screen,
                    Tools,
                    Storage,
                    Cards,
                    Features,
                    Shortcuts,
                ]
                .into_iter()
                .enumerate()
                {
                    let row = Rect::from_min_size(
                        origin + vec2(12., 75. + 36. * i as f32),
                        vec2(152., 33.),
                    );
                    let (symbol, label) = page.menu();
                    let response = click(ui, row, ("nav", i));
                    if response.clicked() {
                        self.page = page;
                        if page == Storage {
                            self.storage.refresh(None, false);
                        }
                    }
                    let selected = self.page == page;
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, label)
                    });
                    if selected || response.hovered() || response.has_focus() {
                        p.rect_filled(row, 8, if selected { tint(theme) } else { lay.stroke });
                    }
                    let color = if selected {
                        theme.accent()
                    } else if response.hovered() {
                        theme.fg()
                    } else {
                        theme.muted()
                    };
                    draw(
                        &p,
                        centered(row.left_center() + vec2(22., 0.), 18., 18.),
                        symbol,
                        color,
                    );
                    text(&p, row.left_center() + vec2(43., 0.), label, 14., color);
                }
                text(
                    &p,
                    sidebar.left_bottom() + vec2(24., -33.),
                    concat!("LumaWall   ", env!("CARGO_PKG_VERSION")),
                    12.,
                    theme.muted(),
                );
                heading(&p, lay.at(39.), self.page.menu().1, 21., theme.fg());
                let x = centered(r.right_top() + vec2(-33., 36.), 30., 30.);
                let cross = click(ui, x, "close");
                if cross.hovered() {
                    p.rect_filled(x, 7, lay.quiet);
                }
                draw(&p, x.shrink(5.), Icon::Close, theme.muted());
                if cross.on_hover_text(tr("关闭  Esc", "Close  Esc")).clicked() {
                    close = true;
                }
                match self.page {
                    General | Cards => {
                        if self.sample_sheet.is_none() {
                            if let Ok(img) = image::load_from_memory(catalog::ART) {
                                self.sample_sheet = Some(ctx.load_texture(
                                    "theme previews",
                                    loader::color(&img.thumbnail(720, 720)),
                                    TextureOptions::LINEAR,
                                ));
                            }
                        }
                        if self.page == Cards {
                            lay.card_style(ui, &mut self.opts, self.sample_sheet.as_ref());
                        } else {
                            lay.general(ui, &mut self.opts, self.sample_sheet.as_ref());
                        }
                    }
                    Wall => lay.wall(ui, &mut self.opts),
                    Viewer => lay.viewer(ui, &mut self.opts),
                    Features => lay.features(
                        ui,
                        &mut self.opts.display.features,
                        &mut self.feature_explore,
                    ),
                    Screen => lay.screen(ui, self),
                    Tools => lay.tools(ui, &mut self.opts),
                    Storage => lay.storage(ui, self),
                    #[cfg(windows)]
                    Types => lay.file_types(ui, self),
                    Shortcuts => lay.shortcuts(ui, &self.opts.bindings),
                }
                let bottom = size.y - 36.;
                lay.rule(ui, bottom - 34.);
                let mut right = lay.end(bottom);
                let mut button = |label: &str, primary: bool| {
                    let w = (p
                        .layout_no_wrap(label.into(), FontId::proportional(13.5), theme.fg())
                        .size()
                        .x
                        + 34.)
                        .max(80.);
                    let b = centered(right - vec2(w / 2., 0.), w, 33.);
                    right.x -= w + 10.;
                    let res = click(ui, b, ("action", primary));
                    res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
                    let fill = if primary { theme.accent() } else { lay.quiet };
                    p.rect_filled(
                        b,
                        8,
                        if res.hovered() || res.has_focus() {
                            fill.gamma_multiply(0.85)
                        } else {
                            fill
                        },
                    );
                    p.text(
                        b.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional(13.5),
                        if primary { theme.panel() } else { theme.fg() },
                    );
                    res.clicked()
                };
                #[cfg(windows)]
                if self.page == Types {
                    if button(
                        if self.formats.defaults {
                            tr("保存并打开默认应用", "Save and open Default apps")
                        } else {
                            tr("保存关联", "Save file types")
                        },
                        true,
                    ) {
                        match self.formats.apply() {
                            Ok(()) => {
                                self.notify(tr("已保存图片格式关联", "File associations saved"));
                                close = true;
                            }
                            Err(e) => self.notify(e.to_string()),
                        }
                    }
                    if button(tr("暂不设置", "Not now"), false) {
                        close = true;
                    }
                    return;
                }
                if button(tr("完成", "Done"), true) {
                    close = true;
                }
                if self.page == Wall && button(tr("保存并重新扫描", "Save and rescan"), false)
                {
                    close = true;
                    rescan = true;
                }
                if self.page == Shortcuts && button(tr("自定义按键", "Customize"), false) {
                    self.cmd = Some(Cmd::Bindings);
                    close = true;
                }
                if self.page == General && button(tr("检查更新", "Updates"), false) {
                    self.cmd = Some(Cmd::Updates);
                    close = true;
                }
                if self.page == Shortcuts {
                    let link = Rect::from_min_size(lay.at(bottom - 16.), vec2(152., 32.));
                    if click(ui, link, "about").clicked() {
                        self.cmd = Some(Cmd::Help);
                        close = true;
                    }
                    text(
                        &p,
                        lay.at(bottom),
                        tr("帮助与快捷键", "Help & shortcuts"),
                        13.,
                        theme.accent(),
                    );
                }
            });
        if self.opts.autoplay != self.last_view.autoplay {
            if let Some(player) = self
                .player
                .as_mut()
                .filter(|p| p.active() && p.paused() == self.opts.autoplay)
            {
                player.toggle(Instant::now());
            }
        }
        if close || modal.should_close() {
            #[cfg(windows)]
            if self.dialog == Some(Cmd::Default) || self.page == Page::Types {
                associations::skip();
            }
            self.opts.save();
            self.dialog = None;
            if rescan {
                self.cmd = Some(Cmd::Refresh);
            }
            ctx.request_repaint();
        }
    }
}
