use super::*;
use Cmd::*;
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
    ctx.set_fonts(fonts);
    let mut s = (*ctx.style()).clone();
    s.visuals = Visuals::dark();
    s.visuals.panel_fill = BG;
    s.visuals.window_fill = PANEL;
    s.visuals.extreme_bg_color = BG;
    s.visuals.override_text_color = Some(WHITE);
    s.visuals.selection.bg_fill = Color32::from_rgb(90, 73, 162);
    s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(43, 39, 67);
    s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(72, 61, 113);
    s.visuals.widgets.active.weak_bg_fill = Color32::from_rgb(90, 73, 162);
    s.spacing.button_padding = vec2(11., 7.);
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
        s.text_styles.insert(ts, FontId::proportional(15.));
    }
    ctx.set_style(s);
}

pub fn primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(Button::new(RichText::new(text).color(BG).strong()).fill(ACCENT))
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
        }
    }
}
fn batch(ui: &mut Ui, cmd: &mut Option<Cmd>) {
    menu(
        ui,
        cmd,
        &[
            ("批量图片转换", "Ctrl+M", Batch(Op::Convert)),
            ("批量重命名", "Ctrl+N", Batch(Op::Rename)),
            ("批量添加水印", "", Batch(Op::Watermark)),
            ("批量添加文字", "", Batch(Op::Text)),
            ("批量照片转正", "", Batch(Op::Auto)),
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
                    "取消窗口置顶"
                } else {
                    "窗口始终最前端显示"
                },
                "T",
                Top,
            ),
            ("打开图片…", "Ctrl+O", Open),
            ("打开图片管理器", "", Wall),
            ("打开文件夹…", "Ctrl+Shift+O", Folder),
            ("示例画廊", "", Demo),
            #[cfg(windows)]
            ("设为默认看图工具", "", Default),
        ],
    );
    ui.separator();
    batch(ui, cmd);
    ui.separator();
    menu(
        ui,
        cmd,
        &[("设置…", "", Settings), ("帮助与快捷键", "F1", Help)],
    );
}
fn context(ui: &mut Ui, cmd: &mut Option<Cmd>) {
    menu(
        ui,
        cmd,
        &[
            ("高级打印", "Ctrl+P", Edit(Op::Print)),
            ("系统打印", "", SystemPrint),
            ("图片美化", "", Edit(Op::Adjust)),
            ("复制", "Ctrl+C", Copy),
            ("图片另存为…", "Ctrl+S", Edit(Op::Save)),
            ("删除", "Del", Delete),
            ("裁剪…", "Ctrl+Alt+P", Edit(Op::Crop)),
            ("格式转换…", "", Edit(Op::Convert)),
            ("修改图片尺寸…", "Ctrl+E", Edit(Op::Resize)),
            ("重命名…", "F2", Edit(Op::Rename)),
            ("", "", Close),
            #[cfg(windows)]
            ("设为桌面背景", "", Wallpaper),
            ("使用其他软件打开", "", Other),
            ("打开新的图片…", "Ctrl+O", Open),
            ("打开图片所在位置", "", Reveal),
            ("", "", Close),
            ("图片信息", "I", Info),
            ("设置…", "", Settings),
        ],
    );
}
fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
    let center = r.center();
    for i in 0..6 {
        let rotate = emath::Rot2::from_angle(std::f32::consts::TAU * i as f32 / 6.);
        let pts = [vec2(-8., -14.), vec2(7., -14.), vec2(-2., -4.)].map(|v| center + rotate * v);
        ui.painter().add(Shape::convex_polygon(
            pts.to_vec(),
            Color32::from_rgb(255, 95 + 17 * i, 66 + 9 * i),
            Stroke::NONE,
        ));
    }
    ui.label(RichText::new("映廊").size(22.).strong());
    ui.label(RichText::new("LumaWall").size(17.).color(ACCENT).strong());
}
fn shade(p: &Painter, r: Rect) {
    let mut mesh = Mesh::default();
    let bottom = r.bottom() - 7.;
    let top = (bottom - 110.).max(r.top());
    for (y, a) in [(top, 0), (top + (bottom - top) * 0.55, 125), (bottom, 222)] {
        for x in [r.left(), r.right()] {
            mesh.colored_vertex(pos2(x, y), Color32::from_rgba_unmultiplied(16, 10, 43, a));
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
        Color32::from_rgba_unmultiplied(16, 10, 43, 222),
    );
}
impl Gallery {
    pub fn wall(&mut self, ui: &mut Ui) {
        let narrow = ui.available_width() < 940.;
        ui.horizontal(|ui| {
            ui.set_height(41.);
            logo(ui);
            ui.add_space(18.);
            ui.spacing_mut().item_spacing.x = 12.;
            for (i, label) in ["照片墙", "我的收藏"].iter().enumerate() {
                let active = self.starred == (i == 1);
                let r = ui.add(
                    Button::new(RichText::new(*label).size(16.).color(if active {
                        ACCENT
                    } else {
                        MUTED
                    }))
                    .frame(false),
                );
                if active {
                    ui.painter().line_segment(
                        [
                            r.rect.left_bottom() + vec2(12., 1.),
                            r.rect.right_bottom() - vec2(12., -1.),
                        ],
                        Stroke::new(2_f32, ACCENT),
                    );
                }
                if r.clicked() {
                    self.starred = i == 1;
                    self.filter();
                    self.selected.clear();
                    self.anchor = None;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("•••", |ui| more(ui, &mut self.cmd, self.top));
                if primary(ui, "＋  打开文件夹").clicked() {
                    self.cmd = Some(Folder)
                }
                if ui.button("打开图片").clicked() {
                    self.cmd = Some(Open)
                }
                if !narrow {
                    Frame::NONE
                        .fill(PANEL)
                        .corner_radius(9)
                        .inner_margin(Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            if ui
                                .add(
                                    TextEdit::singleline(&mut self.search)
                                        .frame(false)
                                        .desired_width(182.)
                                        .hint_text("搜索地点、日期或文件名"),
                                )
                                .changed()
                            {
                                self.filter();
                                self.selected.clear();
                                self.anchor = None;
                            }
                        });
                }
            });
        });
        ui.add_space(3.);
        ui.horizontal(|ui| {
            ui.set_height(34.);
            let title = if self.starred {
                "我的收藏".into()
            } else {
                name(&self.opts.folder)
            };
            ui.label(
                RichText::new(
                    title
                        .chars()
                        .take(if narrow { 8 } else { 19 })
                        .collect::<String>(),
                )
                .size(18.)
                .strong(),
            )
            .on_hover_text(self.opts.folder.display().to_string());
            ui.label(RichText::new(format!("{} 张", self.order.len())).color(MUTED));
            if self.loading.is_some() {
                ui.spinner();
            }
            if !self.selected.is_empty() {
                ui.colored_label(ACCENT, format!("已选 {}", self.selected.len()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("批量处理", |ui| batch(ui, &mut self.cmd));
                if ui
                    .selectable_label(
                        self.select_mode,
                        if self.select_mode {
                            "取消选择"
                        } else {
                            "多选"
                        },
                    )
                    .clicked()
                {
                    self.select_mode = !self.select_mode;
                    self.selected.clear();
                }
                let prev = self.opts.sort;
                let labels = ["文件名", "时间从新到旧", "时间从旧到新", "地点"];
                ComboBox::from_id_salt("sort")
                    .selected_text(labels[prev])
                    .width(102.)
                    .show_ui(ui, |ui| {
                        for (i, t) in labels.iter().enumerate() {
                            ui.selectable_value(&mut self.opts.sort, i, *t);
                        }
                    });
                if prev != self.opts.sort {
                    self.filter();
                }
                if !narrow {
                    ui.separator();
                    ui.add(
                        Slider::new(&mut self.opts.size, wall::MIN..=wall::MAX).show_value(false),
                    )
                    .on_hover_text("调整照片大小（Ctrl + 滚轮）");
                    ui.label(RichText::new("大小").color(MUTED));
                } else if ui
                    .add(
                        TextEdit::singleline(&mut self.search)
                            .desired_width(100.)
                            .hint_text("搜索"),
                    )
                    .changed()
                {
                    self.filter();
                    self.selected.clear();
                    self.anchor = None;
                }
            });
        });
        let height = (ui.available_height() - 30.).max(100.);
        if self.order.is_empty() {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::centered_and_justified(Direction::TopDown),
                |ui| {
                    ui.label(if self.loading.is_some() {
                        "正在读取图片…"
                    } else if !self.search.is_empty() {
                        "没有匹配的照片"
                    } else if self.starred {
                        "点击照片上的心形图标即可收藏"
                    } else {
                        "将图片或文件夹拖到这里"
                    });
                },
            );
        } else {
            ScrollArea::vertical()
                .id_salt(self.album)
                .auto_shrink([false, false])
                .max_height(height)
                .show_viewport(ui, |ui, viewport| {
                    let width = ui.available_width() - 6.;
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
                        if !viewport.intersects(*rect) {
                            continue;
                        }
                        let it = &self.items[id];
                        let response = ui
                            .interact(r, ui.make_persistent_id(("card", id)), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        let p = ui.painter_at(r);
                        p.rect_filled(r, 9, PANEL);
                        match self.loader.get(&it.path, false) {
                            Some(Ok(tex)) => Image::new(&tex)
                                .fit_to_exact_size(r.size())
                                .corner_radius(9)
                                .paint_at(ui, r),
                            Some(Err(_)) => {
                                p.text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    "无法解码",
                                    FontId::proportional(14.),
                                    MUTED,
                                );
                            }
                            None => {}
                        }
                        let selected = self.selected.contains(&id);
                        let hover = response.hovered();
                        if self.opts.meta && r.height() > 66. {
                            shade(&p, r);
                            let x = r.left() + 13.;
                            let y = r.bottom() - 12.;
                            let mut place = it.place.clone();
                            if p.layout_no_wrap(place.clone(), FontId::proportional(19.), WHITE)
                                .size()
                                .x
                                > r.width() - 24.
                            {
                                place = place
                                    .chars()
                                    .take(((r.width() - 42.) / 18.) as usize)
                                    .collect::<String>()
                                    + "…";
                            }
                            let title = pos2(x, y - 19.);
                            for dx in [0., 0.55] {
                                p.text(
                                    title + vec2(dx, 0.),
                                    Align2::LEFT_BOTTOM,
                                    &place,
                                    FontId::proportional(19.),
                                    WHITE,
                                );
                            }
                            let info = if it.source == "拍摄" {
                                it.time.clone()
                            } else {
                                format!("{}  {}", it.time, it.source)
                            };
                            p.text(
                                pos2(x, y),
                                Align2::LEFT_BOTTOM,
                                info,
                                FontId::proportional(((r.width() - 24.) / 12.).clamp(10., 14.)),
                                Color32::from_rgb(223, 219, 241),
                            );
                        }
                        if (self.opts.meta || selected || hover) && r.height() > 90. {
                            let text = if selected {
                                "✓".to_string()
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
                                    ACCENT
                                } else {
                                    Color32::from_rgba_unmultiplied(15, 10, 39, 177)
                                },
                            );
                            p.text(
                                chip.center(),
                                Align2::CENTER_CENTER,
                                text,
                                FontId::proportional(14.),
                                if selected { BG } else { WHITE },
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
                                9,
                                Stroke::new(2_f32, if selected { ACCENT } else { WHITE }),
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
                        response.on_hover_text(format!(
                            "{}   {} × {}\n{}  ·  {} {}",
                            name(&it.path),
                            it.w,
                            it.h,
                            it.place,
                            it.source,
                            it.time
                        ));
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
            if self.job.is_some() {
                ui.spinner();
                ui.label(&self.progress);
            } else {
                ui.colored_label(
                    MUTED,
                    if self.select_mode {
                        "Shift 连选    Ctrl + A 全选    Esc 取消"
                    } else {
                        "单击看图    右键编辑    Ctrl + 滚轮缩放照片墙"
                    },
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("幻灯片  →").clicked() {
                    self.cmd = Some(Play)
                }
                ui.checkbox(&mut self.opts.meta, "地点与时间");
            });
        });
    }

    pub fn viewer(&mut self, ui: &mut Ui) {
        let id = self.current.unwrap();
        let it = &self.items[id];
        let pos = self.order.iter().position(|&v| v == id).unwrap_or(0);
        ui.horizontal(|ui| {
            ui.set_height(40.);
            if ui.button("←  照片墙").clicked() {
                self.cmd = Some(Wall)
            }
            ui.colored_label(MUTED, format!("{} / {}", pos + 1, self.order.len()));
            ui.label(
                RichText::new(
                    name(&it.path)
                        .chars()
                        .take(if ui.available_width() > 750. { 32 } else { 12 })
                        .collect::<String>(),
                )
                .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("•••", |ui| more(ui, &mut self.cmd, self.top));
                ui.menu_button("图片工具", |ui| context(ui, &mut self.cmd));
                if ui
                    .button(if self.full { "退出全屏" } else { "全屏" })
                    .clicked()
                {
                    self.cmd = Some(Full)
                }
                if ui.button("信息").clicked() {
                    self.cmd = Some(Info)
                }
                if ui
                    .button(if self.opts.stars.contains(&it.path) {
                        "♥"
                    } else {
                        "♡"
                    })
                    .clicked()
                {
                    self.cmd = Some(Star)
                }
            });
        });
        let (r, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), ui.available_height() - 54.),
            Sense::click_and_drag(),
        );
        let p = ui.painter_at(r);
        p.rect_filled(r, 10, Color32::from_rgb(9, 8, 16));
        let mut size = vec2(it.w.max(1) as _, it.h.max(1) as _);
        if self.angle % 2 != 0 {
            size = vec2(size.y, size.x)
        }
        let fit = (r.width() / size.x).min(r.height() / size.y);
        let zoom = if self.zoom == 0. { fit } else { self.zoom };
        let mut turn = 0;
        if response.hovered() {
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
        let full = self.loader.get(&it.path, true);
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
                    format!("无法显示图片\n{e}"),
                    FontId::proportional(15.),
                    WHITE,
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
        for (x, c, label) in [(r.left() + 28., Prev, "←"), (r.right() - 28., Next, "→")] {
            if overlay
                .put(
                    Rect::from_center_size(pos2(x, r.center().y), vec2(40., 52.)),
                    Button::new(RichText::new(label).size(22.))
                        .fill(Color32::from_black_alpha(130)),
                )
                .clicked()
            {
                self.cmd = Some(c);
            }
        }
        ui.horizontal(|ui| {
            ui.colored_label(MUTED, format!("{} × {}", it.w, it.h));
            if ui.button("−").clicked() {
                self.zoom = (zoom / 1.25).max(fit.min(1.) * 0.1);
            }
            if ui
                .button(format!("{:.0}%", zoom * ui.ctx().pixels_per_point() * 100.))
                .on_hover_text("原始像素")
                .clicked()
            {
                self.zoom = 1. / ui.ctx().pixels_per_point();
            }
            if ui.button("＋").clicked() {
                self.zoom = (zoom * 1.25).min(fit.max(1.) * 24.);
            }
            if ui.button("适应").clicked() {
                self.zoom = 0.;
                self.pan = Vec2::ZERO;
            }
            if ui.button("旋转").clicked() {
                self.angle = (self.angle + 1) % 4;
                self.zoom = 0.;
            }
            if ui.button(if self.play { "暂停" } else { "播放" }).clicked() {
                self.cmd = Some(Play)
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(format!("{}  {}", it.time, it.source));
                ui.label(
                    RichText::new(it.place.chars().take(10).collect::<String>()).color(ACCENT),
                );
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
