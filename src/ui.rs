use super::*;
use Cmd::*;
use controls::{Icon, appearance, icon, popup};
pub fn title_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Title".into()))
}
pub fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    if let Some(data) = &*photo::FONT {
        fonts
            .font_data
            .insert("zh".into(), FontData::from_owned(data.clone()).into());
        for list in fonts.families.values_mut() {
            list.push("zh".into());
        }
    }
    let mut titles = Vec::new();
    if let Some(root) = std::env::var_os("WINDIR") {
        for file in ["seguisb.ttf", "msyhbd.ttc"] {
            if let Ok(bytes) = fs::read(PathBuf::from(&root).join("Fonts").join(file)) {
                fonts
                    .font_data
                    .insert(file.into(), FontData::from_owned(bytes).into());
                titles.push(file.to_owned());
            }
        }
    } else if let Ok(bytes) = fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf") {
        fonts
            .font_data
            .insert("bold".into(), FontData::from_owned(bytes).into());
        titles.push("bold".to_owned());
    }
    titles.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts
        .families
        .insert(FontFamily::Name("Title".into()), titles);
    ctx.set_fonts(fonts);
    let mut s = (*ctx.style()).clone();
    s.visuals = Visuals::light();
    s.spacing.button_padding = vec2(12., 7.);
    s.spacing.item_spacing = vec2(7., 7.);
    for w in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
    ] {
        w.corner_radius = 8.into();
        w.bg_stroke = Stroke::NONE;
    }
    for ts in [TextStyle::Body, TextStyle::Button] {
        s.text_styles.insert(ts, FontId::proportional(13.5));
    }
    s.text_styles.insert(TextStyle::Heading, title_font(18.));
    ctx.set_style(s);
    Theme::default().set(ctx);
}

