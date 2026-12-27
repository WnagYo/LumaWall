use super::*;
use Cmd::*;
use controls::Icon;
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
    s.spacing.menu_margin = Margin::same(6);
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
fn menu_icon(cmd: Cmd) -> Icon {
    match cmd {
        Edit(op) | Batch(op) => match op {
            Op::Save => Icon::Save,
            Op::Convert => Icon::Convert,
            Op::Adjust => Icon::Adjust,
            Op::Crop => Icon::Crop,
            Op::Resize => Icon::Resize,
            Op::Rename => Icon::Rename,
            Op::Watermark => Icon::Sticker,
            Op::Text => Icon::Text,
            Op::Auto => Icon::Rotate,
            Op::Print => Icon::Print,
        },
        Default | Other => Icon::External,
        Open | Demo => Icon::Image,
        Folder | Reveal => Icon::Folder,
        Wall => Icon::Grid,
        Settings => Icon::Settings,
        Info => Icon::Info,
        Albums => Icon::Album,
        Mark => Icon::Label,
        Filter => Icon::Funnel,
        Similar => Icon::Similar,
        Explore => Icon::Compass,
        Updates => Icon::Save,
        Bindings => Icon::Settings,
        Compare => Icon::Compare,
        Duplicates => Icon::Copy,
        Help => Icon::Help,
        Delete => Icon::Trash,
        Copy => Icon::Copy,
        Top => Icon::Top,
        Wallpaper => Icon::Monitor,
        SystemPrint => Icon::Print,
        _ => Icon::More,
    }
}

