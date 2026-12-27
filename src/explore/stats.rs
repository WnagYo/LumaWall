use super::*;

#[derive(Default)]
pub(super) struct Stats {
    total: usize,
    days: usize,
    bytes: u64,
    gps: usize,
    tab: usize,
    series: Vec<Vec<(String, Vec<usize>)>>,
}
fn dimensions(it: &Item) -> [Option<String>; 11] {
    let exif = |key| {
        it.exposure
            .iter()
            .find(|(tag, _)| *tag == key)
            .map(|(_, value)| value.clone())
    };
    let hour = it
        .time
        .get(10..)
        .and_then(|s| s.trim().get(..2)?.parse::<usize>().ok())
        .filter(|h| *h < 24);
    [
        (!it.camera.is_empty()).then(|| it.camera.clone()),
        exif(exif::Tag::LensModel),
        exif(exif::Tag::FocalLength),
        exif(exif::Tag::FNumber),
        exif(exif::Tag::ExposureTime),
        exif(exif::Tag::PhotographicSensitivity),
        hour.map(|h| format!("{h:02}:00 – {h:02}:59")),
        date(it).map(|d| d.format("%Y-%m").to_string()),
        atlas::position(it).map(|_| it.location().to_string()),
        it.path
            .extension()
            .map(|v| v.to_string_lossy().to_uppercase()),
        (it.w > 0 && it.h > 0).then(|| format!("{} × {}", it.w, it.h)),
    ]
}
impl Stats {
    // Keep the selected dimension, but defer grouping until Statistics is visible.
    pub fn invalidate(&mut self) {
        self.series.clear();
    }
    pub fn needs_data(&self) -> bool {
        self.series.is_empty()
    }

