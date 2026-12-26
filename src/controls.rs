use super::*;
use std::f32::consts::TAU;
#[derive(Clone, Copy)]
pub enum Icon {
    Folder,
    Search,
    Grid,
    Heart,
    Select,
    More,
    Settings,
    Play,
    Pause,
    Back,
    Next,
    Fit,
    Minus,
    Plus,
    Rotate,
    Info,
    Expand,
    Image,
    Edit,
    Sun,
    Check,
    Close,
    Sort,
}
pub fn draw(p: &Painter, r: Rect, icon: Icon, c: Color32) {
    let at = |x: f32, y: f32| r.center() + vec2(x - 12., y - 12.) * (r.width() / 24.);
    let s = Stroke::new(1.55_f32, c);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), s));
    };
    let rect = |x, y, w, h, radius: u8| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h) * (r.width() / 24.)),
            radius,
            s,
            StrokeKind::Middle,
        );
    };
    let circle = |x, y, k| {
        p.circle_stroke(at(x, y), k * r.width() / 24., s);
    };
    use Icon::*;
    match icon {
        Search => {
            circle(10., 10., 7.);
            line(&[(15., 15.), (21., 21.)]);
        }
        Grid => {
            for x in [3., 14.] {
                for y in [3., 14.] {
                    rect(x, y, 7., 7., 1);
                }
            }
        }
        Folder => {
            line(&[
                (2., 9.),
                (2., 5.),
                (3., 4.),
                (9., 4.),
                (11., 6.),
                (20., 6.),
                (22., 8.),
                (22., 18.),
                (20., 20.),
                (4., 20.),
                (2., 18.),
                (2., 9.),
                (22., 9.),
            ]);
        }
        Heart => {
            let points = (0..=48)
                .map(|i| {
                    let t = TAU * i as f32 / 48.;
                    at(
                        12. + 9.5 * t.sin().powi(3),
                        11.5 - 0.56
                            * (13. * t.cos()
                                - 5. * (2. * t).cos()
                                - 2. * (3. * t).cos()
                                - (4. * t).cos()),
                    )
                })
                .collect();
            p.add(Shape::line(points, s));
        }
        Select => {
            rect(3., 3., 18., 18., 4);
            draw(p, r, Check, c);
        }
        Check => line(&[(7., 12.), (10.5, 15.5), (17., 8.5)]),
        More => {
            for x in [5., 12., 19.] {
                p.circle_filled(at(x, 12.), 1.6, c);
            }
        }
        Settings => {
            circle(12., 12., 3.);
            let points = (0..=32)
                .map(|i| {
                    let t = TAU * i as f32 / 32.;
                    let k = if i % 4 == 0 || i % 4 == 1 { 10. } else { 8. };
                    at(12. + k * t.cos(), 12. + k * t.sin())
                })
                .collect();
            p.add(Shape::line(points, s));
        }
        Sun => {
            circle(12., 12., 5.);
            for i in 0..8 {
                let d = Vec2::angled(TAU * i as f32 / 8.);
                p.line_segment([r.center() + d * 7., r.center() + d * 9.], s);
            }
        }
        Play => line(&[(7., 4.), (20., 12.), (7., 20.), (7., 4.)]),
        Pause => {
            for x in [8., 16.] {
                line(&[(x, 5.), (x, 19.)]);
            }
        }
        Back => line(&[(15., 5.), (8., 12.), (15., 19.)]),
        Next => line(&[(9., 5.), (16., 12.), (9., 19.)]),
        Minus => line(&[(5., 12.), (19., 12.)]),
        Plus => {
            draw(p, r, Minus, c);
            line(&[(12., 5.), (12., 19.)]);
        }
        Rotate => {
            line(&[(14., 2.), (18., 6.), (14., 10.)]);
            line(&[
                (18., 6.),
                (11., 6.),
                (7., 7.),
                (4., 10.),
                (4., 15.),
                (6., 18.),
                (10., 20.),
                (16., 20.),
                (20., 16.),
                (20., 12.),
            ]);
        }
        Info => {
            circle(12., 12., 9.);
            line(&[(12., 11.), (12., 16.)]);
            p.circle_filled(at(12., 7.6), 1.1, c);
        }
        Expand | Fit => {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    line(&[
                        (12. + a * 4., 12. + b * 9.),
                        (12. + a * 9., 12. + b * 9.),
                        (12. + a * 9., 12. + b * 4.),
                    ]);
                }
            }
            if matches!(icon, Fit) {
                rect(7., 9., 10., 6., 1)
            }
        }
        Image => {
            rect(2., 4., 20., 16., 3);
            circle(8., 9., 1.6);
            line(&[(3., 18.), (9., 12.), (12., 15.), (16., 10.), (22., 16.)]);
        }
        Edit => {
            for (x, y) in [(5., 9.), (12., 15.), (19., 7.)] {
                line(&[(x, 3.), (x, y - 2.)]);
                circle(x, y, 2.);
                line(&[(x, y + 2.), (x, 21.)]);
            }
        }
        Close => {
            line(&[(6., 6.), (18., 18.)]);
            line(&[(6., 18.), (18., 6.)]);
        }
        Sort => {
            line(&[(3., 6.), (14., 6.)]);
            line(&[(3., 12.), (11., 12.)]);
            line(&[(3., 18.), (8., 18.)]);
            line(&[(14., 15.), (18., 19.), (22., 15.)]);
            line(&[(18., 19.), (18., 5.)]);
        }
    }
}
pub fn icon(ui: &mut Ui, icon: Icon, hint: &str, active: bool) -> Response {
    let (r, response) = ui.allocate_exact_size(Vec2::splat(32.), Sense::click());
    let c = if active {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color()
    };
    if response.hovered() || active {
        ui.painter().rect_filled(
            r,
            8,
            if active {
                c.gamma_multiply(0.14)
            } else {
                ui.visuals().widgets.hovered.weak_bg_fill
            },
        );
    }
    draw(
        ui.painter(),
        Rect::from_center_size(r.center(), Vec2::splat(21.)),
        icon,
        c,
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(hint)
}
pub fn popup(ui: &mut Ui, res: &Response, add: impl FnOnce(&mut Ui)) {
    let id = res.id.with("flyout");
    if res.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    popup::popup_above_or_below_widget(
        ui,
        id,
        res,
        if res.rect.center().y > ui.ctx().screen_rect().center().y {
            AboveOrBelow::Above
        } else {
            AboveOrBelow::Below
        },
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(162.);
            add(ui);
        },
    );
}
pub fn appearance(ui: &mut Ui, theme: &mut Theme) {
    let b = icon(ui, Icon::Sun, tr("切换界面", "Appearance"), false);
    popup(ui, &b, |ui| {
        for t in Theme::ALL {
            let (r, res) = ui.allocate_exact_size(vec2(184., 50.), Sense::click());
            if res.hovered() || t == *theme {
                ui.painter()
                    .rect_filled(r, 6, ui.visuals().widgets.hovered.weak_bg_fill);
            }
            let p = ui.painter();
            let start = r.left_center() + vec2(7., -16.);
            p.rect_filled(Rect::from_min_size(start, vec2(46., 32.)), 4, t.surface());
            let gap = if t == Theme::Edge { 1. } else { 3. };
            for (i, h) in [21., 15., 19.].iter().enumerate() {
                p.rect_filled(
                    Rect::from_min_size(start + vec2(4. + 13. * i as f32, 5.), vec2(13. - gap, *h)),
                    1,
                    [
                        Color32::from_rgb(235, 120, 76),
                        Color32::from_rgb(101, 138, 174),
                        Color32::from_rgb(107, 149, 112),
                    ][i],
                );
            }
            p.text(
                r.left_center() + vec2(65., 0.),
                Align2::LEFT_CENTER,
                t.label(),
                FontId::proportional(15.),
                ui.visuals().text_color(),
            );
            if t == *theme {
                draw(
                    p,
                    Rect::from_center_size(r.right_center() - vec2(18., 0.), Vec2::splat(21.)),
                    Icon::Check,
                    ui.visuals().selection.stroke.color,
                );
            }
            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *theme = t;
                ui.memory_mut(|m| m.close_popup());
            }
        }
    })
}
pub fn wheel_menu(ui: &mut Ui, action: &mut wheel::Action) {
    let label = if *action == wheel::Action::Zoom {
        tr("滚轮 · 缩放", "Wheel · Zoom")
    } else {
        tr("滚轮 · 翻页", "Wheel · Browse")
    };
    ui.menu_button(label, |ui| {
        ui.set_min_width(194.);
        for (mode, label) in [
            (
                wheel::Action::Navigate,
                tr("滚轮切换上 / 下一张", "Previous / next photo"),
            ),
            (wheel::Action::Zoom, tr("滚轮缩放图片", "Zoom photo")),
        ] {
            if ui.selectable_value(action, mode, label).clicked() {
                ui.close_menu();
            }
        }
        ui.separator();
        ui.label(
            RichText::new(tr("Ctrl + 滚轮始终缩放", "Ctrl + wheel always zooms"))
                .size(13.)
                .weak(),
        );
    });
}
