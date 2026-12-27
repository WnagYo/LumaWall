use super::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq)]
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
    Compare,
    Expand,
    Image,
    Edit,
    Sun,
    Check,
    Close,
    Sort,
    Sidebar,
    Layers,
    Album,
    Pin,
    Down,
    Mouse,
    Trash,
    Save,
    Copy,
    Rename,
    Print,
    Crop,
    Resize,
    Convert,
    External,
    Monitor,
    Text,
    Sticker,
    Help,
    Top,
    Clock,
    Adjust,
    Funnel,
    Label,
    Similar,
    Compass,
    Calendar,
    Chart,
    Memories,
}

// All glyphs share a 24-unit grid, optical stroke weight and round caps.
pub fn draw(p: &Painter, r: Rect, icon: Icon, c: Color32) {
    let k = r.width() / 24.;
    let at = |x: f32, y: f32| r.center() + vec2(x - 12., y - 12.) * k;
    let s = Stroke::new((1.85 * k).clamp(1.18, 1.75), c);
    let line = |pts: &[(f32, f32)]| {
        let points: Vec<_> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        if let (Some(first), Some(last)) = (points.first(), points.last()) {
            for &v in [first, last] {
                p.circle_filled(v, s.width / 2., c);
            }
        }
        p.add(Shape::line(points, s));
    };
    let rect = |x, y, w, h, radius: f32| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h) * k),
            (radius * k).round() as u8,
            s,
            StrokeKind::Middle,
        );
    };
    let circle = |x, y, radius: f32| {
        p.circle_stroke(at(x, y), radius * k, s);
    };
    let arc = |cx: f32, cy: f32, radius: f32, start: f32, end: f32| {
        let points: Vec<_> = (0..=32)
            .map(|i| {
                let a = (start + (end - start) * i as f32 / 32.).to_radians();
                (cx + radius * a.cos(), cy + radius * a.sin())
            })
            .collect();
        line(&points);
    };
    let curve = |q: [(f32, f32); 4]| {
        p.add(epaint::CubicBezierShape::from_points_stroke(
            q.map(|(x, y)| at(x, y)),
            false,
            Color32::TRANSPARENT,
            s,
        ));
    };
    use Icon::*;
    match icon {
        Compass => {
            circle(12., 12., 9.5);
            line(&[
                (16.6, 7.4),
                (13.8, 13.8),
                (7.4, 16.6),
                (10.2, 10.2),
                (16.6, 7.4),
            ]);
        }
        Calendar => {
            rect(2.5, 4.5, 19., 17., 3.);
            line(&[(7., 2.), (7., 7.)]);
            line(&[(17., 2.), (17., 7.)]);
            line(&[(3., 10.), (21., 10.)]);
            for x in [7., 12., 17.] {
                line(&[(x, 15.), (x, 16.)]);
            }
        }
        Chart => {
            line(&[(3., 3.), (3., 21.), (21., 21.)]);
            for (x, y) in [(8., 13.), (13., 6.), (18., 10.)] {
                line(&[(x, y), (x, 17.)]);
            }
        }
        Memories => {
            rect(2., 5., 20., 15., 3.);
            line(&[(10., 9.), (15., 12.5), (10., 16.), (10., 9.)]);
            line(&[(6., 2.), (18., 2.)]);
        }
        Funnel => {
            line(&[
                (3., 5.),
                (21., 5.),
                (14., 13.),
                (14., 19.),
                (10., 21.),
                (10., 13.),
                (3., 5.),
            ]);
        }
        Label => {
            line(&[
                (3., 4.),
                (12., 4.),
                (21., 13.),
                (13., 21.),
                (3., 11.),
                (3., 4.),
            ]);
            circle(8., 8., 1.4);
        }
        Similar => {
            rect(2., 4., 14., 14., 2.);
            circle(16., 15., 4.5);
            line(&[(19.5, 18.5), (22., 21.)]);
            line(&[(4., 14.), (8., 10.), (11., 13.)]);
        }

        Compare => {
            rect(2., 4., 8., 16., 2.);
            rect(14., 4., 8., 16., 2.);
        }
        Search => {
            circle(10.5, 10.5, 7.5);
            line(&[(16., 16.), (21., 21.)]);
        }
        Grid => {
            for x in [3., 13.5] {
                for y in [3., 13.5] {
                    rect(x, y, 7.5, 7.5, 1.9);
                }
            }
        }
        Sidebar => {
            rect(2.5, 3.5, 19., 17., 3.);
            line(&[(9., 4.), (9., 20.)]);
        }
        Folder => {
            line(&[(2., 9.), (2., 6.)]);
            curve([(2., 6.), (2., 4.5), (2.8, 3.7), (4.3, 3.7)]);
            line(&[(4.3, 3.7), (9., 3.7), (11.7, 6.2), (19.7, 6.2)]);
            curve([(19.7, 6.2), (21.2, 6.2), (22., 7.1), (22., 8.6)]);
            line(&[(22., 8.6), (22., 17.8)]);
            curve([(22., 17.8), (22., 19.4), (21.2, 20.3), (19.5, 20.3)]);
            line(&[(19.5, 20.3), (4.5, 20.3)]);
            curve([(4.5, 20.3), (2.7, 20.3), (2., 19.4), (2., 17.8)]);
            line(&[(2., 17.8), (2., 9.8), (22., 9.8)]);
        }
        Heart => {
            curve([(12., 20.5), (9., 18.), (2.3, 13.5), (2.3, 8.7)]);
            curve([(2.3, 8.7), (2.3, 3.3), (9., 1.5), (12., 6.3)]);
            curve([(12., 6.3), (15., 1.5), (21.7, 3.3), (21.7, 8.7)]);
            curve([(21.7, 8.7), (21.7, 13.5), (15., 18.), (12., 20.5)]);
        }
        Select => {
            rect(3., 3., 18., 18., 4.);
            draw(p, r, Check, c);
        }
        Check => line(&[(6., 12.), (10., 16.), (18.5, 7.5)]),
        More => {
            for x in [4.5, 12., 19.5] {
                p.circle_filled(at(x, 12.), 1.8 * k, c);
            }
        }
        Settings => {
            circle(12., 12., 3.35);
            let mut points = vec![];
            for i in 0..6 {
                for (a, radius) in [
                    (-0.46, 8.),
                    (-0.32, 8.25),
                    (-0.23, 9.65),
                    (-0.14, 10.1),
                    (0.14, 10.1),
                    (0.23, 9.65),
                    (0.32, 8.25),
                    (0.46, 8.),
                ] {
                    let angle = TAU * (i as f32 / 6. - 0.25) + a;
                    points.push(r.center() + Vec2::angled(angle) * radius * k);
                }
            }
            p.add(Shape::closed_line(points, s));
        }
        Sun => {
            circle(12., 12., 4.5);
            for i in 0..8 {
                let d = Vec2::angled(TAU * i as f32 / 8.);
                line(&[
                    (12. + d.x * 8., 12. + d.y * 8.),
                    (12. + d.x * 10.4, 12. + d.y * 10.4),
                ]);
            }
        }
        Play => {
            line(&[(6.5, 5.), (6.5, 19.)]);
            curve([(6.5, 19.), (6.5, 20.5), (7.4, 21.), (9., 20.)]);
            line(&[(9., 20.), (19.5, 13.4)]);
            curve([(19.5, 13.4), (20.9, 12.5), (20.9, 11.5), (19.5, 10.6)]);
            line(&[(19.5, 10.6), (9., 4.)]);
            curve([(9., 4.), (7.4, 3.), (6.5, 3.5), (6.5, 5.)]);
        }
        Pause => {
            for x in [7.5, 16.5] {
                line(&[(x, 5.), (x, 19.)]);
            }
        }
        Back => line(&[(15., 5.5), (8.5, 12.), (15., 18.5)]),
        Next => line(&[(9., 5.5), (15.5, 12.), (9., 18.5)]),
        Down => line(&[(6., 9.), (12., 15.), (18., 9.)]),
        Minus => line(&[(5., 12.), (19., 12.)]),
        Plus => {
            draw(p, r, Minus, c);
            line(&[(12., 5.), (12., 19.)]);
        }
        Rotate => {
            arc(12., 12., 8.25, 4., 319.);
            line(&[(18.6, 2.3), (18.6, 7.1), (13.8, 7.1)]);
        }
        Info | Clock | Help => {
            circle(12., 12., 9.3);
            if icon == Clock {
                line(&[(12., 6.5), (12., 12.), (15.6, 14.3)]);
            } else if icon == Info {
                line(&[(12., 11.), (12., 16.5)]);
                p.circle_filled(at(12., 7.5), 1.17 * k, c);
            } else {
                curve([(9.3, 9.), (10., 4.2), (18.2, 7.3), (13., 11.3)]);
                line(&[(13., 11.3), (12., 12.3), (12., 13.)]);
                p.circle_filled(at(12., 16.4), 1.2 * k, c);
            }
        }
        Expand | Fit => {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    line(&[
                        (12. + a * 4., 12. + b * 9.),
                        (12. + a * 8., 12. + b * 9.),
                        (12. + a * 9., 12. + b * 8.),
                        (12. + a * 9., 12. + b * 4.),
                    ]);
                }
            }
            if icon == Fit {
                rect(7., 8.5, 10., 7., 1.2);
            }
        }
        Album => {
            rect(2., 6., 17., 15., 3.);
            line(&[(6., 3.), (19., 3.), (21.5, 5.5), (21.5, 16.)]);
            circle(7., 11., 1.45);
            line(&[(3., 19.), (8., 14.8), (10., 16.5), (14., 12.), (19., 17.)]);
        }
        Image | Monitor => {
            rect(2., 3.5, 20., if icon == Monitor { 14. } else { 17. }, 3.);
            if icon == Monitor {
                line(&[(12., 18.), (12., 21.)]);
                line(&[(8., 21.), (16., 21.)]);
            } else {
                circle(8., 9., 1.7);
                line(&[(4., 20.), (10.5, 13.5), (13., 16.)]);
                line(&[(11.5, 17.5), (18., 11.), (21.5, 14.5)]);
            }
        }
        Edit => {
            for (x, y) in [(5., 9.), (12., 15.), (19., 7.)] {
                line(&[(x, 3.), (x, y - 2.4)]);
                circle(x, y, 2.3);
                line(&[(x, y + 2.4), (x, 21.)]);
            }
        }
        Adjust => {
            circle(12., 12., 7.);
            arc(12., 12., 4., -90., 90.);
            line(&[(12., 8.), (12., 16.)]);
        }
        Close => {
            line(&[(6., 6.), (18., 18.)]);
            line(&[(6., 18.), (18., 6.)]);
        }
        Sort => {
            line(&[(3., 5.5), (13., 5.5)]);
            line(&[(3., 11.5), (10.5, 11.5)]);
            line(&[(3., 17.5), (8., 17.5)]);
            line(&[(13.5, 15.), (17.5, 19.), (21.5, 15.)]);
            line(&[(17.5, 19.), (17.5, 4.)]);
        }
        Layers => {
            line(&[(2., 7.5), (12., 2.5), (22., 7.5), (12., 12.5), (2., 7.5)]);
            for y in [12., 16.5] {
                line(&[(2., y), (12., y + 5.), (22., y)]);
            }
        }
        Pin => {
            arc(12., 10., 7.5, 0., -180.);
            curve([(4.5, 10.), (4.5, 14.8), (10., 20.), (12., 21.7)]);
            curve([(12., 21.7), (14., 20.), (19.5, 14.8), (19.5, 10.)]);
            circle(12., 10., 2.7);
        }
        Mouse => {
            rect(5., 2., 14., 20., 7.);
            line(&[(12., 6.), (12., 10.)]);
        }
        Trash => {
            line(&[(3., 6.), (21., 6.)]);
            line(&[(9., 6.), (9., 3.), (15., 3.), (15., 6.)]);
            line(&[
                (5., 6.),
                (6., 19.5),
                (7.5, 21.),
                (16.5, 21.),
                (18., 19.5),
                (19., 6.),
            ]);
            for x in [10., 14.] {
                line(&[(x, 10.), (x, 17.)]);
            }
        }
        Save => {
            line(&[(12., 3.), (12., 15.)]);
            line(&[(7.5, 10.5), (12., 15.), (16.5, 10.5)]);
            line(&[
                (3., 15.),
                (3., 19.),
                (4.5, 20.5),
                (19.5, 20.5),
                (21., 19.),
                (21., 15.),
            ]);
        }
        Copy => {
            rect(8., 8., 13., 13., 2.7);
            line(&[
                (15.5, 5.),
                (15.5, 4.2),
                (14.3, 3.),
                (5., 3.),
                (3., 5.),
                (3., 14.3),
                (4.2, 15.5),
                (5., 15.5),
            ]);
        }
        Rename => {
            line(&[
                (3., 21.),
                (4.3, 15.),
                (16.4, 3.),
                (18., 2.5),
                (21.5, 6.),
                (21., 7.6),
                (9., 19.6),
                (3., 21.),
            ]);
            line(&[(14., 5.5), (18.5, 10.)]);
        }
        Print => {
            rect(6., 14., 12., 7., 1.);
            line(&[(6., 8.), (6., 3.), (18., 3.), (18., 8.)]);
            line(&[
                (6., 17.),
                (3., 17.),
                (2., 16.),
                (2., 10.),
                (4., 8.),
                (20., 8.),
                (22., 10.),
                (22., 16.),
                (21., 17.),
                (18., 17.),
            ]);
            line(&[(17., 11.), (18.5, 11.)]);
        }
        Crop => {
            line(&[(6., 2.), (6., 16.), (8., 18.), (22., 18.)]);
            line(&[(2., 6.), (3., 6.)]);
            line(&[(9., 6.), (16., 6.), (18., 8.), (18., 15.)]);
            line(&[(18., 21.), (18., 22.)]);
        }
        Resize => {
            line(&[(4., 14.), (4., 20.), (10., 20.)]);
            line(&[(4., 20.), (20., 4.)]);
            line(&[(14., 4.), (20., 4.), (20., 10.)]);
        }
        Convert => {
            line(&[(3., 7.), (21., 7.), (17., 3.)]);
            line(&[(21., 17.), (3., 17.), (7., 21.)]);
        }
        External => {
            line(&[
                (10., 4.),
                (5., 4.),
                (3., 6.),
                (3., 19.),
                (5., 21.),
                (18., 21.),
                (20., 19.),
                (20., 14.),
            ]);
            line(&[(10., 14.), (21., 3.)]);
            line(&[(13.5, 3.), (21., 3.), (21., 10.5)]);
        }
        Text => {
            line(&[(4., 8.), (4., 4.), (20., 4.), (20., 8.)]);
            line(&[(12., 4.), (12., 20.)]);
            line(&[(8., 20.), (16., 20.)]);
        }
        Sticker => {
            rect(3., 3., 18., 18., 4.);
            line(&[(13., 21.), (13., 15.), (15., 13.), (21., 13.)]);
        }
        Top => {
            line(&[(6., 3.), (18., 3.)]);
            line(&[
                (8., 3.),
                (8., 10.),
                (5., 13.),
                (5., 15.),
                (19., 15.),
                (19., 13.),
                (16., 10.),
                (16., 3.),
            ]);
            line(&[(12., 15.), (12., 22.)]);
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
pub fn theme_menu(ui: &mut Ui, theme: &mut Theme) {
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
}
