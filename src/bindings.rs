use super::*;
use organize::Change::*;
use std::collections::BTreeMap;

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Bindings {
    keys: BTreeMap<String, String>,
    mouse: usize,
}
fn actions() -> [(Cmd, Key, &'static str); 12] {
    use Cmd::*;
    [
        (Mark, Key::L, tr("评分与标记", "Rate & label")),
        (Albums, Key::A, tr("我的相册", "Albums")),
        (Filter, Key::S, tr("智能筛选", "Filters")),
        (Similar, Key::M, tr("相似图片", "Similar photos")),
        (Label(Flag(1)), Key::P, tr("精选", "Pick")),
        (Label(Flag(-1)), Key::X, tr("待删除", "Reject")),
        (Label(Flag(0)), Key::U, tr("取消标记", "Unflag")),
        (Label(Rotate), Key::R, tr("顺时针旋转", "Rotate clockwise")),
        (Star, Key::H, tr("收藏", "Favorite")),
        (Info, Key::I, tr("图片信息", "Photo information")),
        (Compare, Key::C, tr("双图对比", "Compare")),
        (Top, Key::T, tr("窗口置顶", "Always on top")),
    ]
}
const OPTIONS: &str = "ABCDEGHIJKLMNOPQRSTUVWXYZ";
impl Bindings {
    fn key(&self, base: Key) -> Key {
        self.keys
            .get(base.name())
            .and_then(|s| Key::from_name(s))
            .unwrap_or(base)
    }
    fn set(&mut self, base: Key, to: Key) {
        let old = self.key(base);
        for (_, other, _) in actions() {
            if other != base && self.key(other) == to {
                self.keys.insert(other.name().into(), old.name().into());
                break;
            }
        }
        self.keys.insert(base.name().into(), to.name().into());
    }
    pub fn lookup(&self, ctx: &Context, viewer: bool) -> Option<Cmd> {
        ctx.input(|input| {
            if viewer && input.pointer.button_clicked(PointerButton::Middle) {
                return [
                    None,
                    Some(Cmd::Full),
                    Some(Cmd::Star),
                    Some(Cmd::Mark),
                    Some(Cmd::Label(Rotate)),
                ]
                .get(self.mouse)
                .copied()
                .flatten();
            }
            if input.modifiers.command || input.modifiers.alt {
                return None;
            }
            let k = input.events.iter().find_map(|e| match e {
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    repeat: false,
                    ..
                } if !modifiers.command && !modifiers.alt => Some(*key),
                _ => None,
            })?;
            for (i, digit) in [
                Key::Num0,
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ]
            .into_iter()
            .enumerate()
            {
                if digit == k {
                    return Some(Cmd::Label(if i <= 5 {
                        Rating(i as u8)
                    } else {
                        Color(i as u8 - 5)
                    }));
                }
            }
            actions()
                .into_iter()
                .find(|(_, base, _)| self.key(*base) == k)
                .map(|(c, _, _)| c)
        })
    }
    pub fn hint(&self, cmd: Cmd) -> Option<&'static str> {
        actions()
            .into_iter()
            .find(|(c, _, _)| *c == cmd)
            .map(|(_, base, _)| self.key(base).name())
    }
    pub fn show(&mut self, ctx: &Context, t: Theme, features: Features) -> bool {
        let mut close = false;
        let modal = Modal::new(Id::new("bindings"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(t.panel())
                    .inner_margin(22)
                    .corner_radius(16),
            )
            .show(ctx, |ui| {
                ui.set_width(510.);
                ui.spacing_mut().item_spacing = vec2(12., 12.);
                ui.label(
                    RichText::new(tr("自定义快捷键", "Customize shortcuts"))
                        .font(ui::title_font(19.)),
                );
                ui.label(
                    RichText::new(tr(
                        "重复的按键会自动交换。F 保留给胶片栏。",
                        "Reusing a key swaps actions. F controls the filmstrip.",
                    ))
                    .size(13.)
                    .color(t.muted()),
                );
                ui.separator();
                ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 250.).min(400.))
                    .show(ui, |ui| {
                        Grid::new("letters").spacing(vec2(13., 12.)).show(ui, |ui| {
                            for (i, (_, base, label)) in actions()
                                .into_iter()
                                .filter(|(c, _, _)| features.allows(*c))
                                .enumerate()
                            {
                                ui.add_sized([128., 25.], Label::new(label));
                                ComboBox::from_id_salt(("action", base))
                                    .width(76.)
                                    .selected_text(self.key(base).name())
                                    .show_ui(ui, |ui| {
                                        for v in OPTIONS.chars() {
                                            let Some(k) = Key::from_name(&v.to_string()) else {
                                                continue;
                                            };
                                            if ui
                                                .selectable_label(self.key(base) == k, k.name())
                                                .clicked()
                                            {
                                                self.set(base, k);
                                            }
                                        }
                                    });
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(tr("单图 · 鼠标中键", "Viewer · Middle button"));
                            let choices = [
                                tr("无操作", "None"),
                                tr("切换全屏", "Full screen"),
                                tr("收藏", "Favorite"),
                                tr("评分与标记", "Rate & label"),
                                tr("旋转", "Rotate"),
                            ];
                            let visible = |i| match i {
                                2 => features.favorites,
                                3 => features.ratings,
                                _ => true,
                            };
                            ComboBox::from_id_salt("mouse")
                                .selected_text(
                                    choices[if visible(self.mouse) {
                                        self.mouse.min(4)
                                    } else {
                                        0
                                    }],
                                )
                                .show_ui(ui, |ui| {
                                    for (i, value) in
                                        choices.iter().enumerate().filter(|(i, _)| visible(*i))
                                    {
                                        ui.selectable_value(&mut self.mouse, i, *value);
                                    }
                                });
                        });
                        if features.ratings {
                            ui.label(
                            RichText::new(tr(
                                "1–5 评分，0 清除评分，6–9 红、黄、绿、蓝标签",
                                "1–5 rate, 0 clears rating, 6–9 label red, yellow, green or blue",
                            ))
                            .size(12.)
                            .color(t.muted()),
                        );
                        }
                    });
                ui.horizontal(|ui| {
                    if ui.button(tr("恢复默认", "Reset defaults")).clicked() {
                        *self = Self::default();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = ui::primary(ui, tr("完成", "Done")).clicked();
                    });
                });
            });
        close || modal.should_close()
    }
}
#[test]
fn assignments_swap_and_survive_reload() {
    let mut b = Bindings::default();
    b.set(Key::C, Key::I);
    let b: Bindings = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
    assert_eq!(b.key(Key::C), Key::I);
    assert_eq!(b.key(Key::I), Key::C);
}