    pub fn rebuild(&mut self, app: &Gallery, ids: &[usize]) {
        self.total = ids.len();
        self.bytes = 0;
        self.gps = 0;
        let mut days = HashSet::new();
        let mut groups: [BTreeMap<String, Vec<usize>>; 11] =
            std::array::from_fn(|_| BTreeMap::new());
        for &id in ids {
            let it = &app.items[id];
            self.bytes = self.bytes.saturating_add(it.bytes);
            if let Some(d) = date(it) {
                days.insert(d);
            }
            if atlas::position(it).is_some() {
                self.gps += 1;
            }
            for (map, value) in groups.iter_mut().zip(dimensions(it)) {
                if let Some(v) = value.filter(|v| !v.trim().is_empty()) {
                    map.entry(v).or_default().push(id);
                }
            }
        }
        self.days = days.len();
        self.series = groups
            .into_iter()
            .enumerate()
            .map(|(i, map)| {
                let mut v: Vec<_> = map.into_iter().collect();
                if i != 6 && i != 7 {
                    v.sort_by_key(|(_, ids)| std::cmp::Reverse(ids.len()));
                }
                v
            })
            .collect();
        if self.series[self.tab].is_empty() {
            self.tab = self.series.iter().position(|v| !v.is_empty()).unwrap_or(0);
        }
    }
    pub fn show(&mut self, ui: &mut Ui, r: Rect, app: &mut Gallery) -> Option<Open> {
        let t = app.opts.theme;
        let p = ui.painter();
        let w = (r.width() - 36.) / 4.;
        for (i, (name, value)) in [
            (tr("照片总数", "Photos"), self.total.to_string()),
            (tr("有照片的天数", "Active days"), self.days.to_string()),
            (tr("有定位", "With GPS"), self.gps.to_string()),
            (tr("文件总大小", "Total size"), storage::units(self.bytes)),
        ]
        .into_iter()
        .enumerate()
        {
            let tile = Rect::from_min_size(r.min + vec2((w + 12.) * i as f32, 0.), vec2(w, 76.));
            p.rect_filled(
                tile,
                10,
                if i == 0 {
                    settings::tint(t)
                } else {
                    t.surface()
                },
            );
            text(p, tile.min + vec2(16., 19.), name, 13., t.muted());
            heading(
                p,
                tile.min + vec2(16., 48.),
                value,
                23.,
                if i == 0 { t.accent() } else { t.fg() },
            );
        }
        let labels = [
            tr("相机", "Camera"),
            tr("镜头", "Lens"),
            tr("焦距", "Focal length"),
            tr("光圈", "Aperture"),
            tr("快门", "Shutter"),
            "ISO",
            tr("时段", "Time of day"),
            tr("月份", "Month"),
            tr("地点", "Place"),
            tr("格式", "Format"),
            tr("分辨率", "Resolution"),
        ];
        let area = Rect::from_min_max(r.min + vec2(0., 92.), r.max);
        let rail = Rect::from_min_size(area.min, vec2(148., area.height()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(rail));
        child.spacing_mut().item_spacing.y = 3.;
        ScrollArea::vertical()
            .id_salt("metrics")
            .max_height(rail.height())
            .show(&mut child, |ui| {
                for (i, label) in labels.into_iter().enumerate() {
                    let on = i == self.tab;
                    let (slot, res) = ui.allocate_exact_size(vec2(134., 31.), Sense::click());
                    let res = res.on_hover_cursor(CursorIcon::PointingHand);
                    if on || res.hovered() {
                        ui.painter().rect_filled(
                            slot,
                            7,
                            if on { settings::tint(t) } else { t.surface() },
                        );
                    }
                    text(
                        ui.painter(),
                        slot.left_center() + vec2(12., 0.),
                        label,
                        13.5,
                        if on {
                            t.accent()
                        } else if self.series[i].is_empty() {
                            t.muted()
                        } else {
                            t.fg()
                        },
                    );
                    if res.clicked() {
                        self.tab = i;
                    }
                }
            });
        let list = Rect::from_min_max(area.min + vec2(162., 0.), area.max);
        let rows = &self.series[self.tab];
        let available: usize = rows.iter().map(|(_, ids)| ids.len()).sum();
        heading(
            ui.painter(),
            list.min + vec2(0., 15.),
            labels[self.tab],
            17.,
            t.fg(),
        );
        ui.painter().text(
            list.right_top() + vec2(-10., 15.),
            Align2::RIGHT_CENTER,
            fmt_tr!(
                "有效 {available} / {} 张",
                "{available} / {} with data",
                self.total
            ),
            FontId::proportional(12.5),
            t.muted(),
        );
        if available == 0 {
            empty(ui, list, t, tr("没有可用的记录", "No data for this field"));
            return None;
        }
        let max = rows.iter().map(|(_, v)| v.len()).max().unwrap_or(1);
        let list = Rect::from_min_max(list.min + vec2(0., 39.), list.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        let mut out = None;
        ScrollArea::vertical()
            .id_salt(("bars", self.tab))
            .max_height(list.height())
            .show_rows(&mut child, 44., rows.len(), |ui, range| {
                for i in range {
                    let (name, ids) = &rows[i];
                    let n = ids.len();
                    let (slot, res) =
                        ui.allocate_exact_size(vec2(list.width() - 15., 44.), Sense::click());
                    let res = res
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(name);
                    let p = ui.painter();
                    if res.hovered() {
                        p.rect_filled(slot, 6, t.surface());
                    }
                    chrome::single_line(
                        p,
                        slot.min + vec2(4., 12.),
                        slot.width() - 135.,
                        name,
                        FontId::proportional(14.),
                        t.fg(),
                    );
                    p.text(
                        slot.right_top() + vec2(-4., 12.),
                        Align2::RIGHT_CENTER,
                        format!("{n}    ·    {:.1}%", 100. * n as f32 / available as f32),
                        FontId::proportional(13.),
                        t.muted(),
                    );
                    let mut bar =
                        Rect::from_min_size(slot.min + vec2(4., 29.), vec2(slot.width() - 8., 7.));
                    p.rect_filled(bar, 4, t.rule());
                    bar.set_width((bar.width() * n as f32 / max as f32).max(3.));
                    p.rect_filled(bar, 4, t.accent());
                    if res.clicked() {
                        out = open(ids);
                    }
                }
            });
        out
    }
}

#[test]
fn statistics_count_only_available_fields() {
    let (_dir, _ctx, app) = super::tests::fixture();
    let mut stats = Stats::default();
    stats.rebuild(&app, &app.order);
    assert_eq!((stats.total, stats.gps, stats.days), (5, 2, 3));
    assert_eq!(stats.series[0][0].1.len(), 2);
    assert_eq!(stats.series[1][0].0, "Prime");
    assert_eq!(stats.series[5][0].0, "200");
    assert_eq!(stats.series[6][0].0, "08:00 – 08:59");
    assert_eq!(stats.series[7].len(), 3);
    assert!(stats.series[2].is_empty());
    stats.rebuild(&app, &[2]);
    assert!(stats.series[0].is_empty());
    assert_eq!(stats.series[9][0].1, [2]);
}
