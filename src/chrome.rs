//! Layout and controls shared by the gallery and single-image view.
use super::*;
use controls::{Icon, draw, popup, theme_menu};
use ui::{batch, context, more, title_font};

fn centered(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_center_size(pos2(x, y), vec2(w, h))
}
fn square(pos: Pos2, size: f32) -> Rect {
    Rect::from_center_size(pos, Vec2::splat(size))
}
pub(super) fn single_line(
    p: &Painter,
    at: Pos2,
    width: f32,
    text: &str,
    font: FontId,
    color: Color32,
) -> f32 {
    let mut job = text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = text::TextWrapping::truncate_at_width(width.max(1.));
    let g = p.layout_job(job);
    let size = g.size();
    p.galley(at - vec2(0., size.y / 2.), g, color);
    size.x
}

#[derive(Copy, Clone, PartialEq)]
enum ButtonStyle {
    Plain,
    Active,
    Primary,
    Nav,
    Chosen,
    Secondary,
}
use ButtonStyle::*;
struct Bar<'a> {
    ui: &'a Ui,
    t: Theme,
}
impl Bar<'_> {
    fn button(
        &self,
        r: Rect,
        symbol: Icon,
        label: &str,
        hint: &str,
        kind: ButtonStyle,
    ) -> Response {
        let t = self.t;
        let p = self.ui.painter();
        let res = self
            .ui
            .interact(r, self.ui.id().with((symbol as u8, hint)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, self.ui.is_enabled(), hint));
        let nav = matches!(kind, Nav | Chosen);
        let hot = res.hovered() || res.has_focus();
        let bg = match kind {
            Primary => t.accent(),
            Chosen | Active => settings::tint(t),
            _ if hot => self.ui.visuals().widgets.hovered.weak_bg_fill,
            _ => Color32::TRANSPARENT,
        };
        p.rect_filled(r, 8, bg);
        if hot && matches!(kind, Primary | Active | Chosen) {
            p.rect_stroke(
                r,
                8,
                Stroke::new(1_f32, t.fg().gamma_multiply(0.35)),
                StrokeKind::Inside,
            );
        }
        let color = match kind {
            Primary => t.surface(),
            Chosen | Active => t.accent(),
            Secondary if !hot => t.muted(),
            _ => t.fg(),
        };
        let mut at = r.center();
        if !label.is_empty() {
            let g = p.layout_no_wrap(
                label.to_owned(),
                if kind == Primary || kind == Chosen {
                    title_font(14.)
                } else {
                    FontId::proportional(if nav { 14. } else { 13.5 })
                },
                color,
            );
            at.x = if nav {
                r.left() + 21.
            } else {
                r.center().x
                    - (g.size().x + 8.) / 2.
                    - if matches!(symbol, Icon::Mouse | Icon::Sort) {
                        9.
                    } else {
                        0.
                    }
            };
            p.galley(
                at + vec2(if nav { 21. } else { 17. }, -g.size().y / 2.),
                g,
                color,
            );
        }
        draw(
            p,
            square(at, if nav || label.is_empty() { 19. } else { 17. }),
            symbol,
            if kind == Nav && !hot {
                t.muted()
            } else {
                color
            },
        );
        if label.is_empty() || label != hint {
            res.on_hover_text(hint)
        } else {
            res
        }
    }
    fn tool(&self, x: f32, y: f32, symbol: Icon, hint: &str, active: bool) -> Response {
        self.button(
            centered(x, y, 34., 34.),
            symbol,
            "",
            hint,
            if active { Active } else { Plain },
        )
    }
}
impl Gallery {
    fn reset_filter(&mut self) {
        self.filter();
        self.selected.clear();
        self.anchor = None;
    }
    fn side(&mut self, ui: &mut Ui, r: Rect) {
        let t = self.opts.theme;
        let p = ui.painter().clone();
        p.rect_filled(
            r,
            0,
            if t == Theme::Paper {
                Color32::from_rgb(242, 244, 244)
            } else {
                Color32::from_rgb(30, 31, 34)
            },
        );
        p.vline(r.right(), r.y_range(), Stroke::new(1_f32, t.rule()));
        let x = r.left();
        let y = r.top() + 36.;
        ui::mark(&p, pos2(x + 32., y), 0.83);
        p.text(
            pos2(x + 53., y),
            Align2::LEFT_CENTER,
            tr("映廊", "LumaWall"),
            title_font(17.),
            t.fg(),
        );
        let nav = |ui: &Ui, cy, symbol, label, active: bool| {
            let row = centered(r.center().x, cy, r.width() - 24., 38.);
            let res =
                Bar { ui, t }.button(row, symbol, label, label, if active { Chosen } else { Nav });
            if matches!(symbol, Icon::Layers | Icon::Sun) {
                draw(
                    &p,
                    square(row.right_center() - vec2(16., 0.), 15.),
                    Icon::Down,
                    t.muted(),
                );
            }
            res
        };
        if (Bar { ui, t })
            .tool(
                r.right() - 25.,
                y,
                Icon::Sidebar,
                tr("收起侧栏", "Collapse sidebar"),
                false,
            )
            .clicked()
        {
            self.opts.compact = true;
        }
        let features = self.opts.display.features;
        let mut cy = y + 55.;
        if nav(
            ui,
            cy,
            Icon::Grid,
            tr("照片墙", "Gallery"),
            !self.starred && self.desk.album.is_none(),
        )
        .clicked()
        {
            self.switch_collection(ui.ctx(), false);
        }
        if features.allows(Cmd::Explore) {
            cy += 43.;
            if nav(ui, cy, Icon::Compass, tr("探索", "Explore"), false).clicked() {
                self.cmd = Some(Cmd::Explore);
            }
        }
        if features.favorites {
            cy += 43.;
            if nav(
                ui,
                cy,
                Icon::Heart,
                tr("我的收藏", "Favorites"),
                self.starred,
            )
            .clicked()
            {
                self.switch_collection(ui.ctx(), true);
            }
        }
        if features.albums {
            cy += 43.;
            if nav(
                ui,
                cy,
                Icon::Album,
                tr("我的相册", "Albums"),
                self.desk.album.is_some(),
            )
            .clicked()
            {
                self.cmd = Some(Cmd::Albums);
            }
        }
        p.hline(
            x + 22. ..=r.right() - 22.,
            cy + 30.,
            Stroke::new(1_f32, t.rule()),
        );
        cy += 61.;
        let bottom = r.bottom() - 185.;
        for (cmd, icon, label) in [
            (Cmd::Mark, Icon::Label, tr("评分与标记", "Rate & label")),
            (
                Cmd::Similar,
                Icon::Similar,
                tr("相似图片", "Similar photos"),
            ),
            (Cmd::Compare, Icon::Compare, tr("双图对比", "Compare")),
            (
                Cmd::Duplicates,
                Icon::Copy,
                tr("查找重复图片", "Find duplicates"),
            ),
        ] {
            if features.allows(cmd) && cy <= bottom {
                if nav(ui, cy, icon, label, false).clicked() {
                    self.cmd = Some(cmd);
                }
                cy += 43.;
            }
        }
        if cy <= bottom {
            let b = nav(ui, cy, Icon::Layers, tr("批量处理", "Batch tools"), false);
            popup(ui, &b, |ui| batch(ui, &mut self.cmd));
            cy += 43.;
        }
        if cy <= bottom && self.opts.history {
            let b = nav(
                ui,
                cy,
                Icon::Folder,
                tr("最近打开", "Recent folders"),
                false,
            );
            self.recent_menu(ui, &b);
            cy += 43.;
        }
        for (cmd, icon, label) in [
            (Cmd::Play, Icon::Play, tr("幻灯片", "Slideshow")),
            (Cmd::Open, Icon::Image, tr("打开图片", "Open image")),
        ] {
            if cy <= bottom && nav(ui, cy, icon, label, false).clicked() {
                self.cmd = Some(cmd);
            }
            cy += 43.;
        }
        let b = nav(
            ui,
            r.bottom() - 125.,
            Icon::Sun,
            tr("外观", "Appearance"),
            false,
        );
        popup(ui, &b, |ui| theme_menu(ui, &mut self.opts.theme));
        if nav(
            ui,
            r.bottom() - 82.,
            Icon::Settings,
            tr("设置", "Settings"),
            false,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Settings)
        }
        let b = nav(ui, r.bottom() - 39., Icon::More, tr("更多", "More"), false);
        popup(ui, &b, |ui| {
            more(ui, &mut self.cmd, self.top, self.opts.display.features)
        });
    }
    fn shared_tools(&mut self, ui: &mut Ui, right: f32, y: f32) {
        let t = self.opts.theme;
        let b = Bar { ui, t }.tool(right - 17., y, Icon::More, tr("更多操作", "More"), false);
        popup(ui, &b, |ui| {
            more(ui, &mut self.cmd, self.top, self.opts.display.features)
        });
        if (Bar { ui, t })
            .tool(
                right - 55.,
                y,
                Icon::Settings,
                tr("设置", "Settings"),
                false,
            )
            .clicked()
        {
            self.cmd = Some(Cmd::Settings)
        }
        let b = Bar { ui, t }.tool(right - 93., y, Icon::Sun, tr("外观", "Appearance"), false);
        popup(ui, &b, |ui| theme_menu(ui, &mut self.opts.theme));
    }
    pub(super) fn gallery_chrome(&mut self, ui: &mut Ui) -> Rect {
        let t = self.opts.theme;
        let p = ui.painter().clone();
        let edge = t == Theme::Edge;
        let mut r = ui.max_rect();
        let wide = !edge && r.width() >= 1010.;
        let side = wide && !self.opts.compact;
        if side {
            self.side(ui, Rect::from_min_size(r.min, vec2(180., r.height())));
            r.min.x += 180.;
        }
        let pad = if edge { 12. } else { 22. };
        let left = r.left() + pad;
        let right = r.right() - pad;
        let y = r.top() + if edge { 28. } else { 36. };
        let mut start = left;
        let mut end = right;
        if !side {
            if wide {
                if (Bar { ui, t })
                    .tool(
                        left + 15.,
                        y,
                        Icon::Sidebar,
                        tr("展开侧栏", "Expand sidebar"),
                        false,
                    )
                    .clicked()
                {
                    self.opts.compact = false
                }
                start += 42.;
            } else if !edge {
                ui::mark(&p, pos2(left + 13., y), 0.8);
                start += 36.;
            }
            self.shared_tools(ui, right, y);
            let favorites = self.opts.display.features.favorites;
            if favorites
                && (Bar { ui, t })
                    .tool(
                        right - 131.,
                        y,
                        Icon::Heart,
                        tr("我的收藏", "Favorites"),
                        self.starred,
                    )
                    .clicked()
            {
                self.switch_collection(ui.ctx(), !self.starred);
            }
            if (Bar { ui, t })
                .tool(
                    right - if favorites { 169. } else { 131. },
                    y,
                    Icon::Image,
                    tr("打开图片", "Open image"),
                    false,
                )
                .clicked()
            {
                self.cmd = Some(Cmd::Open)
            }
            end -= if favorites { 198. } else { 160. };
        }
        let compact = r.width() < 940. && !side;
        let w = if compact { 38. } else { 128. };
        let label = tr("打开文件夹", "Open folder");
        if (Bar { ui, t })
            .button(
                centered(end - w / 2., y, w, 35.),
                Icon::Folder,
                if compact { "" } else { label },
                label,
                Primary,
            )
            .clicked()
        {
            self.cmd = Some(Cmd::Folder)
        }
        end -= w + 10.;
        let w = if compact { 36. } else { 88. };
        let select = tr("多选", "Select");
        let sel = if self.select_mode {
            fmt_tr!("已选 {}", "{} selected", self.selected.len())
        } else {
            select.to_string()
        };
        let w = if self.select_mode {
            (p.layout_no_wrap(sel.clone(), FontId::proportional(13.5), t.fg())
                .size()
                .x
                + 46.)
                .max(96.)
        } else {
            w
        };
        if (Bar { ui, t })
            .button(
                centered(end - w / 2., y, w, 35.),
                Icon::Select,
                if compact && !self.select_mode {
                    ""
                } else {
                    &sel
                },
                select,
                if self.select_mode { Active } else { Plain },
            )
            .clicked()
        {
            self.select_mode = !self.select_mode;
            self.selected.clear();
            self.anchor = None;
        }
        end -= w + 12.;
        let w = ((end - start) * 0.43).clamp(146., 254.);
        let search = centered(end - w / 2., y, w, 35.);
        p.rect_filled(search, 9, t.panel());
        draw(
            &p,
            square(search.left_center() + vec2(18., 0.), 17.),
            Icon::Search,
            t.muted(),
        );
        let input = Rect::from_min_max(search.min + vec2(32., 0.), search.max - vec2(27., 0.));
        let res = ui.put(
            input,
            TextEdit::singleline(&mut self.search)
                .frame(false)
                .margin(Margin::ZERO)
                .desired_width(input.width())
                .vertical_align(Align::Center)
                .hint_text(
                    RichText::new(if w < 208. {
                        tr("搜索照片", "Search photos")
                    } else {
                        tr("搜索地点、日期或文件名", "Location, date or name")
                    })
                    .size(13.)
                    .color(t.muted()),
                ),
        );
        p.rect_stroke(
            search,
            9,
            Stroke::new(
                1_f32,
                if res.has_focus() {
                    t.accent()
                } else {
                    t.rule()
                },
            ),
            StrokeKind::Inside,
        );
        if res.changed() {
            self.reset_filter()
        }
        if !self.search.is_empty()
            && (Bar { ui, t })
                .button(
                    square(search.right_center() - vec2(15., 0.), 26.),
                    Icon::Close,
                    "",
                    tr("清空搜索", "Clear search"),
                    Plain,
                )
                .clicked()
        {
            self.search.clear();
            self.reset_filter()
        }
        let filter = Bar { ui, t }.tool(
            search.left() - 23.,
            y,
            Icon::Funnel,
            tr("智能筛选", "Filters"),
            self.desk.filter.active(),
        );
        if filter.clicked() {
            self.cmd = Some(Cmd::Filter)
        }
        if filter.secondary_clicked() {
            self.desk.filter = organize::Filter::default();
            self.reset_filter();
        }
        let mut title = if let Some(album) = &self.desk.album {
            album.clone()
        } else if self.starred {
            tr("我的收藏", "Favorites").to_owned()
        } else if self.opts.folder == catalog::examples() {
            tr("示例画廊", "Sample gallery").to_owned()
        } else {
            name(&self.opts.folder)
        };
        if title.is_empty() {
            title = tr("照片墙", "Gallery").into()
        }
        let count = if self.order.len() == 1 {
            tr("1 张", "1 photo").to_owned()
        } else {
            fmt_tr!("{} 张", "{} photos", self.order.len())
        };
        let g = p.layout_no_wrap(count, FontId::proportional(13.), t.muted());
        let limit = search.left() - start - g.size().x - 67.;
        let width = single_line(
            &p,
            pos2(start, y),
            limit,
            &title,
            title_font(if compact { 17. } else { 20. }),
            t.fg(),
        );
        ui.interact(
            centered(start + width / 2., y, width, 32.),
            ui.id().with("folder-name"),
            Sense::hover(),
        )
        .on_hover_text(self.opts.folder.display().to_string());
        let count_x = start + width + 12.;
        if self.loading.is_some() {
            ui.put(centered(count_x + 10., y, 18., 18.), Spinner::new());
        } else {
            p.galley(pos2(count_x, y + 1. - g.size().y / 2.), g, t.muted());
        }
        self.gallery_footer(ui, r, side, pad);
        Rect::from_min_max(
            pos2(r.left() + if edge { 3. } else { pad }, y * 2. - r.top()),
            pos2(
                r.right() - if edge { 3. } else { pad - 3. },
                r.bottom() - if edge { 44. } else { 54. },
            ),
        )
    }
    fn gallery_footer(&mut self, ui: &mut Ui, r: Rect, side: bool, pad: f32) {
        let t = self.opts.theme;
        let y = r.bottom() - if t == Theme::Edge { 22. } else { 27. };
        let x = r.left() + pad;
        let end = r.right() - pad;
        let labels = [
            tr("文件名", "Filename"),
            tr("最新优先", "Newest first"),
            tr("最早优先", "Oldest first"),
            tr("地点", "Location"),
            tr("按月分组", "By month"),
            tr("按年分组", "By year"),
        ];
        let old = self.opts.sort.min(5);
        let b = Bar { ui, t }.button(
            centered(x + 58., y, 122., 32.),
            Icon::Sort,
            labels[old],
            tr("排序", "Sort"),
            Secondary,
        );
        draw(
            ui.painter(),
            square(pos2(x + 108., y), 14.),
            Icon::Down,
            t.muted(),
        );
        popup(ui, &b, |ui| {
            for (i, label) in labels.iter().enumerate() {
                if ui
                    .selectable_value(&mut self.opts.sort, i, *label)
                    .clicked()
                {
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
        if self.opts.sort != old {
            self.timeline.jump = Some(0);
            self.library.restore = None;
            self.filter()
        }
        if (Bar { ui, t })
            .button(
                centered(x + 194., y, 120., 31.),
                Icon::Pin,
                tr("地点与时间", "Place & time"),
                if t == Theme::Edge {
                    tr("悬停显示地点与时间", "Show on hover")
                } else {
                    tr("显示地点与时间", "Show place and time")
                },
                if self.opts.meta { Active } else { Secondary },
            )
            .clicked()
        {
            self.opts.meta = !self.opts.meta;
        }
        let timeline = self.opts.sort >= 4;
        let clock = Bar { ui, t }.button(
            centered(
                x + if side { 331. } else { 284. },
                y,
                if side { 121. } else { 34. },
                32.,
            ),
            Icon::Clock,
            if side {
                tr("时间轴", "Timeline")
            } else {
                ""
            },
            tr("时间轴", "Timeline"),
            if timeline { Active } else { Secondary },
        );
        if clock.clicked() {
            self.opts.sort = if timeline { 0 } else { 4 };
            self.library.restore = None;
            self.timeline.jump = Some(0);
            self.filter();
        }
        if !side && self.opts.history && self.job.is_none() {
            let b = Bar { ui, t }.tool(
                x + 490.,
                y,
                Icon::Folder,
                tr("最近打开", "Recent folders"),
                false,
            );
            self.recent_menu(ui, &b);
        }
        if self.job.is_some() {
            ui.put(centered(x + 410., y, 18., 18.), Spinner::new());
            single_line(
                ui.painter(),
                pos2(x + 424., y),
                end - x - 620.,
                &self.progress,
                FontId::proportional(13.),
                t.muted(),
            );
        } else if !side {
            let b = Bar { ui, t }.button(
                centered(x + 370., y, 112., 32.),
                Icon::Layers,
                tr("批量处理", "Batch tools"),
                tr("批量处理", "Batch tools"),
                Secondary,
            );
            popup(ui, &b, |ui| batch(ui, &mut self.cmd));
            if (Bar { ui, t })
                .tool(x + 451., y, Icon::Play, tr("幻灯片", "Slideshow"), false)
                .clicked()
            {
                self.cmd = Some(Cmd::Play)
            }
        }
        if (Bar { ui, t })
            .tool(
                end - 167.,
                y,
                Icon::Minus,
                tr("缩小照片墙", "Shrink thumbnails"),
                false,
            )
            .clicked()
        {
            self.opts.size = self.wall.resize(-1)
        }
        let track = centered(end - 90., y, 112., 3.);
        let res = ui
            .interact(
                track.expand2(vec2(4., 10.)),
                ui.id().with("scale"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tr("Ctrl + 滚轮", "Ctrl + wheel"));
        if let Some(at) = res.interact_pointer_pos() {
            self.opts.size = emath::remap_clamp(at.x, track.x_range(), wall::MIN..=wall::MAX);
        }
        let dx = emath::remap_clamp(self.opts.size, wall::MIN..=wall::MAX, track.x_range());
        let p = ui.painter();
        p.rect_filled(track, 2, t.muted().gamma_multiply(0.35));
        p.rect_filled(
            Rect::from_min_max(track.min, pos2(dx, track.bottom())),
            2,
            t.accent(),
        );
        p.circle_filled(
            pos2(dx, y),
            if res.hovered() { 6.5 } else { 5. },
            t.accent(),
        );
        if (Bar { ui, t })
            .tool(
                end - 13.,
                y,
                Icon::Plus,
                tr("放大照片墙", "Enlarge thumbnails"),
                false,
            )
            .clicked()
        {
            self.opts.size = self.wall.resize(1)
        }
    }

    pub(super) fn viewer_header(&mut self, ui: &mut Ui, id: usize, pos: usize) {
        let t = self.opts.theme;
        let r = ui.max_rect();
        let y = r.center().y;
        let x = r.left() + 20.;
        let end = r.right() - 18.;
        let center = r.center().x;
        let p = ui.painter().clone();
        let it = &self.items[id];
        let b = Bar { ui, t };
        if b.tool(
            x + 12.,
            y,
            if self.explorer.is_some() {
                Icon::Compass
            } else {
                Icon::Grid
            },
            if self.explorer.is_some() {
                tr("返回探索  Esc", "Back to Explore  Esc")
            } else {
                tr("返回照片墙  Esc", "Back to gallery  Esc")
            },
            false,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Wall)
        }
        p.vline(x + 44., y - 12. ..=y + 12., Stroke::new(1_f32, t.rule()));
        let filename = it.display_name();
        let limit = center - x - 164.;
        single_line(
            &p,
            pos2(x + 63., y - 10.),
            limit,
            &filename,
            title_font(15.),
            t.fg(),
        );
        ui.interact(
            centered(x + 63. + limit / 2., y, limit, 46.),
            ui.id().with("filename"),
            Sense::hover(),
        )
        .on_hover_text(filename);
        p.text(
            pos2(x + 63., y + 11.),
            Align2::LEFT_CENTER,
            format!("{} × {}", it.w, it.h),
            FontId::proportional(12.),
            t.muted(),
        );
        let label = format!("{}   /   {}", pos + 1, self.order.len());
        let font = FontId::proportional(13.5);
        let gap = (p
            .layout_no_wrap(label.clone(), font.clone(), t.fg())
            .size()
            .x
            / 2.
            + 28.)
            .max(55.);
        if b.tool(center - gap, y, Icon::Back, tr("上一张", "Previous"), false)
            .clicked()
        {
            self.cmd = Some(Cmd::Prev)
        }
        p.text(pos2(center, y), Align2::CENTER_CENTER, label, font, t.fg());
        if b.tool(center + gap, y, Icon::Next, tr("下一张", "Next"), false)
            .clicked()
        {
            self.cmd = Some(Cmd::Next)
        }
        let fav = self.opts.stars.contains(&it.path);
        let step = if r.width() < 860. { 34. } else { 39. };
        let right = end - 122.;
        let features = self.opts.display.features;
        if features.ratings
            && b.tool(
                right - step * if features.favorites { 4. } else { 3. } - 17.,
                y,
                Icon::Label,
                tr("评分与标记", "Rate & label"),
                self.library.book.note(&it.path) != &organize::Note::default(),
            )
            .clicked()
        {
            self.cmd = Some(Cmd::Mark)
        }
        if features.favorites
            && b.tool(
                right - step * 3. - 17.,
                y,
                Icon::Heart,
                tr("收藏", "Favorite"),
                fav,
            )
            .clicked()
        {
            self.cmd = Some(Cmd::Star)
        }
        if b.tool(
            right - step * 2. - 17.,
            y,
            Icon::Info,
            tr("图片信息", "Photo information"),
            self.details,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Info)
        }
        if b.tool(
            right - 17.,
            y,
            Icon::Expand,
            tr("全屏  F11", "Full screen  F11"),
            self.full,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Full)
        }
        let tools = b.tool(
            right - step - 17.,
            y,
            Icon::Edit,
            tr("图片工具", "Photo tools"),
            false,
        );
        popup(ui, &tools, |ui| {
            context(ui, &mut self.cmd, self.opts.display.features)
        });
        p.vline(end - 116., y - 10. ..=y + 10., Stroke::new(1_f32, t.rule()));
        self.shared_tools(ui, end, y);
    }
    pub(super) fn viewer_footer(&mut self, ui: &mut Ui, id: usize, zoom: f32, fit: f32) {
        let t = self.opts.theme;
        let r = ui.max_rect();
        let y = r.center().y;
        let center = r.center().x;
        let end = r.right() - 18.;
        let x = r.left() + 25.;
        let p = ui.painter().clone();
        let it = &self.items[id];
        let info = if it.source == "拍摄" {
            it.timestamp().to_owned()
        } else {
            format!("{}  {}", it.timestamp(), it.origin())
        };
        let w = center - x - 157.;
        for (dy, symbol, label, color, size) in [
            (-10., Icon::Pin, it.location(), t.fg(), 13.5),
            (11., Icon::Clock, info.as_str(), t.muted(), 12.),
        ] {
            draw(&p, square(pos2(x + 5., y + dy), 15.), symbol, t.muted());
            single_line(
                &p,
                pos2(x + 21., y + dy),
                w,
                label,
                FontId::proportional(size),
                color,
            );
        }
        let b = Bar { ui, t };
        let tray = centered(center, y, 240., 40.);
        p.rect_filled(tray, 11, t.panel());
        p.rect_stroke(tray, 11, Stroke::new(1_f32, t.rule()), StrokeKind::Inside);
        let ppp = ui.ctx().pixels_per_point();
        if b.tool(center - 98., y, Icon::Minus, tr("缩小", "Zoom out"), false)
            .clicked()
        {
            self.scale_by(zoom, 0.8, fit, Vec2::ZERO);
            ui.ctx().request_repaint();
        }
        let pct = centered(center - 47., y, 66., 32.);
        let res = ui
            .interact(pct, ui.id().with("actual-size"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tr("原始像素", "Actual size"));
        if res.hovered() {
            p.rect_filled(pct, 7, ui.visuals().widgets.hovered.weak_bg_fill);
        }
        p.text(
            pct.center(),
            Align2::CENTER_CENTER,
            format!("{:.0}%", zoom * ppp * 100.),
            FontId::proportional(13.5),
            t.fg(),
        );
        if res.clicked() {
            self.motion.target = None;
            self.zoom = 1. / ppp;
        }
        if b.tool(center + 4., y, Icon::Plus, tr("放大", "Zoom in"), false)
            .clicked()
        {
            self.scale_by(zoom, 1.25, fit, Vec2::ZERO);
            ui.ctx().request_repaint();
        }
        p.vline(
            center + 31.,
            y - 10. ..=y + 10.,
            Stroke::new(1_f32, t.rule()),
        );
        if b.tool(
            center + 58.,
            y,
            Icon::Fit,
            tr("适应窗口", "Fit to window"),
            (zoom - fit).abs() < 0.0001,
        )
        .clicked()
        {
            self.motion.target = None;
            self.motion.fitted = true;
            self.zoom = 0.;
            self.pan = Vec2::ZERO;
        }
        if b.tool(
            center + 98.,
            y,
            Icon::Rotate,
            tr("顺时针旋转", "Rotate clockwise"),
            false,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Label(organize::Change::Rotate));
        }
        if b.tool(
            end - 17.,
            y,
            if self.play { Icon::Pause } else { Icon::Play },
            tr("幻灯片  空格", "Slideshow  Space"),
            self.play,
        )
        .clicked()
        {
            self.cmd = Some(Cmd::Play)
        }
        let mut right = end - 49.;
        if let Some(player) = &mut self.player {
            if player.active() {
                let paused = player.paused();
                let label = if paused {
                    tr("继续动图", "Resume")
                } else {
                    tr("暂停动图", "Pause")
                };
                if b.button(
                    centered(right - 50., y, 100., 32.),
                    if paused { Icon::Play } else { Icon::Pause },
                    label,
                    label,
                    Plain,
                )
                .clicked()
                {
                    player.toggle(Instant::now());
                    ui.ctx().request_repaint()
                }
                right -= 107.;
            } else if let Some(error) = &player.error {
                b.button(
                    centered(right - 60., y, 120., 32.),
                    Icon::Info,
                    tr("静态预览", "Still preview"),
                    error,
                    Secondary,
                );
                right -= 123.;
            }
        }
        let label = if self.opts.wheel == wheel::Action::Zoom {
            tr("滚轮 · 缩放", "Wheel · Zoom")
        } else {
            tr("滚轮 · 翻页", "Wheel · Browse")
        };
        let compact = right - center < 290.;
        let w = if compact { 34. } else { 150. };
        let area = centered(right - w / 2., y, w, 34.);
        let res = b.button(
            area,
            Icon::Mouse,
            if compact { "" } else { label },
            label,
            Secondary,
        );
        if !compact {
            draw(
                &p,
                square(area.right_center() - vec2(12., 0.), 14.),
                Icon::Down,
                t.muted(),
            )
        }
        popup(ui, &res, |ui| {
            ui.set_min_width(195.);
            for (action, title) in [
                (
                    wheel::Action::Navigate,
                    tr("滚轮切换上 / 下一张", "Previous / next photo"),
                ),
                (wheel::Action::Zoom, tr("滚轮缩放图片", "Zoom photo")),
            ] {
                if ui
                    .selectable_value(&mut self.opts.wheel, action, title)
                    .clicked()
                {
                    ui.memory_mut(|m| m.close_popup())
                }
            }
            ui.separator();
            ui.checkbox(
                &mut self.opts.display.keep_zoom,
                tr("翻页保留缩放和位置", "Keep zoom and position"),
            );
            ui.label(
                RichText::new(tr("Ctrl + 滚轮始终缩放", "Ctrl + wheel always zooms"))
                    .size(12.)
                    .color(t.muted()),
            );
        });
    }
}

// Keep the image's fit and pan bounds independent of the floating controls.
pub(super) const BAR_HEIGHT: f32 = 64.;
#[derive(Default, Clone, Copy)]
pub(super) struct ViewerBars {
    pub top: bool,
    pub bottom: bool,
}
impl ViewerBars {
    pub fn update(&mut self, ui: &Ui, auto_hide: bool, photo: Id) {
        if !auto_hide {
            self.top = true;
            self.bottom = true;
        } else if !ui.is_enabled() || ui.ctx().is_being_dragged(photo) {
            *self = Self::default();
        } else if !ui.memory(|m| m.any_popup_open()) {
            // Keep a dropdown's parent alive while moving from the bar into the menu.
            let r = ui.max_rect();
            let pointer = ui
                .input(|i| i.pointer.hover_pos())
                .filter(|p| r.contains(*p));
            // A wider exit zone prevents flickering near the boundary.
            let threshold = |visible: bool| if visible { BAR_HEIGHT + 8. } else { 44. };
            self.top = pointer.is_some_and(|p| p.y - r.top() <= threshold(self.top));
            self.bottom = pointer.is_some_and(|p| r.bottom() - p.y <= threshold(self.bottom));
        }
    }
    pub fn photo_area(self, mut r: Rect) -> Rect {
        if self.top {
            r.min.y += BAR_HEIGHT
        }
        if self.bottom {
            r.max.y -= BAR_HEIGHT
        }
        r
    }
    pub fn bar(self, ui: &mut Ui, top: bool, auto_hide: bool, t: Theme, inset: f32) -> Option<Ui> {
        let visible = if top { self.top } else { self.bottom };
        let key = ("viewer-bar", top);
        let opacity = if auto_hide {
            ui.ctx()
                .animate_bool_with_time(ui.id().with(key), visible, 0.12)
        } else {
            1.
        };
        if opacity <= 0. && !visible {
            return None;
        }
        let mut area = ui.max_rect();
        if top {
            area.max.y = area.min.y + BAR_HEIGHT
        } else {
            area.max.y -= inset;
            area.min.y = area.max.y - BAR_HEIGHT
        }
        let mut bar = ui.new_child(UiBuilder::new().id_salt(key).max_rect(area));
        if !visible {
            bar.disable();
        }
        bar.set_opacity(opacity);
        if auto_hide || inset > 0. {
            bar.painter()
                .rect_filled(area, 0, t.surface().gamma_multiply(0.96));
        }
        Some(bar)
    }
}
