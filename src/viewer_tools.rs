use super::*;
use display::{Backdrop, StripMode};
pub fn checker(p: &Painter, r: Rect, tile: f32) {
    let mut mesh = Mesh::default();
    mesh.add_colored_rect(r, Color32::from_gray(215));
    for y in 0..(r.height() / tile).ceil() as usize {
        for x in (y % 2..(r.width() / tile).ceil() as usize).step_by(2) {
            let square =
                Rect::from_min_size(r.min + vec2(x as f32, y as f32) * tile, Vec2::splat(tile));
            mesh.add_colored_rect(square.intersect(r), Color32::from_gray(171));
        }
    }
    p.add(mesh);
}
pub fn solid(kind: Backdrop, theme: Theme, custom: [u8; 3], tone: Option<[u8; 3]>) -> Color32 {
    let base = if theme == Theme::Paper {
        Color32::from_rgb(237, 237, 234)
    } else {
        Color32::from_rgb(10, 11, 12)
    };
    match kind {
        Backdrop::White => Color32::WHITE,
        Backdrop::Black => Color32::BLACK,
        Backdrop::Custom => Color32::from_rgb(custom[0], custom[1], custom[2]),
        Backdrop::Adaptive if tone.is_some() => {
            let [r, g, b] = tone.unwrap().map(|c| {
                if theme == Theme::Paper {
                    (185. + c as f32 * 0.26) as u8
                } else {
                    (8. + c as f32 * 0.21) as u8
                }
            });
            Color32::from_rgb(r, g, b)
        }
        _ => base,
    }
}

pub const HEIGHT: f32 = 82.;
const PITCH: f32 = 78.;
#[derive(Default)]
pub struct Film {
    shown: bool,
    selected: Option<(usize, usize)>,
    center: f32,
}
impl Gallery {
    pub fn layout_film(&mut self, ui: &Ui, canvas: Rect, photo: Id) -> (Rect, Rect, Option<Rect>) {
        let pinned = self.opts.display.tools.strip == StripMode::Pinned;
        let auto = self.opts.auto_hide_bars;
        let near = ui.input(|i| i.pointer.hover_pos()).is_some_and(|pos| {
            let edge = canvas.bottom() - pos.y;
            let threshold = if self.film.shown && (!pinned || self.bars.bottom) {
                HEIGHT + chrome::BAR_HEIGHT + 4.
            } else if pinned {
                HEIGHT
            } else if auto {
                44.
            } else {
                chrome::BAR_HEIGHT + 14.
            };
            canvas.contains(pos) && edge <= threshold
        });
        let was_bottom = self.bars.bottom;
        self.bars.update(ui, auto, photo);
        let available = self.order.len() > 1 && self.opts.display.tools.strip != StripMode::Off;
        let active = ui.is_enabled() && !ui.ctx().is_being_dragged(photo);
        if active && available && near && (pinned || self.film.shown && was_bottom) && auto {
            self.bars.bottom = true
        }
        let open = available
            && (pinned || active && (near || self.film.shown && ui.memory(|m| m.any_popup_open())));
        if !open {
            self.film.selected = None;
        }
        self.film.shown = open;
        let mut hit = self.bars.photo_area(canvas);
        let mut picture = if auto { canvas } else { hit };
        let strip = open.then(|| {
            let bottom = if pinned {
                canvas.bottom()
            } else {
                hit.bottom()
            };
            hit.max.y -= HEIGHT;
            if pinned {
                picture.max.y -= HEIGHT;
            }
            Rect::from_min_max(pos2(hit.left(), bottom - HEIGHT), pos2(hit.right(), bottom))
        });
        (hit, picture, strip)
    }