fn rule(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(252., 9.), Sense::hover());
    ui.painter().hline(
        r.shrink(8.).x_range(),
        r.center().y,
        ui.visuals().window_stroke,
    );
}
fn menu(ui: &mut Ui, cmd: &mut Option<Cmd>, features: Features, rows: &[(&str, &str, Cmd)]) {
    ui.spacing_mut().item_spacing.y = 0.;
    ui.set_width(252.);
    let h = ((ui.ctx().screen_rect().height() - 76.) / 17.)
        .clamp(24., 32.)
        .floor();
    let bindings = ui
        .ctx()
        .data(|data| data.get_temp::<bindings::Bindings>(Id::new("shortcuts")))
        .unwrap_or_default();
    for &(s, k, c) in rows {
        if !features.allows(c) {
            continue;
        }
        let k = bindings.hint(c).unwrap_or(k);
        if s.is_empty() {
            rule(ui);
            continue;
        }
        let (r, res) = ui.allocate_exact_size(vec2(252., h), Sense::click());
        let res = res.on_hover_cursor(CursorIcon::PointingHand);
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), s));
        let v = ui.visuals();
        let p = ui.painter();
        let muted = if v.dark_mode {
            Color32::from_gray(182)
        } else {
            Color32::from_gray(100)
        };
        let color = if c == Delete {
            if v.dark_mode {
                Color32::from_rgb(255, 142, 133)
            } else {
                Color32::from_rgb(182, 57, 46)
            }
        } else {
            v.text_color()
        };
        if res.hovered() || res.has_focus() {
            p.rect_filled(r, 7, v.selection.stroke.color.gamma_multiply(0.14));
        }
        let left = r.left_center();
        controls::draw(
            p,
            Rect::from_center_size(left + vec2(20., 0.), Vec2::splat(17.)),
            menu_icon(c),
            if c == Delete { color } else { muted },
        );
        p.text(
            left + vec2(40., 0.),
            Align2::LEFT_CENTER,
            s,
            FontId::proportional(13.5),
            color,
        );
        p.text(
            r.right_center() - vec2(11., 0.),
            Align2::RIGHT_CENTER,
            k,
            FontId::proportional(12.),
            muted,
        );
        if res.clicked() {
            *cmd = Some(c);
            ui.close_menu();
            ui.memory_mut(|m| m.close_popup());
        }
    }
}
pub(super) fn batch(ui: &mut Ui, cmd: &mut Option<Cmd>) {
    menu(
        ui,
        cmd,
        Features::default(),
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
pub(super) fn more(ui: &mut Ui, cmd: &mut Option<Cmd>, top: bool, features: Features) {
    menu(
        ui,
        cmd,
        features,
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
            (tr("探索", "Explore"), "Ctrl+J", Explore),
            (tr("评分与标记", "Rate & label"), "L", Mark),
            (tr("我的相册", "Albums"), "A", Albums),
            (tr("智能筛选", "Filters"), "S", Filter),
            (tr("相似图片", "Similar photos"), "", Similar),
            (tr("双图对比", "Compare photos"), "C", Compare),
            (tr("查找重复图片", "Find duplicates"), "Ctrl+D", Duplicates),
            #[cfg(windows)]
            (tr("格式关联与默认应用", "File associations"), "", Default),
        ],
    );
    rule(ui);
    ui.menu_button(tr("批量处理", "Batch tools"), |ui| batch(ui, cmd));
    rule(ui);
    menu(
        ui,
        cmd,
        features,
        &[
            (tr("设置…", "Settings…"), "", Settings),
            (tr("检查更新", "Check for updates"), "", Updates),
            (tr("帮助与快捷键", "Help and shortcuts"), "F1", Help),
        ],
    );
}
pub(super) fn context(ui: &mut Ui, cmd: &mut Option<Cmd>, features: Features) {
    menu(
        ui,
        cmd,
        features,
        &[
            (tr("复制", "Copy"), "Ctrl+C", Copy),
            (tr("评分与标记", "Rate & label"), "L", Mark),
            (tr("另存为…", "Save as…"), "Ctrl+S", Edit(Op::Save)),
            (tr("重命名…", "Rename…"), "F2", Edit(Op::Rename)),
            ("", "", Close),
            (tr("图片美化", "Adjust colors"), "", Edit(Op::Adjust)),
            (tr("裁剪…", "Crop…"), "Ctrl+Alt+P", Edit(Op::Crop)),
            (tr("格式转换…", "Convert…"), "", Edit(Op::Convert)),
            (tr("修改图片尺寸…", "Resize…"), "Ctrl+E", Edit(Op::Resize)),
            ("", "", Close),
            (tr("高级打印", "Advanced print"), "Ctrl+P", Edit(Op::Print)),
            (tr("系统打印", "System print"), "", SystemPrint),
            ("", "", Close),
            #[cfg(windows)]
            (tr("设为桌面背景", "Set as wallpaper"), "", Wallpaper),
            (tr("使用其他软件打开", "Open with…"), "", Other),
            (tr("打开图片…", "Open image…"), "Ctrl+O", Open),
            (tr("打开图片所在位置", "Show in folder"), "", Reveal),
            ("", "", Close),
            (tr("图片信息", "Photo information"), "I", Info),
            (tr("设置…", "Settings…"), "", Settings),
            ("", "", Close),
            (tr("删除", "Delete"), "Del", Delete),
        ],
    );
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
fn shade(p: &Painter, r: Rect, radius: u8) {
    let mut mesh = Mesh::default();
    let bottom = r.bottom() - (radius as f32).max(1.);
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
            sw: radius,
            se: radius,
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
        let caption = if paper && self.opts.meta { 47. } else { 0. };
        let style = self
            .opts
            .cards
            .unwrap_or_else(|| cards::Cards::theme(theme));
        self.wall.configure(style.gap as f32, caption);
        let area = self.gallery_chrome(ui);
        let area = self.timeline_rail(ui, area);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child.set_clip_rect(area);
        let ui = &mut child;
        let height = area.height();
        if self.order.is_empty() {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::centered_and_justified(Direction::TopDown),
                |ui| {
                    ui.label(if self.loading.is_some() {
                        tr("正在读取图片…", "Loading photos…")
                    } else if !self.search.is_empty() || self.desk.filter.active() {
                        tr("没有匹配的照片", "No matching photos")
                    } else if self.desk.album.is_some() {
                        tr("相册暂无可用照片", "No available photos in this album")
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
                .drag_to_scroll(!self.select_mode)
                .auto_shrink([false, false])
                .max_height(height)
                .show_viewport(ui, |ui, viewport| {
                    let width = ui.available_width() - if edge { 0. } else { 3. };
                    let sizes = self.order.iter().map(|&i| {
                        let it = &self.items[i];
                        if self.library.book.note(&it.path).rotation % 2 == 1 {
                            (it.h, it.w)
                        } else {
                            (it.w, it.h)
                        }
                    });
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
                    self.wall_position(ui, viewport, offset);
                    let rects = &self.wall.rects;
                    ui.set_min_height(
                        self.wall
                            .sections
                            .last()
                            .map_or(self.wall.height, |s| self.wall.height.max(s.y + height)),
                    );
                    let mut open = None;
                    let mut star = None;
                    for &idx in self.wall.visible(viewport.top(), viewport.bottom()) {
                        let rect = &rects[idx];
                        let id = self.order[idx];
                        let r = rect.translate(offset);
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
                        p.rect_filled(r, style.radius, theme.panel());
                        match self.loader.get(&it.path, false) {
                            Some(Ok(tex)) if self.library.book.note(&it.path).rotation != 0 => {
                                viewer_tools::photo_mesh(
                                    &p,
                                    tex.id(),
                                    r.center(),
                                    r.size(),
                                    self.library.book.note(&it.path).rotation,
                                )
                            }
                            Some(Ok(tex)) => Image::new(&tex)
                                .fit_to_exact_size(r.size())
                                .corner_radius(style.radius)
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
                                shade(&p, r, style.radius);
                            }
                            let x = r.left() + if paper { 1. } else { 13. };
                            let y = if paper {
                                r.bottom() + 43.
                            } else {
                                r.bottom() - 10.
                            };
                            let font = title_font(style.title as f32);
                            let width = r.width() - if paper { 2. } else { 26. };
                            let info = if it.source == "拍摄" {
                                it.timestamp().to_owned()
                            } else {
                                format!("{}  {}", it.timestamp(), it.origin())
                            };
                            chrome::single_line(
                                &p,
                                pos2(x, y - 29.),
                                width,
                                it.location(),
                                font,
                                if paper { theme.fg() } else { WHITE },
                            );
                            chrome::single_line(
                                &p,
                                pos2(x, y - 8.),
                                width,
                                &info,
                                FontId::proportional((width / 12.).clamp(11., 12.)),
                                if paper {
                                    muted
                                } else {
                                    Color32::from_gray(226)
                                },
                            );
                        }
                        if selected || ((self.select_mode || hover) && r.height() > 68.) {
                            let text = format!("{:02}", idx + 1);
                            let chip = Rect::from_min_size(
                                r.min + vec2(9., 9.),
                                vec2(
                                    if selected {
                                        24.
                                    } else {
                                        15. + text.len() as f32 * 8.
                                    },
                                    24.,
                                ),
                            );
                            p.rect_filled(
                                chip,
                                7,
                                if selected {
                                    accent
                                } else {
                                    Color32::from_black_alpha(140)
                                },
                            );
                            if selected {
                                controls::draw(&p, chip.shrink(3.), Icon::Check, theme.surface());
                            } else {
                                p.text(
                                    chip.center(),
                                    Align2::CENTER_CENTER,
                                    text,
                                    FontId::proportional(13.),
                                    WHITE,
                                );
                            }
                        }
                        let fav = self.opts.stars.contains(&it.path);
                        let heart =
                            Rect::from_min_size(r.right_top() + vec2(-40., 7.), vec2(33., 31.));
                        if self.opts.display.features.favorites && (fav || hover) {
                            p.circle_filled(heart.center(), 15., Color32::from_black_alpha(130));
                            controls::draw(
                                &p,
                                Rect::from_center_size(heart.center(), Vec2::splat(18.)),
                                Icon::Heart,
                                if fav { Color32::LIGHT_RED } else { WHITE },
                            );
                        }
                        if selected || hover {
                            if self.opts.display.features.ratings {
                                organize::badge(&p, r, self.library.book.note(&it.path));
                            }
                            p.rect_stroke(
                                r,
                                style.radius,
                                Stroke::new(2_f32, if selected { accent } else { WHITE }),
                                StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            let mods = ui.input(|i| i.modifiers);
                            if self.opts.display.features.favorites
                                && !self.select_mode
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
                            if !self.selected.contains(&id) {
                                self.selected.clear();
                            }
                            self.anchor = Some(id);
                        }
                        response.context_menu(|ui| {
                            context(ui, &mut self.cmd, self.opts.display.features)
                        });
                        if hover && r.height() <= 58. {
                            response.on_hover_text(format!(
                                "{}  ·  {}  {}",
                                name(&it.path),
                                it.location(),
                                it.timestamp()
                            ));
                        }
                    }
                    if self.select_mode {
                        self.marquee.update(
                            ui,
                            offset,
                            &self.wall,
                            &self.order,
                            &mut self.selected,
                            accent,
                        );
                    }
                    self.reveal = false;
                    if let Some(id) = open {
                        self.view(id);
                    }
                    if let Some(path) = star {
                        self.toggle_favorite(&path);
                    }
                });
        }
    }

    pub fn viewer(&mut self, ui: &mut Ui) {
        let theme = self.opts.theme;
        let auto_hide = self.opts.auto_hide_bars;
        let photo = ui.id().with("photo");
        let mut canvas = ui.max_rect();
        let panel = self.details.then(|| {
            let mut panel = canvas;
            panel.min.x = panel.right() - (panel.width() * 0.27).clamp(278., 330.);
            canvas.max.x = panel.min.x;
            panel
        });
        let (hit, r, strip) = self.layout_film(ui, canvas, photo);
        let interactive = ui.is_enabled()
            && !ui.memory(|m| m.any_popup_open())
            && ui.input(|i| i.pointer.hover_pos().is_none_or(|pt| hit.contains(pt)));
        let navigate = self.opts.wheel == wheel::Action::Navigate;
        if interactive && navigate {
            let turn = ui.input(|i| self.paging.pages(&i.events, i.time));
            if turn != 0 {
                self.browse(turn);
                ui.ctx().request_repaint();
            }
        }
        // Resolve the current item after the wheel, before scheduling any
        // textures or drawing the header, metadata, navigator and filmstrip.
        let id = self.current.unwrap();
        let pos = self.order.iter().position(|&v| v == id).unwrap_or(0);
        if let Some(panel) = panel {
            self.details_panel(ui, panel, id);
        }
        let idle = self.hide_pointer(ui, hit);
        let it = &self.items[id];
        let response = ui.interact(hit, photo, Sense::click_and_drag());
        let p = ui.painter_at(r);
        let tools = self.opts.display.tools;
        if tools.background == display::Backdrop::Checks {
            viewer_tools::checker(&p, r, 15.);
        } else {
            let tone = if tools.background == display::Backdrop::Adaptive {
                self.loader.tone(&it.path)
            } else {
                None
            };
            p.rect_filled(
                r,
                0,
                viewer_tools::solid(tools.background, theme, tools.custom, tone),
            );
        }
        let mut size = vec2(it.w.max(1) as _, it.h.max(1) as _);
        if self.angle % 2 != 0 {
            size = vec2(size.y, size.x)
        }
        let fit = (r.width() / size.x).min(r.height() / size.y);
        let mode = if self.motion.fitted {
            Scale::Fit
        } else {
            self.opts.display.scale
        };
        let natural = mode.factor(size, r.size(), ui.ctx().pixels_per_point());
        if !self.motion.positioned && self.zoom == 0. {
            self.motion.positioned = true;
            if mode == Scale::Width {
                self.pan.y = ((size.y * natural - r.height()) * 0.5).max(0.);
            }
        }
        let zoom = if self.zoom == 0. { natural } else { self.zoom };
        if interactive {
            let delta = ui.input(|i| {
                i.zoom_delta().ln() * 200.
                    + if navigate {
                        0.
                    } else {
                        i.smooth_scroll_delta.y
                    }
            });
            if delta != 0. {
                let point = response.hover_pos().unwrap_or(r.center()) - r.center();
                self.scale_by(zoom, (delta * 0.005).exp(), fit, point);
            }
            if response.double_clicked() {
                if self.opts.display.double_zoom {
                    let actual = 1. / ui.ctx().pixels_per_point();
                    self.motion.target = None;
                    if (zoom - actual).abs() < 0.001 {
                        self.motion.fitted = true;
                        self.zoom = 0.;
                        self.pan = Vec2::ZERO;
                    } else {
                        let pt = response.hover_pos().unwrap_or(r.center()) - r.center();
                        self.pan = pt - (pt - self.pan) * (actual / zoom);
                        self.zoom = actual;
                    }
                } else {
                    self.cmd = Some(Full)
                }
            }
        }
        self.animate_zoom(ui.ctx());
        if response.dragged() {
            self.pan += response.drag_delta();
        }
        let it = &self.items[id];
        let zoom = if self.zoom == 0. { natural } else { self.zoom };
        let bound = (size * zoom - r.size()).max(Vec2::ZERO) * 0.5;
        self.pan = self.pan.clamp(-bound, bound);
        let navigator = if tools.map {
            viewer_tools::Navigator::layout(hit, r, size * zoom)
        } else {
            None
        };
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
        let delay = if tools.prefetch {
            self.pace.delay()
        } else {
            Duration::ZERO
        };
        let full = animated.map(Ok).or_else(|| {
            if delay.is_zero() {
                self.loader.get(&it.path, true)
            } else {
                ui.ctx().request_repaint_after(delay);
                self.loader.loaded(&it.path)
            }
        });
        let pending = full.is_none();
        if !pending && delay.is_zero() && self.opts.display.tools.prefetch {
            ahead::prefetch(
                &mut self.loader,
                &self.items,
                &self.order,
                pos,
                self.opts.cycle,
                &self.pace,
                self.direction,
            );
        }
        let tex = full.or_else(|| {
            if !delay.is_zero() || matches!(extra::kind(&it.path), Some(extra::Kind::Raw)) {
                self.loader
                    .get(&it.path, false)
                    .and_then(Result::ok)
                    .map(Ok)
            } else {
                self.loader.preview(&it.path)
            }
        });
        match tex {
            Some(Ok(t)) => {
                if let Some(map) = navigator.as_ref() {
                    if map.interact(ui, &mut self.pan, bound) {
                        self.motion.target = None;
                    }
                }
                viewer_tools::photo_mesh(
                    &p,
                    t.id(),
                    r.center() + self.pan,
                    size * zoom,
                    self.angle,
                );
                if let Some(map) = navigator.as_ref() {
                    map.paint(&p, t.id(), self.angle, self.pan, r);
                }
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
        if pending && self.loader.preview(&it.path).is_none() {
            overlay.put(
                Rect::from_center_size(r.center(), Vec2::splat(36.)),
                Spinner::new(),
            );
        }
        // Slow reads should never look like an ignored scroll. Keep the
        // normal full-image view unobstructed on cache hits.
        if self.paging.pending != 0
            || (pending && self.tick.elapsed() >= Duration::from_millis(120))
        {
            let text = if self.paging.pending != 0 {
                if self.paging.pending > 0 {
                    tr("正在查找下一张…", "Finding next photo…").to_owned()
                } else {
                    tr("正在查找上一张…", "Finding previous photo…").to_owned()
                }
            } else {
                format!(
                    "{} / {}    ·    {}",
                    pos + 1,
                    self.order.len(),
                    it.display_name()
                )
            };
            let mut job =
                text::LayoutJob::simple_singleline(text, FontId::proportional(13.), Color32::WHITE);
            job.wrap = text::TextWrapping::truncate_at_width((hit.width() - 50.).clamp(80., 420.));
            let galley = p.layout_job(job);
            let rect = Rect::from_center_size(
                hit.center_bottom() - vec2(0., 36.),
                galley.size() + vec2(28., 16.),
            );
            p.rect_filled(rect, 12, Color32::from_black_alpha(175));
            p.galley(rect.min + vec2(14., 8.), galley, Color32::WHITE);
        } else if pending {
            ui.ctx().request_repaint_after(
                Duration::from_millis(120).saturating_sub(self.tick.elapsed()),
            );
        }
        response.context_menu(|ui| context(ui, &mut self.cmd, self.opts.display.features));

        if let Some(mouse) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|pt| !idle && hit.contains(*pt))
        {
            for (x, c, which) in [
                (r.left() + 27., Prev, Icon::Back),
                (r.right() - 27., Next, Icon::Next),
            ] {
                if (mouse.x - x).abs() > 65. {
                    continue;
                }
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
        if let Some(mut bar) = self.bars.bar(ui, true, auto_hide, theme, 0.) {
            self.viewer_header(&mut bar, id, pos);
        }
        let inset = strip
            .filter(|_| tools.strip == display::StripMode::Pinned)
            .map_or(0., |r| r.height());
        if let Some(mut bar) = self.bars.bar(ui, false, auto_hide, theme, inset) {
            self.viewer_footer(&mut bar, id, zoom, fit);
        }
        if let Some(area) = strip {
            self.filmstrip(ui, area, pos);
        }
    }
    pub fn keys(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() || ctx.memory(|m| m.any_popup_open()) {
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
        if !m.command && !m.alt {
            if let Some(cmd) = self
                .opts
                .bindings
                .lookup(ctx, self.current.is_some())
                .filter(|&c| self.opts.display.features.allows(c))
            {
                self.cmd = Some(cmd);
                return;
            }
        }
        if self.current.is_some() && !m.command && !m.alt && key(Key::F) {
            use display::StripMode;
            let mode = &mut self.opts.display.tools.strip;
            *mode = if *mode == StripMode::Pinned {
                StripMode::Auto
            } else {
                StripMode::Pinned
            };
            ctx.request_repaint();
            return;
        }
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
                (Key::D, Duplicates),
                (Key::J, Explore),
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
                (Key::F1, Help),
                (Key::F2, Edit(Op::Rename)),
                (Key::Delete, Delete),
                (Key::ArrowLeft, Prev),
                (Key::ArrowRight, Next),
                (Key::Space, Play),
            ]
        } {
            if key(k) && self.opts.display.features.allows(c) {
                self.cmd = Some(c);
                break;
            }
        }
    }
}
