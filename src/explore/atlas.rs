//! Offline equirectangular map. Coordinates never leave the machine.
use super::*;
use resvg::tiny_skia;

struct Spot {
    lat: f64,
    lon: f64,
    id: usize,
}
struct Group {
    label: String,
    ids: Vec<usize>,
}
pub(super) struct Atlas {
    texture: Option<TextureHandle>,
    zoom: f32,
    offset: Vec2,
    points: Vec<Spot>,
    places: Vec<Group>,
    missing: Vec<usize>,
}
impl Default for Atlas {
    fn default() -> Self {
        Self {
            texture: None,
            zoom: 1.,
            offset: Vec2::ZERO,
            points: vec![],
            places: vec![],
            missing: vec![],
        }
    }
}
pub(super) fn position(i: &Item) -> Option<(f64, f64)> {
    if i.source == "示例" {
        // Illustrative locations only for the bundled gallery, never written to EXIF.
        let n = i
            .path
            .file_name()?
            .to_str()?
            .get(..2)?
            .parse::<usize>()
            .ok()?;
        return [
            Some((27.99, 86.92)),
            Some((2., -145.)),
            Some((35.36, 138.73)),
            Some((-3., -60.)),
            None,
            Some((-28., 153.4)),
            Some((40.71, -74.)),
            Some((46.41, 11.85)),
            Some((37.6, 14.)),
            Some((23., 13.)),
            Some((-17.7, -149.4)),
            Some((43.46, 11.1)),
        ]
        .get(n.checked_sub(1)?)
        .copied()
        .flatten();
    }
    i.coords.filter(|(lat, lon)| {
        lat.is_finite() && lon.is_finite() && lat.abs() <= 90. && lon.abs() <= 180.
    })
}
fn land() -> ColorImage {
    let (w, h) = (2048, 1024);
    let mut pix = tiny_skia::Pixmap::new(w, h).unwrap();
    let mut path = tiny_skia::PathBuilder::new();
    let mut words = include_bytes!("../land.bin")
        .chunks_exact(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]));
    while let Some(n) = words.next() {
        for k in 0..n {
            let x = words.next().unwrap() as f32 * w as f32 / 65535.;
            let y = words.next().unwrap() as f32 * h as f32 / 65535.;
            if k == 0 {
                path.move_to(x, y);
            } else {
                path.line_to(x, y);
            }
        }
        path.close();
    }
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    pix.fill_path(
        &path.finish().unwrap(),
        &paint,
        tiny_skia::FillRule::EvenOdd,
        tiny_skia::Transform::identity(),
        None,
    );
    ColorImage::from_rgba_premultiplied([w as usize, h as usize], pix.data())
}
struct Cluster {
    at: Pos2,
    ids: Vec<usize>,
}
impl Atlas {
    pub fn located(&self) -> usize {
        self.points.len()
    }
    pub fn rebuild(&mut self, app: &Gallery, scope: &[usize]) {
        self.points.clear();
        self.missing.clear();
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for &id in scope {
            let item = &app.items[id];
            if let Some((lat, lon)) = position(item) {
                self.points.push(Spot { lat, lon, id });
                groups
                    .entry(item.location().to_string())
                    .or_default()
                    .push(id);
            } else {
                self.missing.push(id);
            }
        }
        self.places = groups
            .into_iter()
            .map(|(label, ids)| Group { label, ids })
            .collect();
        self.places.sort_by_key(|g| std::cmp::Reverse(g.ids.len()));
    }
    fn clusters(&self, world: Rect, view: Rect) -> Vec<Cluster> {
        let mut cells: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        let mut groups: Vec<Cluster> = vec![];
        for pt in &self.points {
            let at = world.min
                + world.size()
                    * vec2(
                        ((pt.lon + 180.) / 360.) as f32,
                        ((90. - pt.lat) / 180.) as f32,
                    );
            if !view.contains(at) {
                continue;
            }
            let k = ((at.x / 54.).floor() as i32, (at.y / 54.).floor() as i32);
            let idx = (-1..=1)
                .flat_map(|x| (-1..=1).map(move |y| (k.0 + x, k.1 + y)))
                .filter_map(|c| cells.get(&c))
                .find(|&&i| groups[i].at.distance(at) < 54.)
                .copied();
            if let Some(i) = idx {
                groups[i].ids.push(pt.id);
            } else {
                cells.insert(k, groups.len());
                groups.push(Cluster {
                    at,
                    ids: vec![pt.id],
                });
            }
        }
        groups
    }
    pub fn show(&mut self, ui: &mut Ui, r: Rect, app: &mut Gallery) -> Option<Open> {
        let t = app.opts.theme;
        let dark = t != Theme::Paper;
        let rail = (r.width() * 0.25).clamp(196., 260.);
        let view = Rect::from_min_max(r.min, r.max - vec2(rail + 18., 0.));
        let side = Rect::from_min_max(view.right_top() + vec2(18., 0.), r.max);
        let control = Rect::from_min_size(view.min + vec2(12., 12.), vec2(112., 32.));
        let interact = ui.interact(view, ui.id().with("map"), Sense::click_and_drag());
        let mut delta = 0.;
        let mut anchor = Vec2::ZERO;
        if interact.hovered() || interact.dragged() {
            ui.ctx().set_cursor_icon(if interact.dragged() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
            delta = ui.input(|i| i.smooth_scroll_delta.y / 260. + i.zoom_delta().ln());
            if let Some(pt) = interact.hover_pos() {
                anchor = pt - view.center();
            }
            self.offset += interact.drag_delta();
        }
        let p = ui.painter_at(view);
        let sea = if dark {
            Color32::from_rgb(31, 43, 52)
        } else {
            Color32::from_rgb(228, 240, 247)
        };
        let ground = if dark {
            Color32::from_rgb(71, 99, 97)
        } else {
            Color32::from_rgb(178, 207, 191)
        };
        p.rect_filled(view, 12, sea);
        if interact.double_clicked() {
            delta = 0.69;
        }
        let scale = (view.width() / 2.).min(view.height());
        let old = self.zoom;
        self.zoom = (old * delta.exp()).clamp(1., 128.);
        self.offset = anchor - (anchor - self.offset) * (self.zoom / old);
        let size = vec2(2., 1.) * scale * self.zoom;
        let bound = ((size - view.size()) * 0.5).max(Vec2::ZERO);
        self.offset = self.offset.clamp(-bound, bound);
        let world = Rect::from_center_size(view.center() + self.offset, size);
        let texture = self.texture.get_or_insert_with(|| {
            ui.ctx()
                .load_texture("Natural Earth", land(), TextureOptions::LINEAR)
        });
        p.image(
            texture.id(),
            world,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            ground,
        );
        let line = Stroke::new(
            1_f32,
            if dark {
                Color32::from_white_alpha(14)
            } else {
                Color32::from_white_alpha(84)
            },
        );
        let step = world.width() / 12. / 2_f32.powf(self.zoom.log2().floor());
        for axis in 0..=1 {
            let mut xy = view.min[axis] + (world.min[axis] - view.min[axis]).rem_euclid(step);
            while xy < view.max[axis] {
                if axis == 0 {
                    p.vline(xy, view.y_range(), line);
                } else {
                    p.hline(view.x_range(), xy, line);
                }
                xy += step;
            }
        }
        let clusters = self.clusters(world, view);
        for (k, g) in clusters.iter().enumerate() {
            let mut at =
                g.at.clamp(view.min + vec2(26., 32.), view.max - vec2(27., 33.));
            if control.expand(27.).contains(at) {
                at.y = control.bottom() + 30.;
            }
            let tile = center(at, 42., 42.);
            let id = g.ids[0];
            let hint = format!("{}  ·  {}", app.items[id].location(), g.ids.len());
            let res = button(ui, tile.expand(2.), ("marker", k)).on_hover_text(hint);
            p.line_segment([at, g.at], Stroke::new(1.5_f32, t.accent()));
            p.rect_filled(
                tile.expand(3.).translate(vec2(1., 2.)),
                10,
                Color32::from_black_alpha(44),
            );
            p.rect_filled(
                tile.expand(2.),
                9,
                if res.hovered() {
                    t.accent()
                } else {
                    Color32::WHITE
                },
            );
            picture(ui, app, id, tile, 7);
            if g.ids.len() > 1 {
                let label = g.ids.len().to_string();
                let galley = p.layout_no_wrap(label, ui::title_font(12.), t.panel());
                let c = tile.right_top() - vec2(1., -2.);
                let chip = center(c, galley.size().x + 13., 20.);
                p.rect_filled(chip, 10, t.accent());
                p.galley(c - galley.size() / 2., galley, t.panel());
            }
            if res.clicked() {
                return open(&g.ids);
            }
        }
        if self.points.is_empty() {
            empty(
                ui,
                view,
                t,
                tr("没有带 GPS 的照片", "No photos with GPS data"),
            );
        }
        for (i, (sym, title)) in [
            (Icon::Minus, tr("缩小", "Zoom out")),
            (Icon::Plus, tr("放大", "Zoom in")),
            (Icon::Fit, tr("重置地图", "Reset map")),
        ]
        .into_iter()
        .enumerate()
        {
            if icon(
                ui,
                center(
                    control.left_center() + vec2(16. + i as f32 * 38., 0.),
                    32.,
                    32.,
                ),
                sym,
                title,
                t,
            ) {
                let old = self.zoom;
                self.zoom = match i {
                    0 => (old / 2.).max(1.),
                    1 => (old * 2.).min(128.),
                    _ => 1.,
                };
                self.offset *= self.zoom / old;
                ui.ctx().request_repaint();
            }
        }
        let badge = Rect::from_min_size(view.left_bottom() + vec2(10., -31.), vec2(144., 23.));
        p.rect_filled(badge, 6, t.panel().gamma_multiply(0.9));
        text(
            &p,
            badge.left_center() + vec2(7., 0.),
            format!("Natural Earth   ·   {:.1}×", self.zoom),
            11.,
            t.muted(),
        );
        let n = self.points.len();
        heading(
            ui.painter(),
            side.min + vec2(0., 13.),
            fmt_tr!("{n} 张有定位", "{n} geotagged"),
            17.,
            t.fg(),
        );
        text(
            ui.painter(),
            side.min + vec2(0., 38.),
            tr("滚轮缩放 · 拖动地图", "Scroll to zoom · Drag to pan"),
            12.,
            t.muted(),
        );
        let list = Rect::from_min_max(side.min + vec2(0., 56.), side.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        let mut out = None;
        let extra = usize::from(!self.missing.is_empty());
        ScrollArea::vertical()
            .id_salt("places")
            .max_height(list.height())
            .show_rows(&mut child, 50., self.places.len() + extra, |ui, rows| {
                for idx in rows {
                    let (label, ids) = if let Some(g) = self.places.get(idx) {
                        (g.label.as_str(), &g.ids)
                    } else {
                        (tr("无定位", "No GPS"), &self.missing)
                    };
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(list.width() - 13., 50.), Sense::click());
                    let resp = resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(label);
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 7, settings::tint(t));
                    }
                    picture(
                        ui,
                        app,
                        ids[0],
                        center(rect.left_center() + vec2(23., 0.), 40., 40.),
                        6,
                    );
                    chrome::single_line(
                        ui.painter(),
                        rect.left_center() + vec2(52., -9.),
                        rect.width() - 55.,
                        label,
                        ui::title_font(13.),
                        t.fg(),
                    );
                    text(
                        ui.painter(),
                        rect.left_center() + vec2(52., 10.),
                        fmt_tr!("{} 张", "{} photos", ids.len()),
                        12.,
                        t.muted(),
                    );
                    if resp.clicked() {
                        out = open(ids);
                    }
                }
            });
        out
    }
}