    pub fn filmstrip(&mut self, ui: &mut Ui, area: Rect, pos: usize) {
        let t = self.opts.theme;
        let p = ui.painter_at(area);
        p.rect_filled(area, 0, t.surface().gamma_multiply(0.97));
        p.hline(area.x_range(), area.top(), Stroke::new(1_f32, t.rule()));
        let len = self.order.len();
        let range = area.shrink2(vec2(42., 0.));
        let max = len.saturating_sub(1) as f32;
        let center = pos.min(len - 1);
        let selected = Some((center, self.order[center]));
        if self.film.selected != selected {
            self.film.center = center as f32;
            self.film.selected = selected;
        }
        let id = ui.id().with("filmstrip");
        if ui.is_enabled() && !ui.memory(|m| m.any_popup_open()) && ui.rect_contains_pointer(area) {
            let delta = ui.input(|i| i.raw_scroll_delta);
            self.film.center -= (delta.x + delta.y) / 36.;
        }
        for (sign, icon, hint) in [
            (-1., controls::Icon::Back, tr("向左滚动", "Scroll left")),
            (1., controls::Icon::Next, tr("向右滚动", "Scroll right")),
        ] {
            let r = Rect::from_center_size(
                area.center() + vec2(sign * (area.width() / 2. - 21.), 0.),
                vec2(32., 40.),
            );
            let res = ui
                .interact(r, id.with(hint), Sense::click())
                .on_hover_text(hint);
            if res.clicked() {
                self.film.center += sign * (range.width() / PITCH - 1.).max(1.);
            }
            if res.hovered() {
                p.rect_filled(r, 9, settings::tint(t));
            }
            controls::draw(
                &p,
                Rect::from_center_size(r.center(), Vec2::splat(18.)),
                icon,
                t.muted(),
            );
        }
        self.film.center = self.film.center.clamp(0., max);
        let radius = (range.width() / PITCH / 2.).ceil() as usize + 1;
        let start = (self.film.center as usize).saturating_sub(radius);
        let end = (self.film.center as usize + radius + 1).min(len);
        let p = ui.painter_at(range);
        let mut clipped = ui.new_child(UiBuilder::new().max_rect(range));
        clipped.set_clip_rect(range);
        let mut jump = None;
        for j in start..end {
            let item = &self.items[self.order[j]];
            let x = (j as f32 - self.film.center) * PITCH;
            let card = Rect::from_center_size(range.center() + vec2(x, 0.), vec2(70., 60.));
            if !card.intersects(range) {
                continue;
            }
            let hit = ui
                .interact(card.intersect(range), id.with(j), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!("{}  ·  {}", j + 1, item.display_name()));
            if hit.clicked() {
                jump = Some(j)
            }
            p.rect_filled(card, 8, t.panel());
            let active = j == pos;
            if let Some(Ok(tex)) = self.loader.get(&item.path, false) {
                let angle = self.library.book.note(&item.path).rotation;
                let box_rect = card.shrink(4.);
                let box_rect = if angle % 2 == 1 {
                    Rect::from_center_size(
                        box_rect.center(),
                        vec2(box_rect.height(), box_rect.width()),
                    )
                } else {
                    box_rect
                };
                let size = tex.size_vec2();
                let (u, v) = (box_rect.width() / size.x, box_rect.height() / size.y);
                let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(u, v) / u.max(v));
                let tint = if active || hit.hovered() {
                    Color32::WHITE
                } else {
                    Color32::from_gray(214)
                };
                if angle == 0 {
                    Image::new(&tex)
                        .uv(uv)
                        .corner_radius(5)
                        .tint(tint)
                        .paint_at(&clipped, box_rect);
                } else {
                    let mut mesh = Mesh::with_texture(tex.id());
                    mesh.add_rect_with_uv(box_rect, uv, tint);
                    mesh.rotate(
                        emath::Rot2::from_angle(angle as f32 * std::f32::consts::FRAC_PI_2),
                        box_rect.center(),
                    );
                    clipped.painter().add(mesh);
                }
            } else {
                p.text(
                    card.center(),
                    Align2::CENTER_CENTER,
                    (j + 1).to_string(),
                    FontId::proportional(12.),
                    t.muted(),
                );
            }
            if active || hit.hovered() {
                p.rect_stroke(
                    card,
                    8,
                    Stroke::new(
                        if active { 2_f32 } else { 1_f32 },
                        if active { t.accent() } else { t.muted() },
                    ),
                    StrokeKind::Inside,
                );
            }
        }
        if let Some(j) = jump {
            self.direction = if j >= pos { 1 } else { -1 };
            if self.current != Some(self.order[j]) {
                self.view(self.order[j]);
            }
            self.film.center = j as f32;
            ui.ctx().request_repaint();
        }
    }
}

