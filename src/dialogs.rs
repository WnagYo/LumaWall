use super::*;
use photo::OUTPUT;
impl Gallery {
    pub fn dialogs(&mut self, ctx: &Context) {
        let Some(c) = self.dialog else { return };
        if matches!(c, Cmd::Settings | Cmd::Default) {
            self.settings(ctx);
            return;
        }
        if matches!(c, Cmd::Mark | Cmd::Albums | Cmd::Filter) {
            self.desk_ui(ctx, c);
            return;
        }
        if c == Cmd::Explore {
            if let Some(mut browser) = self.explorer.take() {
                if browser.show(ctx, self) {
                    self.explorer = Some(browser);
                }
            } else {
                self.dialog = None;
            }
            return;
        }
        if c == Cmd::Updates {
            self.update_dialog(ctx);
            return;
        }
        if c == Cmd::Bindings {
            if self
                .opts
                .bindings
                .show(ctx, self.opts.theme, self.opts.display.features)
            {
                ctx.data_mut(|data| {
                    data.insert_temp(Id::new("shortcuts"), self.opts.bindings.clone())
                });
                self.opts.save();
                self.dialog = None;
            }
            return;
        }
        if c == Cmd::Similar {
            if let Some(mut scan) = self.similar.take() {
                if scan.show(self, ctx) {
                    self.similar = Some(scan)
                } else {
                    self.dialog = None;
                    self.opts.save();
                }
            }
            return;
        }
        if c == Cmd::Duplicates {
            if let Some(mut scan) = self.duplicates.take() {
                if scan.show(ctx, self) {
                    self.duplicates = Some(scan)
                } else {
                    self.dialog = None;
                }
            }
            return;
        }
        let title = match c {
            Cmd::Help => tr("关于映廊与快捷键", "About LumaWall and shortcuts"),
            Cmd::Delete => tr("移到回收站", "Move to trash"),
            Cmd::Batch(op) | Cmd::Edit(op) => op.label(),
            _ => return,
        };
        let mut open = true;
        let mut finish = false;
        let mut submit = false;
        let mut refresh = false;

        let muted = self.opts.theme.muted();
        let id = self.current.or(self.anchor);
        let frame = Frame::window(&ctx.style())
            .inner_margin(Margin::symmetric(26, 20))
            .corner_radius(16)
            .stroke(Stroke::NONE);
        let modal=Modal::new(Id::new("tools")).frame(frame).show(ctx,|ui|{
            ui.set_width(458.);
            ui.spacing_mut().item_spacing.y=11.;
            ui.horizontal(|ui|{
                ui.label(RichText::new(title).font(ui::title_font(20.)));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if controls::icon(ui,controls::Icon::Close,tr("关闭","Close"),false).clicked(){open=false;}
                });
            });
            ui.separator();
            ScrollArea::vertical().id_salt(format!("{c:?}")).max_height((ctx.screen_rect().height()-198.).max(100.)).show(ui,|ui|{
                ui.set_width(456.);
                match c{
                    Cmd::Help=>{
                        ui.label(RichText::new(format!("{}    {}",tr("映廊  LumaWall","LumaWall"),env!("CARGO_PKG_VERSION"))).font(ui::title_font(15.)));
                        ui.label(tr("单击照片看大图，右键打开图片工具。动图支持暂停和继续。","Click to view a photo. Right-click for tools. Pause or resume animations in the viewer."));
                        Grid::new("keys").num_columns(2).min_col_width(158.).spacing(vec2(20.,9.)).show(ui,|ui|{
                            let features=self.opts.display.features;
                            for (key,label) in [
                                ("← / →",tr("上一张 / 下一张","Previous / next")),
                                ("F11",tr("全屏","Full screen")),
                                (tr("空格","Space"),tr("幻灯片","Slideshow")),
                                ("Esc",tr("返回","Back")),
                                (self.opts.bindings.hint(Cmd::Filter).unwrap(),tr("智能筛选","Filters")),
                                (self.opts.bindings.hint(Cmd::Info).unwrap(),tr("图片信息","Photo information")),
                                ("F",tr("常驻 / 自动隐藏胶片栏","Pin / auto-hide filmstrip")),
                                (self.opts.bindings.hint(Cmd::Compare).unwrap(),tr("双图对比","Compare photos")),
                                ("Ctrl + D",tr("查找重复图片","Find duplicates")),
                                (self.opts.bindings.hint(Cmd::Top).unwrap(),tr("窗口置顶","Always on top")),
                                ("F5",tr("重新扫描","Rescan")),
                                (tr("Ctrl + 滚轮","Ctrl + wheel"),tr("缩放图片或照片墙","Zoom photo or gallery")),
                                (tr("Ctrl / Shift + 单击","Ctrl / Shift + click"),tr("多选 / 连选","Select / select range")),
                                ("Ctrl + A",tr("全选","Select all")),
                                ("Ctrl + S",tr("另存为","Save as")),
                                ("Ctrl + E",tr("修改尺寸","Resize")),
                                ("Ctrl + Alt + P",tr("裁剪","Crop")),
                                ("Ctrl + P",tr("高级打印","Advanced print")),
                            ].into_iter()
                            .chain(features.allows(Cmd::Explore).then(|| ("Ctrl + J",tr("探索照片","Explore photos"))))
                            .chain([
                                (Cmd::Star,tr("收藏","Favorite")),
                                (Cmd::Mark,tr("评分与标记","Rate & label")),
                                (Cmd::Albums,tr("我的相册","Albums")),
                                (Cmd::Similar,tr("相似图片","Similar photos")),
                            ].into_iter().filter(|(cmd,_)|features.allows(*cmd)).map(|(cmd,label)|(self.opts.bindings.hint(cmd).unwrap(),label)))
                            .chain([("1–5 / 0",tr("评分 / 清除","Rate / clear rating")),("6–9",tr("颜色标签","Color labels"))].into_iter().filter(|_|features.ratings))
                            {ui.label(RichText::new(key).color(muted).size(13.));ui.label(label);ui.end_row();}
                        });
                        ui.separator();
                        ui.label(RichText::new(tr("地点为附近城市，示例照片使用演示信息。","Locations are estimates. Sample metadata is illustrative.")).size(12.).color(muted));
                        ui.hyperlink_to(tr("城市数据 © GeoNames · CC BY 4.0", "City data © GeoNames · CC BY 4.0"),"https://www.geonames.org/");
                        ui.hyperlink_to(tr("GitHub · MIT 开源", "GitHub · MIT license"),"https://github.com/WnagYo/LumaWall");
                    }
                    Cmd::Delete=>if let Some(i)=id{
                        ui.label(fmt_tr!("将「{}」移至系统回收站？", "Move “{}” to the trash?",name(&self.items[i].path)));
                        if ui.button(RichText::new(tr("确认移至回收站", "Move to trash")).color(Color32::LIGHT_RED)).clicked(){
                            match trash::delete(&self.items[i].path){
                                Ok(())=>{let path=self.items[i].path.clone();if let Err(e)=self.library.change(|lib|lib.book.move_path(&path,None)){self.notify(e.to_string());}self.update_favorite(&path,None);refresh=true;finish=true;}
                                Err(e)=>self.notify(e.to_string())
                            }
                        }
                    }
                    Cmd::Edit(_)|Cmd::Batch(_)=>{
                        if let Some(edit)=&mut self.edit{
                            if edit.batch{ui.colored_label(self.opts.theme.accent(),fmt_tr!("已选 {} 张  ·  导出副本，跳过重名文件", "{} selected  ·  Save copies and skip existing files",edit.files.len()));}
                            else{ui.label(RichText::new(name(&edit.files[0])).size(13.).color(muted));}
                            let item=id.and_then(|i|self.items.get(i));
                            controls(ui,edit,item);
                            if !edit.batch&&matches!(edit.op,Op::Adjust|Op::Crop|Op::Print|Op::Resize|Op::Save){
                                if let Some(Ok(tex))=self.loader.get(&edit.files[0],false){
                                    preview(ui,edit,item.unwrap(),tex,&mut self.preview);
                                }
                            }
                            if !matches!(edit.op,Op::Print|Op::Rename){
                                ui.horizontal(|ui|{
                                    field_label(ui,tr("导出格式","Format"));
                                    ComboBox::from_id_salt("fmt").selected_text(OUTPUT[edit.format].to_uppercase()).show_ui(ui,|ui|{
                                        for (i,ext) in OUTPUT.iter().enumerate(){ui.selectable_value(&mut edit.format,i,ext.to_uppercase());}
                                    });
                                    if edit.format==1{ui.add(Slider::new(&mut edit.quality,1..=100).text(tr("质量", "Quality")));}
                                });
                                ui.label(RichText::new(tr("另存为静态图片，不保留原始 EXIF，不覆盖已有文件。", "Saves a still image without EXIF. Existing files are skipped.")).size(13.).color(muted));
                            }
                        }
                    }
                    _=>{}
                }
            });
                ui.separator();
                ui.allocate_ui_with_layout(vec2(ui.available_width(),34.),Layout::right_to_left(Align::Center),|ui|{
                    if let Some(ed)=&self.edit{
                        let label=if ed.batch{tr("选择输出目录并开始", "Choose output folder and start")}else{match ed.op{Op::Rename=>tr("确认重命名", "Rename"),Op::Print=>if cfg!(windows){tr("打开打印对话框", "Open print dialog")}else{tr("发送至默认打印机", "Send to default printer")},_=>tr("另存为…", "Save as…")}};
                        if ui::primary(ui,label).clicked(){submit=true;}
                    }
                    if ui.button(if self.edit.is_some()||c==Cmd::Delete{tr("取消", "Cancel")}else{tr("完成", "Done")}).clicked(){finish=true;}
                });
                ui.add_space(4.);
        });
        if submit {
            if let Some(ed) = self.edit.clone() {
                match self.submit(ctx, ed) {
                    Ok(done) => finish = done,
                    Err(e) => self.notify(e),
                }
            }
        }
        if finish || !open || modal.should_close() {
            self.opts.save();
            self.dialog = None;
            self.edit = None;
            self.preview = None;
            if refresh {
                self.cmd = Some(Cmd::Refresh);
            }
        }
    }
    fn submit(&mut self, ctx: &Context, ed: Edit) -> Res<bool> {
        let src = &ed.files[0];
        if ed.op == Op::Print {
            system::print(src, ed.scale, ed.angle)?;
            return Ok(true);
        }
        if ed.op == Op::Rename && !ed.batch {
            let dst = ed.output(src.parent().ok_or(tr("无效路径", "Invalid path"))?, 0)?;
            if dst.exists() {
                return Err(tr("目标文件已存在", "The destination file already exists.").into());
            }
            fs::rename(src, &dst).map_err(|e| e.to_string())?;
            if let Err(e) = self
                .library
                .change(|lib| lib.book.move_path(src, Some(&dst)))
            {
                self.notify(e.to_string());
            }
            if self.opts.stars.contains(src) {
                self.update_favorite(&src.clone(), Some(dst.clone()));
            }
            self.load(ctx, dst);
            return Ok(true);
        }
        if ed.op == Op::Watermark && ed.mark.is_none() {
            return Err(tr("请选择水印图片", "Choose a watermark image.").into());
        }
        if matches!(ed.op, Op::Text | Op::Rename) && ed.text.trim().is_empty() {
            return Err(tr("请填写文字或名称", "Enter text or a name.").into());
        }
        let dest = if ed.batch {
            let Some(dir) = rfd::FileDialog::new().pick_folder() else {
                return Ok(false);
            };
            ed.output(&dir, 0)?;
            dir
        } else {
            let ext = OUTPUT[ed.format];
            let title = fmt_tr!(
                "{}_编辑.{ext}",
                "{}_edited.{ext}",
                src.file_stem().unwrap_or_default().to_string_lossy()
            );
            let Some(p) = rfd::FileDialog::new()
                .add_filter(ext, [ext].as_slice())
                .set_file_name(title)
                .save_file()
            else {
                return Ok(false);
            };
            let target = p.with_extension(ext);
            if target.exists() {
                return Err(tr(
                    "文件已存在，请换一个名字",
                    "File already exists. Choose another name.",
                )
                .into());
            }
            target
        };
        let (tx, rx) = unbounded();
        self.job = Some(rx);
        self.progress = tr("准备导出…", "Preparing export…").into();
        thread::spawn(move || {
            let n = ed.files.len();
            let mut failed = 0;
            let mut error = String::new();
            for i in 0..n {
                let target = if ed.batch {
                    ed.output(&dest, i)
                } else {
                    Ok(dest.clone())
                };
                if let Err(e) = target.and_then(|p| ed.export(i, &p)) {
                    failed += 1;
                    if error.is_empty() {
                        error = format!("\n{}：{e}", name(&ed.files[i]));
                    }
                }
                let msg = if i + 1 == n {
                    fmt_tr!(
                        "已导出 {} 张，失败或跳过 {failed} 张\n{}{error}",
                        "Exported {}. Failed or skipped {failed}.\n{}{error}",
                        n - failed,
                        dest.display()
                    )
                } else {
                    String::new()
                };
                if tx.send((i + 1, n, msg)).is_err() {
                    return;
                }
            }
        });
        Ok(true)
    }
}

