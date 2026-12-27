use super::*;
use exif::Tag;
impl Gallery {
    pub fn details_panel(&mut self, ui: &mut Ui, r: Rect, id: usize) {
        let item = &self.items[id];
        let t = self.opts.theme;
        ui.painter().rect_filled(r, 0, t.panel());
        ui.painter()
            .vline(r.left(), r.y_range(), Stroke::new(1_f32, t.rule()));
        let mut inner = r.shrink2(vec2(19., 0.));
        inner.min.y += chrome::BAR_HEIGHT + 12.;
        inner.max.y -= chrome::BAR_HEIGHT + 10.;
        if self.opts.display.tools.strip == display::StripMode::Pinned && self.order.len() > 1 {
            inner.max.y -= viewer_tools::HEIGHT;
        }
        let mut panel = ui.new_child(UiBuilder::new().id_salt("info").max_rect(inner));
        panel.set_clip_rect(inner);
        panel.horizontal(|ui| {
            ui.label(RichText::new(tr("图片信息", "Photo information")).font(ui::title_font(18.)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if controls::icon(ui, controls::Icon::Close, tr("收起  I", "Hide  I"), false)
                    .clicked()
                {
                    self.cmd = Some(Cmd::Info)
                }
            });
        });
        panel.add_space(10.);
        ScrollArea::vertical()
            .id_salt("metadata")
            .auto_shrink([false; 2])
            .show(&mut panel, |ui| {
                ui.spacing_mut().item_spacing.y = 10.;
                ui.add(
                    Label::new(RichText::new(item.display_name()).font(ui::title_font(15.))).wrap(),
                );
                if item.embedded {
                    ui.colored_label(
                        t.accent(),
                        tr("RAW · 内嵌 JPEG 预览", "RAW · Embedded JPEG preview"),
                    );
                }
                let section = |ui: &mut Ui, title: &str| {
                    ui.add_space(3.);
                    ui.separator();
                    ui.label(
                        RichText::new(title)
                            .font(ui::title_font(13.))
                            .color(t.accent()),
                    );
                };
                let row = |ui: &mut Ui, label: &str, value: &str| {
                    ui.horizontal_top(|ui| {
                        let (slot, _) = ui.allocate_exact_size(vec2(78., 18.), Sense::hover());
                        ui.painter().text(
                            slot.left_center(),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(13.),
                            t.muted(),
                        );
                        ui.add(Label::new(RichText::new(value).size(13.).color(t.fg())).wrap());
                    });
                };
                section(ui, tr("图像", "Image"));
                row(
                    ui,
                    tr("分辨率", "Dimensions"),
                    &format!("{} × {} px", item.w, item.h),
                );
                row(
                    ui,
                    tr("文件大小", "File size"),
                    &if item.bytes < 1048576 {
                        format!("{:.1} KB", item.bytes as f64 / 1024.)
                    } else {
                        format!("{:.2} MB", item.bytes as f64 / 1048576.)
                    },
                );
                row(ui, item.origin(), item.timestamp());
                row(ui, tr("地点", "Location"), item.location());
                if let Some((a, b)) = item.coords {
                    row(ui, "GPS", &format!("{a:.5}, {b:.5}"));
                }
                section(ui, tr("拍摄参数  ·  EXIF", "Camera  ·  EXIF"));
                if !item.camera.is_empty() {
                    row(ui, tr("设备", "Camera"), &item.camera);
                }
                for (tag, value) in &item.exposure {
                    let label = match *tag {
                        Tag::LensModel => tr("镜头", "Lens"),
                        Tag::FocalLength => tr("焦距", "Focal length"),
                        Tag::FNumber => tr("光圈", "Aperture"),
                        Tag::ExposureTime => tr("快门", "Shutter"),
                        Tag::PhotographicSensitivity => "ISO",
                        _ => tr("曝光补偿", "Exposure"),
                    };
                    row(ui, label, value);
                }
                if item.camera.is_empty() && item.exposure.is_empty() {
                    ui.label(
                        RichText::new(tr("未记录相机参数", "No camera data recorded"))
                            .size(13.)
                            .color(t.muted()),
                    );
                }
                section(ui, tr("文件位置", "File location"));
                ui.add(
                    Label::new(
                        RichText::new(item.path.display().to_string())
                            .size(12.)
                            .color(t.muted()),
                    )
                    .wrap(),
                );
                if ui.link(tr("打开所在位置", "Show in folder")).clicked() {
                    self.cmd = Some(Cmd::Reveal);
                }
            });
    }
}
