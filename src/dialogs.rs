use super::*;
use photo::OUTPUT;
impl Gallery {
    pub fn dialogs(&mut self, ctx: &Context) {
        let Some(c) = self.dialog else { return };
        let title = match c {
            Cmd::Info => tr("图片信息", "Photo information"),
            Cmd::Settings => tr("设置", "Settings"),
            #[cfg(windows)]
            Cmd::Default => tr("图片格式关联", "File associations"),
            Cmd::Help => tr("关于映廊与快捷键", "About LumaWall and shortcuts"),
            Cmd::Delete => tr("移到回收站", "Move to trash"),
            Cmd::Batch(op) | Cmd::Edit(op) => op.label(),
            _ => return,
        };
        let mut open = true;
        let mut finish = false;
        let mut submit = false;
        let mut refresh = false;
        let mut settings_cmd = None;
        let muted = self.opts.theme.muted();
        let id = self.current.or(self.anchor);
        Window::new(title).id(Id::new("dialog")).open(&mut open).collapsible(false).resizable(false)
        .frame(Frame::window(&ctx.style()).inner_margin(18).corner_radius(14))
        .anchor(Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui|{
            ui.set_width(430.);
            ScrollArea::vertical().max_height(ctx.screen_rect().height()-160.).show(ui,|ui|{
                ui.set_max_width(430.);
                if matches!(c,Cmd::Settings) || cfg!(windows) && c==Cmd::Default {
                    ui.horizontal(|ui|{
                        ui.label("语言 / Language");
                        ui.selectable_value(&mut self.opts.language,Language::System,tr("跟随系统","System"));
                        ui.selectable_value(&mut self.opts.language,Language::Chinese,"简体中文");
                        ui.selectable_value(&mut self.opts.language,Language::English,"English");
                    });
                    ui.separator();
                }
                match c{
                    #[cfg(windows)]
                    Cmd::Default=>{
                        ui.add_space(6.);
                        ui.heading(tr("用映廊打开哪些图片？", "Which images should LumaWall open?"));
                        ui.add_space(3.);
                        ui.label(tr("勾选后，可在 Windows 的“打开方式”中选择映廊。", "Add LumaWall to “Open with” for these file types."));
                        ui.horizontal(|ui|{
                            ui.colored_label(muted,fmt_tr!("已选 {} 种", "{} selected",self.formats.extensions.len()));
                            if ui.link(tr("全选", "Select all")).clicked(){self.formats.extensions=catalog::FORMATS.iter().map(|s|s.to_string()).collect();}
                            if ui.link(tr("清空", "Clear all")).clicked(){self.formats.extensions.clear();}
                        });
                        let mut formats=|ui:&mut Ui,exts:&[&str]|{
                            Grid::new(ui.id().with("types")).num_columns(4).min_col_width(92.).spacing(vec2(8.,12.)).show(ui,|ui|{
                                for (i,&e) in exts.iter().enumerate(){
                                    let mut on=self.formats.extensions.contains(e);
                                    if ui.checkbox(&mut on,e.to_uppercase()).changed(){
                                        if on{self.formats.extensions.insert(e.to_string());}
                                        else{self.formats.extensions.remove(e);}
                                    }
                                    if i%4==3 {ui.end_row();}
                                }
                            });
                        };
                        ui.add_space(6.);
                        formats(ui,&["jpg","jpeg","png","webp","gif","bmp","tif","tiff","ico","jfif"]);
                        ui.collapsing(tr("更多格式", "More file types"),|ui|formats(ui,&["pnm","ppm","qoi","tga","apng","pbm","pgm","pam"]));
                        ui.separator();
                        let any=!self.formats.extensions.is_empty();
                        if !any{self.formats.defaults=false;}
                        ui.add_enabled(any,Checkbox::new(&mut self.formats.defaults,tr("设为默认图片浏览器", "Set as default photo viewer")));
                        ui.label(RichText::new(tr("将在 Windows 设置中确认默认应用。取消勾选不会替换现有默认应用。", "Confirm defaults in Windows Settings. Unchecking a type leaves its current default unchanged.")).color(muted).size(13.));
                        ui.add_space(6.);
                    }
                    Cmd::Info=>if let Some(i)=id{
                        let item=&self.items[i];
                        ui.label(RichText::new(item.display_name()).size(18.).strong());
                        ui.label(fmt_tr!("{} × {} 像素     {:.2} MB", "{} × {} pixels     {:.2} MB",item.w,item.h,item.bytes as f64/1_048_576.));
                        ui.label(fmt_tr!("{}时间    {}", "{}    {}",item.origin(),item.timestamp()));
                        ui.label(fmt_tr!("地点    {}", "Location    {}",item.location()));
                        if let Some((a,b))=item.coords{ui.label(fmt_tr!("GPS    {a:.6}, {b:.6}  ·  城市为附近地名", "GPS    {a:.6}, {b:.6}  ·  Approximate city"));}
                        if !item.camera.is_empty(){ui.label(fmt_tr!("设备    {}", "Camera    {}",item.camera));}
                        ui.label(item.path.display().to_string());
                        if ui.button(tr("打开所在位置", "Show in folder")).clicked(){self.cmd=Some(Cmd::Reveal);}
                    },
                    Cmd::Settings=>{
                        ui.horizontal(|ui|{
                            ui.label(tr("界面", "Appearance"));
                            for t in Theme::ALL{ui.selectable_value(&mut self.opts.theme,t,t.label());}
                        });
                        #[cfg(windows)]
                        if ui.button(tr("图片格式关联和默认应用…", "File associations and default apps…")).clicked(){settings_cmd=Some(Cmd::Default);finish=true;}
                        ui.checkbox(&mut self.opts.meta,tr("在照片墙显示地点和时间", "Show locations and dates in the gallery"));
                        ui.checkbox(&mut self.opts.remember,tr("下次启动时打开上次的文件夹", "Reopen the last folder on startup"));
                        ui.checkbox(&mut self.opts.recursive,tr("包含子文件夹（重新扫描后生效）", "Include subfolders after rescanning"));
                        ui.checkbox(&mut self.opts.cycle,tr("循环浏览", "Wrap around at the last photo"));
                        ui.horizontal_wrapped(|ui|{
                            ui.label(tr("看图时滚轮", "Mouse wheel"));
                            ui.radio_value(&mut self.opts.wheel,wheel::Action::Zoom,tr("缩放图片", "Zoom"));
                            ui.radio_value(&mut self.opts.wheel,wheel::Action::Navigate,tr("切换上 / 下一张", "Previous / next"));
                        });
                        ui.label(RichText::new(tr("Ctrl + 滚轮始终缩放当前图片或照片墙", "Ctrl + wheel always zooms the photo or gallery")).size(13.).color(muted));
                        ui.add(Slider::new(&mut self.opts.delay,1..=60).text(tr("幻灯片间隔（秒）", "Slideshow interval (s)")));
                        ui.add(Slider::new(&mut self.opts.size,wall::MIN..=wall::MAX).text(tr("墙面列宽", "Column width")));
                        ui.label(tr("只在本机读取 EXIF。没有拍摄时间时使用修改时间。", "EXIF stays on this device. Missing capture dates fall back to the modification time."));
                        if ui.button(tr("保存并重新扫描", "Save and rescan")).clicked(){refresh=true;finish=true;}
                    }
                    Cmd::Help=>{
                        ui.heading(format!("{}    {}",tr("映廊  LumaWall","LumaWall"),env!("CARGO_PKG_VERSION")));
                        ui.label(tr("单击照片进入大图，右键打开图片工具。用 Ctrl + 滚轮调整照片墙大小。动图在单图模式自动播放。", "Click to view a photo. Right-click for tools. Ctrl + wheel resizes the gallery. Animations play automatically in the viewer."));
                        ui.label(tr("← / →   切换照片     滚轮缩放或翻页     拖动平移\n双击 / F11   全屏     空格   幻灯片     Esc   返回\nCtrl + 单击   多选     Shift   连选     Ctrl + A   全选\nI   图片信息     T   置顶     F5   重新扫描\nCtrl + S   另存为     Ctrl + E   修改尺寸\nCtrl + Alt + P   裁剪     Ctrl + P   高级打印", "← / →   Browse     Wheel   Zoom or browse     Drag   Pan\nDouble-click / F11   Full screen     Space   Slideshow\nEsc   Back     I   Info     T   Always on top     F5   Rescan\nCtrl + click   Select     Shift   Range     Ctrl + A   Select all\nCtrl + S   Save as     Ctrl + E   Resize\nCtrl + Alt + P   Crop     Ctrl + P   Advanced print"));
                        ui.separator();
                        ui.label(tr("地点取自 GPS 附近的城市，示例画廊使用演示地点和时间。", "Locations are nearby cities estimated from GPS. Sample locations and dates are illustrative."));
                        ui.hyperlink_to(tr("城市数据 © GeoNames · CC BY 4.0", "City data © GeoNames · CC BY 4.0"),"https://www.geonames.org/");
                        ui.hyperlink_to(tr("GitHub · MIT 开源", "GitHub · MIT license"),"https://github.com/WnagYo/LumaWall");
                    }
                    Cmd::Delete=>if let Some(i)=id{
                        ui.label(fmt_tr!("将「{}」移至系统回收站？", "Move “{}” to the trash?",name(&self.items[i].path)));
                        if ui.button(RichText::new(tr("确认移至回收站", "Move to trash")).color(Color32::LIGHT_RED)).clicked(){
                            match trash::delete(&self.items[i].path){
                                Ok(())=>{self.opts.stars.remove(&self.items[i].path);refresh=true;finish=true;}
                                Err(e)=>self.notify(e.to_string())
                            }
                        }
                    }
                    Cmd::Edit(_)|Cmd::Batch(_)=>{
                        if let Some(edit)=&mut self.edit{
                            if edit.batch{ui.colored_label(self.opts.theme.accent(),fmt_tr!("已选 {} 张  ·  导出副本，跳过重名文件", "{} selected  ·  Save copies and skip existing files",edit.files.len()));}
                            else{ui.label(name(&edit.files[0]));}
                            let item=id.and_then(|i|self.items.get(i));
                            controls(ui,edit,item);
                            if !edit.batch&&matches!(edit.op,Op::Adjust|Op::Crop|Op::Print|Op::Resize|Op::Save){
                                if let Some(Ok(tex))=self.loader.get(&edit.files[0],false){
                                    preview(ui,edit,item.unwrap(),tex,&mut self.preview);
                                }
                            }
                            if !matches!(edit.op,Op::Print|Op::Rename){
                                ui.horizontal(|ui|{
                                    ui.label(tr("导出格式", "Format"));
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
                ui.horizontal(|ui|{
                    #[cfg(windows)]
                    if c==Cmd::Default{
                        if ui::primary(ui,if self.formats.defaults{tr("保存并打开默认应用", "Save and open Default apps")}else{tr("保存关联", "Save file types")}).clicked(){
                            match self.formats.apply(){
                                Ok(())=>{self.notify(tr("已保存图片格式关联", "File associations saved"));finish=true;}
                                Err(e)=>self.notify(e.to_string())
                            }
                        }
                        if ui.button(tr("暂不设置", "Not now")).clicked(){finish=true;}
                        return;
                    }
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
        if finish || !open || ctx.input(|i| i.key_pressed(Key::Escape)) {
            #[cfg(windows)]
            if c == Cmd::Default {
                associations::skip();
            }
            if settings_cmd.is_some() {
                self.cmd = settings_cmd;
            }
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
            if self.opts.stars.remove(src) {
                self.opts.stars.insert(dst.clone());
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
            ui.add(Slider::new(&mut ed.bright, -120..=120).text(tr("亮度", "Brightness")));
            ui.add(Slider::new(&mut ed.contrast, -1.0..=1.0).text(tr("对比度", "Contrast")));
            ui.add(Slider::new(&mut ed.sat, 0.0..=2.0).text(tr("饱和度", "Saturation")));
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
            ui.add(Slider::new(&mut ed.scale, 0.1..=1.0).text(tr("可打印区域占比", "Print scale")));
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
            ui.add(
                Slider::new(&mut ed.ratio, 0.01..=0.5)
                    .text(tr("相对于短边的高度", "Relative height")),
            );
            ui.add(Slider::new(&mut ed.opacity, 0.05..=1.0).text(tr("不透明度", "Opacity")));
            ui.horizontal(|ui| {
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
    let (bounds, _) = ui.allocate_exact_size(vec2(415., 200.), Sense::hover());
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