fn field_label(ui: &mut Ui, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(104., 30.), Sense::hover());
    ui.painter().text(
        r.left_center(),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        ui.visuals().text_color(),
    );
}
fn adjustment<T: emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    val: &mut T,
    range: std::ops::RangeInclusive<T>,
    digits: usize,
) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 30.),
        Layout::left_to_right(Align::Center),
        |ui| {
            field_label(ui, label);
            ui.spacing_mut().slider_width = ui.available_width() - 76.;
            ui.visuals_mut().selection.bg_fill = ui.visuals().selection.stroke.color;
            ui.add(
                Slider::new(val, range.clone())
                    .show_value(false)
                    .trailing_fill(true)
                    .fixed_decimals(digits),
            );
            ui.add_sized(
                [66., 30.],
                DragValue::new(val)
                    .range(range)
                    .speed(if digits == 0 { 1. } else { 0.01 })
                    .fixed_decimals(digits),
            );
        },
    );
}
fn controls(ui: &mut Ui, ed: &mut Edit, item: Option<&Item>) {
    match ed.op {
        Op::Crop | Op::Resize => {
            let Some(it) = item else { return };
            let (w, h) = (it.w.max(1), it.h.max(1));
            let [x, y, a, b] = &mut ed.area;
            if ed.op == Op::Crop {
                ui.label(tr(
                    "拖动预览图框选，或输入像素坐标",
                    "Drag on the preview or enter pixel coordinates.",
                ));
                ui.horizontal(|ui| {
                    ui.add(DragValue::new(x).prefix(tr("左 ", "X ")).range(0..=w - 1));
                    ui.add(DragValue::new(y).prefix(tr("上 ", "Y ")).range(0..=h - 1));
                    if ui.button(tr("重置", "Reset")).clicked() {
                        *x = 0;
                        *y = 0;
                        *a = w;
                        *b = h;
                    }
                });
                *a = (*a).min(w - *x);
                *b = (*b).min(h - *y);
            }
            ui.horizontal(|ui| {
                let crop = ed.op == Op::Crop;
                if ui
                    .add(
                        DragValue::new(a)
                            .prefix(tr("宽 ", "W "))
                            .range(1..=if crop { w - *x } else { 100000 }),
                    )
                    .changed()
                    && ed.lock
                    && !crop
                {
                    *b = (*a as f64 * h as f64 / w as f64).round().max(1.) as u32;
                }
                if ui
                    .add(
                        DragValue::new(b)
                            .prefix(tr("高 ", "H "))
                            .range(1..=if crop { h - *y } else { 100000 }),
                    )
                    .changed()
                    && ed.lock
                    && !crop
                {
                    *a = (*b as f64 * w as f64 / h as f64).round().max(1.) as u32;
                }
                if !crop {
                    ui.checkbox(&mut ed.lock, tr("保持比例", "Keep aspect ratio"));
                }
            });
        }
        Op::Adjust => {
            adjustment(ui, tr("亮度", "Brightness"), &mut ed.bright, -120..=120, 0);
            adjustment(
                ui,
                tr("对比度", "Contrast"),
                &mut ed.contrast,
                -1.0..=1.0,
                2,
            );
            adjustment(ui, tr("饱和度", "Saturation"), &mut ed.sat, 0.0..=2.0, 2);
        }
        Op::Rename => {
            ui.label(if ed.batch {
                tr(
                    "文件名前缀（自动追加 0001、0002…）",
                    "Filename prefix (followed by 0001, 0002…)",
                )
            } else {
                tr("新文件名（不含扩展名）", "New filename without extension")
            });
            ui.text_edit_singleline(&mut ed.text);
        }
        Op::Auto => {
            ui.label(tr(
                "按 EXIF 方向校正，保存时写入转正后的像素。",
                "Apply EXIF orientation to pixels in the exported copy.",
            ));
        }
        Op::Print => {
            adjustment(
                ui,
                tr("打印比例", "Print scale"),
                &mut ed.scale,
                0.1..=1.,
                2,
            );
            let mut r = ed.angle == 1;
            ui.checkbox(&mut r, tr("旋转 90°", "Rotate 90°"));
            ed.angle = r as usize;
        }
        Op::Watermark | Op::Text => {
            if ed.op == Op::Text {
                ui.text_edit_singleline(&mut ed.text);
            } else if ui
                .button(
                    ed.mark
                        .as_ref()
                        .map(|p| name(p))
                        .unwrap_or_else(|| tr("选择水印图片…", "Choose watermark…").into()),
                )
                .clicked()
            {
                ed.mark = pick().pick_file();
            }
            adjustment(
                ui,
                tr("相对高度", "Relative height"),
                &mut ed.ratio,
                0.01..=0.5,
                2,
            );
            adjustment(
                ui,
                tr("不透明度", "Opacity"),
                &mut ed.opacity,
                0.05..=1.0,
                2,
            );
            ui.horizontal_wrapped(|ui| {
                for (i, label) in [
                    tr("右下", "Bottom right"),
                    tr("居中", "Center"),
                    tr("左上", "Top left"),
                    tr("右上", "Top right"),
                    tr("左下", "Bottom left"),
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut ed.pos, i, *label);
                }
            });
        }
        _ => {}
    }
}