pub fn photo_mesh(p: &Painter, texture: TextureId, center: Pos2, size: Vec2, angle: usize) {
    let raw = if angle % 2 == 1 {
        vec2(size.y, size.x)
    } else {
        size
    };
    let mut mesh = Mesh::with_texture(texture);
    mesh.add_rect_with_uv(
        Rect::from_center_size(center, raw),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    mesh.rotate(
        emath::Rot2::from_angle(angle as f32 * std::f32::consts::FRAC_PI_2),
        center,
    );
    p.add(mesh);
}
pub struct Navigator {
    image: Rect,
    frame: Rect,
    scale: f32,
}
impl Navigator {
    pub fn layout(hit: Rect, canvas: Rect, scaled: Vec2) -> Option<Self> {
        if scaled.x <= canvas.width() + 1. && scaled.y <= canvas.height() + 1. {
            return None;
        }
        let size = vec2(
            (hit.width() * 0.22).clamp(110., 182.),
            (hit.height() * 0.22).clamp(74., 126.),
        );
        let scale = (size.x / scaled.x).min(size.y / scaled.y);
        let extent = scaled * scale;
        let bottom = hit.right_bottom() - vec2(26., 58.);
        let image = Rect::from_min_max(bottom - extent, bottom);
        let frame = Rect::from_center_size(
            image.center(),
            extent.max(Vec2::splat(20.)) + vec2(12., 12.),
        );
        Some(Self {
            image,
            frame,
            scale,
        })
    }
    fn target(&self, at: Pos2, bound: Vec2) -> Vec2 {
        ((self.image.center() - at) / self.scale).clamp(-bound, bound)
    }
    pub fn interact(&self, ui: &Ui, pan: &mut Vec2, bound: Vec2) -> bool {
        let res = ui
            .interact(
                self.frame,
                ui.id().with("navigator"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::Grab);
        if res.dragged() || res.clicked() {
            if let Some(at) = res.interact_pointer_pos() {
                *pan = self.target(at, bound);
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                return true;
            }
        }
        false
    }
    pub fn paint(&self, p: &Painter, texture: TextureId, angle: usize, pan: Vec2, canvas: Rect) {
        p.rect_filled(self.frame, 8, Color32::from_black_alpha(195));
        p.rect_stroke(
            self.frame,
            8,
            Stroke::new(1_f32, Color32::from_white_alpha(88)),
            StrokeKind::Inside,
        );
        photo_mesh(p, texture, self.image.center(), self.image.size(), angle);
        let viewport = Rect::from_center_size(
            self.image.center() - pan * self.scale,
            canvas.size() * self.scale,
        )
        .intersect(self.image);
        let shade = Color32::from_black_alpha(118);
        let r = self.image;
        for area in [
            Rect::from_min_max(r.min, pos2(r.right(), viewport.top())),
            Rect::from_min_max(pos2(r.left(), viewport.bottom()), r.max),
            Rect::from_min_max(pos2(r.left(), viewport.top()), viewport.left_bottom()),
            Rect::from_min_max(viewport.right_top(), pos2(r.right(), viewport.bottom())),
        ] {
            if area.is_positive() {
                p.rect_filled(area, 0, shade);
            }
        }
        p.rect_stroke(
            viewport,
            1,
            Stroke::new(1.7_f32, Color32::WHITE),
            StrokeKind::Inside,
        );
    }
}

#[test]
fn navigator_bounds_and_mapping() {
    let r = Rect::from_min_size(Pos2::ZERO, vec2(900., 600.));
    assert!(Navigator::layout(r, r, r.size()).is_none());
    let nav = Navigator::layout(r, r, r.size() * 3.).unwrap();
    assert_eq!(nav.target(nav.image.center(), r.size()), Vec2::ZERO);
    assert_eq!(nav.target(nav.image.left_top(), r.size()), r.size());
    assert_eq!(nav.target(nav.image.right_bottom(), r.size()), -r.size());
    assert!(r.contains_rect(nav.frame));
}

#[cfg(test)]
impl Film {
    pub fn visible(&self) -> bool {
        self.shown
    }
    pub fn position(&self) -> f32 {
        self.center
    }
}