pub fn primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(ui.visuals().panel_fill).strong())
            .fill(ui.visuals().selection.stroke.color),
    )
}
fn menu(ui: &mut Ui, cmd: &mut Option<Cmd>, rows: &[(&str, &str, Cmd)]) {
    ui.set_min_width(205.);
    for &(s, k, c) in rows {
        if s.is_empty() {
            ui.separator();
            continue;
        }
        if ui
            .add(Button::new(s).shortcut_text(k).min_size(vec2(205., 25.)))
            .clicked()
        {
            *cmd = Some(c);
            ui.close_menu();
            ui.memory_mut(|m| m.close_popup());
        }
    }
}
fn batch(ui: &mut Ui, cmd: &mut Option<Cmd>) {
    menu(
        ui,
        cmd,
        &[
            (
                tr("批量图片转换", "Batch convert"),
                "Ctrl+M",
                Batch(Op::Convert),
            ),
            (
                tr("批量重命名", "Batch rename"),
                "Ctrl+N",
                Batch(Op::Rename),
            ),
            (
                tr("批量添加水印", "Add watermarks"),
                "",
                Batch(Op::Watermark),
            ),
            (tr("批量添加文字", "Add text"), "", Batch(Op::Text)),
            (
                tr("批量照片转正", "Auto-orient photos"),
                "",
                Batch(Op::Auto),
            ),
        ],
    );
}
fn more(ui: &mut Ui, cmd: &mut Option<Cmd>, top: bool) {
    menu(
        ui,
        cmd,
        &[
            (
                if top {
                    tr("取消窗口置顶", "Disable always on top")
                } else {
                    tr("窗口始终最前端显示", "Always on top")
                },
                "T",
                Top,
            ),
            (tr("打开图片…", "Open image…"), "Ctrl+O", Open),
            (tr("打开图片管理器", "Show gallery"), "", Wall),
            (tr("打开文件夹…", "Open folder…"), "Ctrl+Shift+O", Folder),
            (tr("示例画廊", "Sample gallery"), "", Demo),
            #[cfg(windows)]
            (tr("格式关联与默认应用", "File associations"), "", Default),
        ],
    );
    ui.separator();
    batch(ui, cmd);
    ui.separator();
    menu(
        ui,
        cmd,
        &[
            (tr("设置…", "Settings…"), "", Settings),
            (tr("帮助与快捷键", "Help and shortcuts"), "F1", Help),
        ],
    );
}
fn context(ui: &mut Ui, cmd: &mut Option<Cmd>) {
    menu(
        ui,
        cmd,
        &[
            (tr("高级打印", "Advanced print"), "Ctrl+P", Edit(Op::Print)),
            (tr("系统打印", "System print"), "", SystemPrint),
            (tr("图片美化", "Adjust colors"), "", Edit(Op::Adjust)),
            (tr("复制", "Copy"), "Ctrl+C", Copy),
            (tr("图片另存为…", "Save as…"), "Ctrl+S", Edit(Op::Save)),
            (tr("删除", "Delete"), "Del", Delete),
            (tr("裁剪…", "Crop…"), "Ctrl+Alt+P", Edit(Op::Crop)),
            (tr("格式转换…", "Convert…"), "", Edit(Op::Convert)),
            (tr("修改图片尺寸…", "Resize…"), "Ctrl+E", Edit(Op::Resize)),
            (tr("重命名…", "Rename…"), "F2", Edit(Op::Rename)),
            ("", "", Close),
            #[cfg(windows)]
            (tr("设为桌面背景", "Set as wallpaper"), "", Wallpaper),
            (tr("使用其他软件打开", "Open with…"), "", Other),
            (tr("打开新的图片…", "Open another image…"), "Ctrl+O", Open),
            (tr("打开图片所在位置", "Show in folder"), "", Reveal),
            ("", "", Close),
            (tr("图片信息", "Photo information"), "I", Info),
            (tr("设置…", "Settings…"), "", Settings),
        ],
    );
}
fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
    mark(ui.painter(), r.center(), 0.88);
    ui.label(RichText::new(tr("映廊", "LumaWall")).font(title_font(17.)));
}
pub fn mark(p: &Painter, center: Pos2, scale: f32) {
    for i in 0..6 {
        let rotate = emath::Rot2::from_angle(std::f32::consts::TAU * i as f32 / 6.);
        let pts =
            [vec2(-8., -14.), vec2(7., -14.), vec2(-2., -4.)].map(|v| center + rotate * v * scale);
        p.add(Shape::convex_polygon(
            pts.to_vec(),
            Color32::from_rgb(255, 95 + 17 * i, 66 + 9 * i),
            Stroke::NONE,
        ));
    }
}
fn shade(p: &Painter, r: Rect) {
    let mut mesh = Mesh::default();
    let bottom = r.bottom() - 7.;
    let top = (bottom - 95.).max(r.top());
    for (y, a) in [(top, 0), (top + (bottom - top) * 0.55, 125), (bottom, 222)] {
        for x in [r.left(), r.right()] {
            mesh.colored_vertex(pos2(x, y), Color32::from_rgba_unmultiplied(9, 11, 14, a));
        }
    }
    mesh.indices = vec![0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5];
    p.add(mesh);
    p.rect_filled(
        Rect::from_min_max(pos2(r.left(), bottom), r.max),
        CornerRadius {
            sw: 8,
            se: 8,
            nw: 0,
            ne: 0,
        },
        Color32::from_rgba_unmultiplied(9, 11, 14, 222),
    );
}
impl Gallery {
    pub fn wall(&mut self, ui: &mut Ui) {
        let theme = self.opts.theme;
        let edge = theme == Theme::Edge;
        let paper = theme == Theme::Paper;
        let muted = theme.muted();
        let accent = theme.accent();
        let narrow = ui.available_width() < 940.;
        let caption = if paper && self.opts.meta { 47. } else { 0. };
        self.wall.configure(theme.gap(), caption);
        ui.horizontal(|ui| {
            ui.set_height(if edge { 38. } else { 46. });
            ui.spacing_mut().item_spacing.x = 5.;
            if !edge {
                logo(ui);
                ui.add_space(8.);
                ui.separator();
                ui.add_space(10.);
            }
            if edge {
                ui.add_space(9.);
            }
            let title = if self.starred {
                tr("我的收藏", "Favorites").to_owned()
            } else if self.opts.folder == catalog::examples() {
                tr("示例画廊", "Sample gallery").to_owned()
            } else {
                name(&self.opts.folder)
            };
            let title = if title.is_empty() {
                tr("照片墙", "Gallery").to_string()
            } else {
                title
            };
            let max = if narrow || self.searching { 9 } else { 19 };
            let label = if title.chars().count() > max {
                title.chars().take(max).collect::<String>() + "…"
            } else {
                title
            };
            ui.label(RichText::new(label).font(title_font(if edge { 14. } else { 15. })))
                .on_hover_text(self.opts.folder.display().to_string());
            ui.add_space(6.);
            ui.label(
                RichText::new(if self.order.len() == 1 {
                    tr("1 张", "1 photo").to_string()
                } else {
                    fmt_tr!("{} 张", "{} photos", self.order.len())
                })
                .size(14.)
                .color(muted),
            );
            if self.loading.is_some() {
                ui.spinner();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let more_button = icon(ui, Icon::More, tr("更多操作", "More"), false);
                popup(ui, &more_button, |ui| more(ui, &mut self.cmd, self.top));
                appearance(ui, &mut self.opts.theme);
                if icon(ui, Icon::Settings, tr("设置", "Settings"), false).clicked() {
                    self.cmd = Some(Settings)
                }
                ui.add_space(4.);
                if !edge && !narrow {
                    if primary(ui, tr("＋  打开文件夹", "+  Open folder")).clicked() {
                        self.cmd = Some(Folder)
                    }
                } else if icon(ui, Icon::Folder, tr("打开文件夹", "Open folder"), false).clicked()
                {
                    self.cmd = Some(Folder)
                }
                if icon(
                    ui,
                    Icon::Image,
                    tr("打开图片  Ctrl+O", "Open image  Ctrl+O"),
                    false,
                )
                .clicked()
                {
                    self.cmd = Some(Open)
                }
                ui.add_space(5.);
                ui.separator();
                if icon(
                    ui,
                    Icon::Heart,
                    tr("查看本相册收藏", "Favorites in this folder"),
                    self.starred,
                )
                .clicked()
                {
                    self.starred = !self.starred;
                    self.filter();
                    self.selected.clear();
                    self.anchor = None;
                }
                let toggle = icon(
                    ui,
                    if self.searching {
                        Icon::Close
                    } else {
                        Icon::Search
                    },
                    tr("搜索地点、日期或文件名", "Search by location, date or name"),
                    self.searching,
                );
                if toggle.clicked() {
                    self.searching = !self.searching;
                    if !self.searching {
                        self.search.clear();
                        self.filter();
                    }
                }
                if self.searching {
                    let search = ui.add(
                        TextEdit::singleline(&mut self.search)
                            .desired_width(if narrow { 96. } else { 188. })
                            .hint_text(tr("搜索照片", "Search photos")),
                    );
                    if toggle.clicked() {
                        search.request_focus();
                    }
                    if search.changed() {
                        self.filter();
                        self.selected.clear();
                        self.anchor = None;
                    }
                }
            });
        });
        if paper {
            ui.add_space(6.);
        }
        let height = (ui.available_height() - 44.).max(100.);
        if self.order.is_empty() {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::centered_and_justified(Direction::TopDown),
                |ui| {
                    ui.label(if self.loading.is_some() {
                        tr("正在读取图片…", "Loading photos…")
                    } else if !self.search.is_empty() {
                        tr("没有匹配的照片", "No matching photos")
                    } else if self.starred {
                        tr(
                            "点击照片上的心形图标即可收藏",
                            "Click a heart to add a favorite",
                        )
                    } else {
                        tr("将图片或文件夹拖到这里", "Drop photos or a folder here")
                    });
                },
            );
        } else {
            ScrollArea::vertical()
                .id_salt(self.album)
                .auto_shrink([false, false])
                .max_height(height)
                .show_viewport(ui, |ui, viewport| {
                    let width = ui.available_width() - if edge { 0. } else { 3. };
                    let sizes = self
                        .order
                        .iter()
                        .map(|&i| (self.items[i].w, self.items[i].h));
                    self.wall.arrange(sizes.clone(), width, self.opts.size);
                    let offset = ui.min_rect().min.to_vec2();
                    if let Some(mouse) = ui.input(|i| i.pointer.hover_pos()).filter(|p| {
                        ui.is_enabled()
                            && ui.clip_rect().contains(*p)
                            && !ui.memory(|m| m.any_popup_open())
                    }) {
                        let steps = ui.input(|i| self.wheel.steps(&i.events, i.time, true));
                        if steps != 0 {
                            let at = mouse - offset;
                            let old = self
                                .wall
                                .rects
                                .iter()
                                .enumerate()
                                .find(|(_, r)| r.contains(at))
                                .map(|(i, r)| (i, (at.y - r.top()) / r.height()));
                            self.opts.size = self.wall.resize(steps);
                            self.wall.arrange(sizes, width, self.opts.size);
                            if let Some((i, f)) = old {
                                let new = self.wall.rects[i];
                                ui.scroll_with_delta_animation(
                                    vec2(0., at.y - new.top() - new.height() * f),
                                    style::ScrollAnimation::none(),
                                );
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                    let rects = &self.wall.rects;
                    ui.set_min_height(self.wall.height);
                    let mut open = None;
                    let mut star = None;
                    for (idx, rect) in rects.iter().enumerate() {
                        let id = self.order[idx];
                        let r = rect.translate(offset);
                        if self.reveal && Some(id) == self.anchor {
                            ui.scroll_to_rect(r, Some(Align::Center));
                        }
                        if !viewport
                            .intersects(Rect::from_min_max(rect.min, rect.max + vec2(0., caption)))
                        {
                            continue;
                        }
                        let it = &self.items[id];
                        let response = ui
                            .interact(r, ui.make_persistent_id(("card", id)), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        let p = ui.painter_at(Rect::from_min_max(r.min, r.max + vec2(0., caption)));
                        p.rect_filled(r, theme.radius(), theme.panel());
                        match self.loader.get(&it.path, false) {
                            Some(Ok(tex)) => Image::new(&tex)
                                .fit_to_exact_size(r.size())
                                .corner_radius(theme.radius())
                                .paint_at(ui, r),
                            Some(Err(_)) => {
                                p.text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    tr("无法解码", "Decoding failed"),
                                    FontId::proportional(14.),
                                    muted,
                                );
                            }
                            None => {}
                        }
                        let selected = self.selected.contains(&id);
                        let hover = response.hovered();

                        if self.opts.meta && (paper || (r.height() > 58. && (!edge || hover))) {
                            if !paper {
                                shade(&p, r);
                            }
                            let x = r.left() + if paper { 1. } else { 13. };
                            let y = if paper {
                                r.bottom() + 43.
                            } else {
                                r.bottom() - 10.
                            };
                            let font = title_font(if paper { 14. } else { 16. });
                            let mut place = it.location().to_owned();
                            let width = r.width() - if paper { 2. } else { 26. };
                            if p.layout_no_wrap(place.clone(), font.clone(), WHITE)
                                .size()
                                .x
                                > width
                            {
                                place = place
                                    .chars()
                                    .take(((width - 20.) / font.size) as usize)
                                    .collect::<String>()
                                    + "…";
                            }
                            let info = if it.source == "拍摄" {
                                it.timestamp().to_owned()
                            } else {
                                format!("{}  {}", it.timestamp(), it.origin())
                            };
                            {
                                p.text(
                                    pos2(x, y - 18.),
                                    Align2::LEFT_BOTTOM,
                                    &place,
                                    font.clone(),
                                    if paper { theme.fg() } else { WHITE },
                                );
                            }
                            p.text(
                                pos2(x, y),
                                Align2::LEFT_BOTTOM,
                                info,
                                FontId::proportional((width / 12.).clamp(9., 12.)),
                                if paper {
                                    muted
                                } else {
                                    Color32::from_gray(226)
                                },
                            );
                        }
                        if selected || ((self.select_mode || hover) && r.height() > 68.) {
                            let text = if selected {
                                "✓".into()
                            } else {
                                format!("{:02}", idx + 1)
                            };
                            let chip = Rect::from_min_size(
                                r.min + vec2(9., 9.),
                                vec2(15. + text.len() as f32 * 8., 23.),
                            );
                            p.rect_filled(
                                chip,
                                6,
                                if selected {
                                    accent
                                } else {
                                    Color32::from_black_alpha(140)
                                },
                            );
                            p.text(
                                chip.center(),
                                Align2::CENTER_CENTER,
                                text,
                                FontId::proportional(14.),
                                if selected { theme.surface() } else { WHITE },
                            );
                        }
                        let fav = self.opts.stars.contains(&it.path);
                        let heart =
                            Rect::from_min_size(r.right_top() + vec2(-40., 7.), vec2(33., 31.));
                        if fav || hover {
                            p.circle_filled(heart.center(), 15., Color32::from_black_alpha(130));
                            p.text(
                                heart.center(),
                                Align2::CENTER_CENTER,
                                if fav { "♥" } else { "♡" },
                                FontId::proportional(20.),
                                if fav { Color32::LIGHT_RED } else { WHITE },
                            );
                        }
                        if selected || hover {
                            p.rect_stroke(
                                r,
                                theme.radius(),
                                Stroke::new(2_f32, if selected { accent } else { WHITE }),
                                StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            let mods = ui.input(|i| i.modifiers);
                            if !self.select_mode
                                && !mods.command
                                && !mods.shift
                                && response
                                    .interact_pointer_pos()
                                    .is_some_and(|pt| heart.contains(pt))
                            {
                                star = Some(it.path.clone());
                            } else if self.select_mode || mods.command || mods.shift {
                                self.select_mode = true;
                                if let Some(start) = self
                                    .order
                                    .iter()
                                    .position(|j| Some(*j) == self.anchor)
                                    .filter(|_| mods.shift)
                                {
                                    self.selected
                                        .extend(&self.order[start.min(idx)..=start.max(idx)]);
                                } else if !self.selected.remove(&id) {
                                    self.selected.insert(id);
                                }
                                self.anchor = Some(id);
                            } else {
                                open = Some(id);
                            }
                        }
                        if response.secondary_clicked() {
                            self.anchor = Some(id);
                        }
                        response.context_menu(|ui| context(ui, &mut self.cmd));
                        if hover && r.height() <= 58. {
                            response.on_hover_text(format!(
                                "{}  ·  {}  {}",
                                name(&it.path),
                                it.location(),
                                it.timestamp()
                            ));
                        }
                    }
                    self.reveal = false;
                    if let Some(id) = open {
                        self.view(id);
                    }
                    if let Some(path) = star {
                        if !self.opts.stars.remove(&path) {
                            self.opts.stars.insert(path);
                        }
                        self.opts.save();
                        self.filter();
                    }
                });
        }

        ui.horizontal(|ui| {
            ui.set_height(34.);
            if edge {
                ui.add_space(8.);
            }
            if self.job.is_some() {
                ui.spinner();
                ui.label(&self.progress);
            } else {
                if icon(
                    ui,
                    Icon::Select,
                    if self.select_mode {
                        tr("取消选择", "Clear selection")
                    } else {
                        tr("多选", "Select")
                    },
                    self.select_mode,
                )
                .clicked()
                {
                    self.select_mode = !self.select_mode;
                    self.selected.clear();
                }
                if self.select_mode {
                    ui.colored_label(
                        accent,
                        fmt_tr!("已选 {}", "{} selected", self.selected.len()),
                    );
                }
                ui.menu_button(tr("批量处理", "Batch tools"), |ui| {
                    batch(ui, &mut self.cmd)
                });
                if icon(ui, Icon::Play, tr("幻灯片", "Slideshow"), false).clicked() {
                    self.cmd = Some(Play)
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon(
                    ui,
                    Icon::Plus,
                    tr("放大照片墙", "Enlarge thumbnails"),
                    false,
                )
                .clicked()
                {
                    self.opts.size = self.wall.resize(1);
                }
                ui.add(Slider::new(&mut self.opts.size, wall::MIN..=wall::MAX).show_value(false))
                    .on_hover_text(tr("Ctrl + 滚轮", "Ctrl + wheel"));
                if icon(
                    ui,
                    Icon::Minus,
                    tr("缩小照片墙", "Shrink thumbnails"),
                    false,
                )
                .clicked()
                {
                    self.opts.size = self.wall.resize(-1);
                }
                ui.separator();
                let labels = [
                    tr("文件名", "Filename"),
                    tr("最新优先", "Newest first"),
                    tr("最早优先", "Oldest first"),
                    tr("地点", "Location"),
                ];
                let prev = self.opts.sort;
                let sort = icon(ui, Icon::Sort, tr("排序", "Sort"), false);
                popup(ui, &sort, |ui| {
                    for (i, t) in labels.iter().enumerate() {
                        if ui.selectable_value(&mut self.opts.sort, i, *t).clicked() {
                            ui.memory_mut(|m| m.close_popup());
                        }
                    }
                });
                if prev != self.opts.sort {
                    self.filter();
                }
                if !narrow {
                    ui.label(RichText::new(labels[prev]).color(muted).size(14.));
                }
                if icon(
                    ui,
                    Icon::Info,
                    if edge {
                        tr("悬停显示地点与时间", "Show location and date on hover")
                    } else {
                        tr("显示地点与时间", "Show location and date")
                    },
                    self.opts.meta,
                )
                .clicked()
                {
                    self.opts.meta = !self.opts.meta;
                }
            });
        });
    }

    pub fn viewer(&mut self, ui: &mut Ui) {
        let id = self.current.unwrap();
        let it = &self.items[id];
        let pos = self.order.iter().position(|&v| v == id).unwrap_or(0);

        let theme = self.opts.theme;
        let muted = theme.muted();
        let narrow = ui.available_width() < 940.;
        ui.horizontal(|ui| {
            ui.set_height(37.);
            ui.spacing_mut().item_spacing.x = 5.;
            if icon(
                ui,
                Icon::Grid,
                tr("返回照片墙  Esc", "Back to gallery  Esc"),
                false,
            )
            .clicked()
            {
                self.cmd = Some(Wall)
            }
            ui.add_space(4.);
            let filename = it.display_name();
            let max = if narrow { 12 } else { 26 };
            let caption = if filename.chars().count() > max {
                filename.chars().take(max - 1).collect::<String>() + "…"
            } else {
                filename.clone()
            };
            ui.label(RichText::new(caption).font(title_font(14.)))
                .on_hover_text(filename);
            ui.add_space(8.);
            ui.label(
                RichText::new(format!("{} / {}", pos + 1, self.order.len()))
                    .color(muted)
                    .size(13.),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let more_button = icon(ui, Icon::More, tr("更多操作", "More"), false);
                popup(ui, &more_button, |ui| more(ui, &mut self.cmd, self.top));
                appearance(ui, &mut self.opts.theme);
                if icon(ui, Icon::Settings, tr("设置", "Settings"), false).clicked() {
                    self.cmd = Some(Settings)
                }
                if icon(
                    ui,
                    Icon::Expand,
                    tr("全屏  F11", "Full screen  F11"),
                    self.full,
                )
                .clicked()
                {
                    self.cmd = Some(Full)
                }
                let tools = icon(ui, Icon::Edit, tr("图片工具", "Photo tools"), false);
                popup(ui, &tools, |ui| context(ui, &mut self.cmd));
                if icon(
                    ui,
                    Icon::Info,
                    tr("图片信息  I", "Photo information  I"),
                    false,
                )
                .clicked()
                {
                    self.cmd = Some(Info)
                }
                if icon(
                    ui,
                    Icon::Heart,
                    tr("收藏", "Favorite"),
                    self.opts.stars.contains(&it.path),
                )
                .clicked()
                {
                    self.cmd = Some(Star)
                }
                ui.separator();
                controls::wheel_menu(ui, &mut self.opts.wheel);
            });
        });
        let (r, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), ui.available_height() - 54.),
            Sense::click_and_drag(),
        );
        let p = ui.painter_at(r);
        p.rect_filled(
            r,
            theme.radius(),
            if theme == Theme::Paper {
                Color32::from_rgb(237, 237, 234)
            } else {
                Color32::from_rgb(10, 11, 12)
            },
        );
        let mut size = vec2(it.w.max(1) as _, it.h.max(1) as _);
        if self.angle % 2 != 0 {
            size = vec2(size.y, size.x)
        }
        let fit = (r.width() / size.x).min(r.height() / size.y);
        let zoom = if self.zoom == 0. { fit } else { self.zoom };
        let mut turn = 0;
        if ui.is_enabled()
            && !ui.memory(|m| m.any_popup_open())
            && ui.input(|i| i.pointer.hover_pos().is_none_or(|pt| r.contains(pt)))
        {
            let navigate = self.opts.wheel == wheel::Action::Navigate;
            if navigate {
                turn = ui.input(|i| self.wheel.steps(&i.events, i.time, false));
            }
            let delta = ui.input(|i| {
                i.zoom_delta().ln() * 200.
                    + if navigate {
                        0.
                    } else {
                        i.smooth_scroll_delta.y
                    }
            });
            if delta != 0. {
                self.zoom =
                    (zoom * (delta * 0.005).exp()).clamp(fit.min(1.) * 0.1, fit.max(1.) * 24.);
                let point = response.hover_pos().unwrap_or(r.center()) - r.center();
                self.pan = point - (point - self.pan) * (self.zoom / zoom);
            }
            if response.double_clicked() {
                self.cmd = Some(Full);
            }
        }
        if response.dragged() {
            self.pan += response.drag_delta();
        }
        let zoom = if self.zoom == 0. { fit } else { self.zoom };
        let bound = (size * zoom - r.size()).max(Vec2::ZERO) * 0.5;
        self.pan = self.pan.clamp(-bound, bound);
        if !self.player_started {
            self.player = animation::Player::new(ui.ctx(), it);
            self.player_started = true;
        }
        let animated = self
            .player
            .as_mut()
            .and_then(|p| p.tick(ui.ctx(), Instant::now()));
        if let Some(player) = self.player.as_mut() {
            player.apply_autoplay(self.opts.autoplay);
        }
        let full = animated.map(Ok).or_else(|| self.loader.get(&it.path, true));
        let pending = full.is_none();
        // Keep the next two directions warm for sequential viewing.
        if !pending && self.order.len() > 1 {
            for j in [
                (pos + 1) % self.order.len(),
                (pos + self.order.len() - 1) % self.order.len(),
            ] {
                let adj = &self.items[self.order[j]];
                if u64::from(adj.w) * u64::from(adj.h) <= 15_000_000 {
                    let _ = self.loader.get(&adj.path, true);
                }
            }
        }
        let tex = full.or_else(|| self.loader.get(&it.path, false));
        match tex {
            Some(Ok(t)) => {
                let rect = Rect::from_center_size(
                    r.center() + self.pan,
                    vec2(it.w as _, it.h as _) * zoom,
                );
                let mut mesh = Mesh::with_texture(t.id());
                mesh.add_rect_with_uv(
                    rect,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                mesh.rotate(
                    emath::Rot2::from_angle(self.angle as f32 * std::f32::consts::FRAC_PI_2),
                    rect.center(),
                );
                p.add(mesh);
            }
            Some(Err(e)) => {
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    fmt_tr!("无法显示图片\n{e}", "Cannot display image\n{e}"),
                    FontId::proportional(15.),
                    theme.fg(),
                );
            }
            None => {}
        }
        let mut overlay = ui.new_child(UiBuilder::new().max_rect(r));
        if pending {
            overlay.put(
                Rect::from_center_size(r.center(), Vec2::splat(36.)),
                Spinner::new(),
            );
        }
        response.context_menu(|ui| context(ui, &mut self.cmd));

        if response.hovered()
            || r.contains(ui.input(|i| i.pointer.hover_pos().unwrap_or(Pos2::ZERO)))
        {
            for (x, c, which) in [
                (r.left() + 27., Prev, Icon::Back),
                (r.right() - 27., Next, Icon::Next),
            ] {
                let area = Rect::from_center_size(pos2(x, r.center().y), Vec2::splat(38.));
                let b = overlay
                    .interact(area, ui.id().with(format!("{c:?}")), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                p.circle_filled(
                    area.center(),
                    18.,
                    Color32::from_black_alpha(if b.hovered() { 170 } else { 100 }),
                );
                controls::draw(&p, area.shrink(7.), which, WHITE);
                if b.clicked() {
                    self.cmd = Some(c);
                }
            }
        }
        ui.horizontal(|ui| {
            ui.set_height(38.);
            ui.spacing_mut().item_spacing.x = 4.;
            if icon(
                ui,
                if self.play { Icon::Pause } else { Icon::Play },
                tr("幻灯片  空格", "Slideshow  Space"),
                self.play,
            )
            .clicked()
            {
                self.cmd = Some(Play);
            }
            if let Some(player) = &mut self.player {
                if player.active() {
                    let label = if player.paused() {
                        tr("继续动图", "Resume")
                    } else {
                        tr("暂停动图", "Pause")
                    };
                    if ui.button(label).clicked() {
                        player.toggle(Instant::now());
                        ui.ctx().request_repaint();
                    }
                } else if let Some(error) = &player.error {
                    ui.label(tr("静态预览", "Still preview"))
                        .on_hover_text(error);
                }
            }
            if icon(
                ui,
                Icon::Rotate,
                tr("顺时针旋转", "Rotate clockwise"),
                false,
            )
            .clicked()
            {
                self.angle = (self.angle + 1) % 4;
                self.zoom = 0.;
            }
            ui.separator();
            if icon(ui, Icon::Minus, tr("缩小", "Zoom out"), false).clicked() {
                self.zoom = (zoom / 1.25).max(fit.min(1.) * 0.1);
            }
            if ui
                .add(
                    Button::new(format!("{:.0}%", zoom * ui.ctx().pixels_per_point() * 100.))
                        .frame(false),
                )
                .on_hover_text(tr("原始像素", "Actual size"))
                .clicked()
            {
                self.zoom = 1. / ui.ctx().pixels_per_point();
            }
            if icon(ui, Icon::Plus, tr("放大", "Zoom in"), false).clicked() {
                self.zoom = (zoom * 1.25).min(fit.max(1.) * 24.);
            }
            if icon(ui, Icon::Fit, tr("适应窗口", "Fit to window"), false).clicked() {
                self.zoom = 0.;
                self.pan = Vec2::ZERO;
            }
            ui.add_space(12.);
            if !narrow && self.player.is_none() {
                ui.label(
                    RichText::new(format!("{} × {}", it.w, it.h))
                        .color(muted)
                        .size(13.),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}  {}", it.timestamp(), it.origin()))
                        .size(13.)
                        .color(muted),
                );
                if narrow && self.player.is_some() {
                    return;
                }
                ui.add_space(10.);
                ui.label(it.location().chars().take(10).collect::<String>());
            });
        });
        if turn != 0 {
            self.step(-(turn as isize));
            ui.ctx().request_repaint();
        }
    }
    pub fn keys(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
        // Modifier keys can be released before the frame containing the keypress.
        let m = ctx.input(|i| {
            i.events
                .iter()
                .find_map(|e| match e {
                    Event::Key {
                        pressed: true,
                        modifiers,
                        ..
                    } => Some(*modifiers),
                    _ => None,
                })
                .unwrap_or(i.modifiers)
        });
        if m.command && key(Key::A) && self.current.is_none() {
            self.select_mode = true;
            self.selected.extend(&self.order);
        }
        if m.command && key(Key::C)
            || ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy)))
        {
            self.cmd = Some(Copy);
            return;
        }
        if m.command && m.alt && key(Key::P) {
            self.cmd = Some(Edit(Op::Crop));
            return;
        }
        if m.command && m.shift && key(Key::O) {
            self.cmd = Some(Folder);
            return;
        }
        for (k, c) in if m.command {
            vec![
                (Key::O, Open),
                (Key::P, Edit(Op::Print)),
                (Key::M, Batch(Op::Convert)),
                (Key::N, Batch(Op::Rename)),
                (Key::E, Edit(Op::Resize)),
                (Key::S, Edit(Op::Save)),
            ]
        } else {
            vec![
                (Key::Escape, Close),
                (Key::F11, Full),
                (Key::F5, Refresh),
                (Key::T, Top),
                (Key::F1, Help),
                (Key::F2, Edit(Op::Rename)),
                (Key::I, Info),
                (Key::Delete, Delete),
                (Key::ArrowLeft, Prev),
                (Key::ArrowRight, Next),
                (Key::Space, Play),
            ]
        } {
            if key(k) {
                self.cmd = Some(c);
                break;
            }
        }
    }
}
