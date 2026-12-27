use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cards {
    pub gap: u8,
    pub radius: u8,
    pub title: u8,
}
impl Cards {
    pub fn theme(t: Theme) -> Self {
        Self {
            gap: t.gap() as u8,
            radius: t.radius(),
            title: if t == Theme::Paper { 14 } else { 16 },
        }
    }
}
#[derive(Default)]
pub struct Marquee {
    start: Option<Pos2>,
    original: HashSet<usize>,
}
impl Marquee {
    pub fn update(
        &mut self,
        ui: &Ui,
        offset: Vec2,
        wall: &wall::Wall,
        order: &[usize],
        selected: &mut HashSet<usize>,
        accent: Color32,
    ) {
        let (down, pressed, pos, add) = ui.input(|i| {
            (
                i.pointer.primary_down(),
                i.pointer.primary_pressed(),
                i.pointer.interact_pos(),
                i.modifiers.command || i.modifiers.shift,
            )
        });
        if !down || !ui.is_enabled() || ui.memory(|m| m.any_popup_open()) {
            self.start = None;
            return;
        }
        let Some(pos) = pos else { return };
        if pressed {
            self.start = ui
                .clip_rect()
                .shrink2(vec2(6., 0.))
                .contains(pos)
                .then_some(pos - offset);
            self.original.clear();
            if add {
                self.original.extend(selected.iter().copied());
            }
        }
        let Some(start) = self.start else { return };
        if (start + offset).distance(pos) < 6. {
            return;
        }
        let rect = Rect::from_two_pos(start, pos - offset);
        selected.clone_from(&self.original);
        for &idx in wall.visible(rect.top(), rect.bottom()) {
            if rect.intersects(wall.rects[idx]) {
                selected.insert(order[idx]);
            }
        }
        ui.painter().rect(
            rect.translate(offset),
            3,
            accent.gamma_multiply(0.15),
            Stroke::new(1_f32, accent),
            StrokeKind::Inside,
        );
    }
}