fn preview(
    ui: &mut Ui,
    ed: &mut Edit,
    it: &Item,
    tex: TextureHandle,
    cache: &mut Option<(String, TextureHandle)>,
) {
    let (w, h) = (it.w.max(1) as f32, it.h.max(1) as f32);
    let mut size = if ed.op == Op::Resize {
        vec2(ed.area[2] as _, ed.area[3] as _)
    } else {
        vec2(w, h)
    };
    if ed.angle % 2 == 1 {
        size = vec2(size.y, size.x)
    }
    let (bounds, _) = ui.allocate_exact_size(vec2(ui.available_width(), 200.), Sense::hover());
    let rect = Rect::from_center_size(
        bounds.center(),
        size * (400. / size.x).min(195. / size.y) * ed.scale,
    );
    let mut texture = tex;
    if ed.op == Op::Adjust {
        let key = format!("{}-{}-{}", ed.bright, ed.contrast, ed.sat);
        if cache.as_ref().is_none_or(|(k, _)| *k != key) {
            let original = ui
                .data(|d| d.get_temp::<std::sync::Arc<image::DynamicImage>>(Id::new(&ed.files[0])))
                .or_else(|| {
                    let small =
                        std::sync::Arc::new(photo::read(&ed.files[0]).ok()?.thumbnail(600, 400));
                    ui.data_mut(|d| d.insert_temp(Id::new(&ed.files[0]), small.clone()));
                    Some(small)
                });
            if let Some(im) = original.and_then(|im| ed.apply((*im).clone()).ok()) {
                *cache = Some((
                    key,
                    ui.ctx()
                        .load_texture("preview", loader::color(&im), TextureOptions::LINEAR),
                ));
            }
        }
        if let Some((_, t)) = cache {
            texture = t.clone();
        }
    }
    let rotated = if ed.angle % 2 == 0 {
        rect
    } else {
        Rect::from_center_size(rect.center(), vec2(rect.height(), rect.width()))
    };
    Image::new(&texture)
        .rotate(
            ed.angle as f32 * std::f32::consts::FRAC_PI_2,
            vec2(0.5, 0.5),
        )
        .paint_at(ui, rotated);
    if ed.op == Op::Crop {
        let r = ui
            .interact(rect, Id::new("crop"), Sense::drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        if r.dragged() {
            if let (Some(start), Some(end)) = (
                ui.input(|i| i.pointer.press_origin()),
                r.interact_pointer_pos(),
            ) {
                let roi = Rect::from_two_pos(start, end).intersect(rect);
                let scale = vec2(w, h) / rect.size();
                let a = (roi.min - rect.min) * scale;
                let b = (roi.max - rect.min) * scale;
                ed.area = [
                    a.x as _,
                    a.y as _,
                    (b.x.floor() - a.x.floor()).max(1.) as _,
                    (b.y.floor() - a.y.floor()).max(1.) as _,
                ];
            }
        }
        let [x, y, a, b] = ed.area;
        let scale = rect.size() / vec2(w, h);
        let roi = Rect::from_min_size(
            rect.min + scale * vec2(x as _, y as _),
            scale * vec2(a as _, b as _),
        );
        ui.painter().rect_stroke(
            roi,
            0,
            Stroke::new(2_f32, Color32::LIGHT_BLUE),
            StrokeKind::Inside,
        );
    }
}
