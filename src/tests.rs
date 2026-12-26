use super::*;
use exif::{Field, In, Tag, Value, experimental::Writer};
use image::{DynamicImage, GenericImageView};
use std::io::Cursor;
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "lumawall-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn geotagged_jpeg() {
    let dir = Directory::new();
    let path = dir.0.join("测试.jpg");
    let ascii = |s: &str| Value::Ascii(vec![s.as_bytes().to_vec()]);
    let dms = |d, m, s| Value::Rational(vec![(d, 1).into(), (m, 1).into(), (s, 1).into()]);
    let fields = [
        (Tag::Orientation, Value::Short(vec![6])),
        (Tag::GPSLatitudeRef, ascii("N")),
        (Tag::GPSLatitude, dms(39, 54, 27)),
        (Tag::GPSLongitudeRef, ascii("E")),
        (Tag::GPSLongitude, dms(116, 23, 50)),
        (Tag::DateTimeOriginal, ascii("2025:05:12 18:39:07")),
    ]
    .map(|(tag, value)| Field {
        tag,
        ifd_num: In::PRIMARY,
        value,
    });
    let mut ex = Writer::new();
    for field in &fields {
        ex.push_field(field);
    }
    let mut data = Cursor::new(Vec::new());
    ex.write(&mut data, true).unwrap();
    let mut jpeg = Cursor::new(Vec::new());
    DynamicImage::new_rgb8(64, 32)
        .write_to(&mut jpeg, image::ImageFormat::Jpeg)
        .unwrap();
    let payload = data.into_inner();
    let mut bytes = vec![255, 216, 255, 225];
    bytes.extend(((payload.len() + 8) as u16).to_be_bytes());
    bytes.extend(b"Exif\0\0");
    bytes.extend(payload);
    bytes.extend(&jpeg.into_inner()[2..]);
    fs::write(&path, bytes).unwrap();
    let it = Item::load(path.clone());
    assert!(it.place.contains("北京"), "{it:?}");
    assert_eq!(it.time, "2025.05.12   18:39");
    assert_eq!(it.source, "拍摄");
    assert_eq!((it.w, it.h), (32, 64));
    assert_eq!(photo::read(&path).unwrap().dimensions(), (32, 64));
    let out = dir.0.join("自动转正.png");
    Edit::new(Op::Auto, vec![path], true, 0, 0)
        .export(0, &out)
        .unwrap();
    assert_eq!(photo::read(&out).unwrap().dimensions(), (32, 64));
}
#[test]
fn formats_and_safe_writes() {
    let dir = Directory::new();
    let im = DynamicImage::new_rgba8(32, 16);
    for ext in photo::OUTPUT {
        let p = dir.0.join(format!("照片.{ext}"));
        photo::save(&im, &p, 92).unwrap();
        assert!(photo::save(&im, &p, 92).is_err());
        assert_eq!(photo::read(&p).unwrap().dimensions(), (32, 16));
        let it = Item::load(p);
        assert_eq!(it.source, "修改");
        assert_eq!(it.place, "地点未知");
    }
}
#[test]
fn edits_and_batch() {
    let dir = Directory::new();
    let path = dir.0.join("sample.png");
    let img = DynamicImage::new_rgb8(200, 100);
    img.save(&path).unwrap();
    let mut ed = Edit::new(Op::Crop, vec![path.clone()], false, 200, 100);
    ed.area = [12, 20, 80, 70];
    assert_eq!(ed.apply(img.clone()).unwrap().dimensions(), (80, 70));
    ed.area[1] = 90;
    assert!(ed.apply(img.clone()).is_err());
    ed.op = Op::Resize;
    ed.area = [0, 0, 40, 60];
    assert_eq!(ed.apply(img.clone()).unwrap().dimensions(), (40, 60));
    ed.op = Op::Adjust;
    ed.bright = 56;
    assert_eq!(ed.apply(img.clone()).unwrap().get_pixel(1, 1)[0], 56);
    ed.op = Op::Watermark;
    let mark = dir.0.join("watermark.png");
    DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([255, 0, 0])))
        .save(&mark)
        .unwrap();
    ed.mark = Some(mark);
    assert_ne!(ed.apply(img.clone()).unwrap().to_rgb8(), img.to_rgb8());
    if photo::FONT.is_some() {
        ed.op = Op::Text;
        ed.ratio = 0.3;
        assert_ne!(ed.apply(img.clone()).unwrap().to_rgb8(), img.to_rgb8());
    }
    ed.batch = true;
    ed.op = Op::Rename;
    ed.text = "旅途".into();
    let dst = ed.output(&dir.0, 0).unwrap();
    assert_eq!(name(&dst), "旅途0001.png");
    ed.export(0, &dst).unwrap();
    assert!(ed.export(0, &dst).is_err());
    assert_eq!(fs::read(dst).unwrap(), fs::read(path).unwrap());
    ed.text = "../outside".into();
    assert!(ed.output(&dir.0, 0).is_err());
}

#[test]
fn viewer_and_wall_wheel_routing() {
    let dir = Directory::new();
    for (i, (w, h)) in [(120, 60), (60, 120), (60, 60)].into_iter().enumerate() {
        DynamicImage::new_rgb8(w, h)
            .save(dir.0.join(format!("{i}.png")))
            .unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let opts: Options = serde_json::from_str(r#"{"size":206}"#).unwrap();
    assert_eq!(opts.wheel, wheel::Action::Zoom);
    let mut app = Gallery::start(&ctx, opts, dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    let run = |app: &mut Gallery, amount: f32, ctrl: bool| {
        let modifiers = Modifiers {
            ctrl,
            command: ctrl,
            ..Default::default()
        };
        let mut events = vec![Event::PointerMoved(pos2(300., 235.))];
        if amount != 0. {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0., amount),
                modifiers,
            });
        }
        let input = RawInput {
            events,
            modifiers,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.))),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                if app.current.is_some() {
                    app.viewer(ui)
                } else {
                    app.wall(ui)
                }
            });
        });
    };
    run(&mut app, 0., false);
    let width = app.wall.rects[0].width();
    run(&mut app, 1., true);
    assert!(app.wall.rects[0].width() > width);
    run(&mut app, -1., true);
    assert!((app.wall.rects[0].width() - width).abs() < 0.1);
    run(&mut app, -1., false);
    assert!((app.wall.rects[0].width() - width).abs() < 0.1);
    app.view(0);
    run(&mut app, 0., false);
    app.opts.wheel = wheel::Action::Navigate;
    run(&mut app, -1., false);
    assert_eq!(app.current, Some(1));
    run(&mut app, 0., false);
    assert_eq!(app.current, Some(1));
    run(&mut app, 1., false);
    assert_eq!(app.current, Some(0));
    run(&mut app, 1., true);
    assert!(app.zoom > 0.);
    assert_eq!(app.current, Some(0));
    let stored = serde_json::to_vec(&app.opts).unwrap();
    assert_eq!(
        serde_json::from_slice::<Options>(&stored).unwrap().wheel,
        wheel::Action::Navigate
    );
    app.view(1);
    app.opts.wheel = wheel::Action::Zoom;
    run(&mut app, 1., false);
    assert!(app.zoom > 0.);
    assert_eq!(app.current, Some(1));
}

#[test]
fn direct_file_open_uses_saved_wheel_and_finds_neighbors() {
    let dir = Directory::new();
    for n in [1, 2, 10] {
        let path = dir.0.join(format!("图片 {n}.jpg"));
        DynamicImage::new_rgb8(140, 80).save(path).unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let opts: Options = serde_json::from_str(r#"{"wheel":"Navigate"}"#).unwrap();
    let mut app = Gallery::start(&ctx, opts, dir.0.join("图片 2.jpg"));
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.loading.is_some() {
        app.poll(&ctx);
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(app.current, Some(0));
    assert_eq!(app.order.len(), 3);
    let run = |app: &mut Gallery, delta: f32| {
        let mut events = vec![Event::PointerMoved(pos2(450., 230.))];
        if delta != 0. {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0., delta),
                modifiers: Modifiers::default(),
            });
        }
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(980., 610.))),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.viewer(ui));
        });
    };
    run(&mut app, 0.);
    run(&mut app, -1.);
    assert_eq!(name(&app.items[app.current.unwrap()].path), "图片 10.jpg");
    run(&mut app, 1.);
    assert_eq!(name(&app.items[app.current.unwrap()].path), "图片 2.jpg");
    assert_eq!(app.zoom, 0.);
}
// Tiny independent files exercise the actual catalog and image decoders.
fn animation_fixture(path: &std::path::Path, ext: &str) {
    use image::{ImageFormat, Rgba, RgbaImage};
    let colors = [[250, 32, 10, 255], [20, 80, 245, 255]];
    let mut bytes = vec![];
    match ext {
        "gif" => {
            use image::codecs::gif::{GifEncoder, Repeat};
            let mut enc = GifEncoder::new(&mut bytes);
            enc.set_repeat(Repeat::Infinite).unwrap();
            for (i, c) in colors.into_iter().enumerate() {
                enc.encode_frame(image::Frame::from_parts(
                    RgbaImage::from_pixel(8, 4, Rgba(c)),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms([100, 200][i], 1),
                ))
                .unwrap();
            }
        }
        "apng" | "png" => {
            let mut enc = png::Encoder::new(&mut bytes, 8, 4);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_animated(2, 1).unwrap();
            let mut out = enc.write_header().unwrap();
            for (i, c) in colors.into_iter().enumerate() {
                out.set_frame_delay(i as u16 + 1, 10).unwrap();
                out.write_image_data(&c.repeat(32)).unwrap();
            }
            out.finish().unwrap();
        }
        "webp" => {
            fn chunk(buf: &mut Vec<u8>, id: &[u8], payload: &[u8]) {
                buf.extend_from_slice(id);
                buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
                buf.extend_from_slice(payload);
                if payload.len() % 2 == 1 {
                    buf.push(0)
                }
            }
            bytes.extend_from_slice(b"RIFF0000WEBP");
            chunk(&mut bytes, b"VP8X", &[2, 0, 0, 0, 7, 0, 0, 3, 0, 0]);
            chunk(&mut bytes, b"ANIM", &[0, 0, 0, 0, 1, 0]);
            for (i, c) in colors.into_iter().enumerate() {
                let mut frame = vec![0, 0, 0, 0, 0, 0, 7, 0, 0, 3, 0, 0, [100, 200][i], 0, 0, 2];
                let mut encoded = Cursor::new(vec![]);
                DynamicImage::ImageRgba8(RgbaImage::from_pixel(8, 4, Rgba(c)))
                    .write_to(&mut encoded, ImageFormat::WebP)
                    .unwrap();
                frame.extend_from_slice(&encoded.into_inner()[12..]);
                chunk(&mut bytes, b"ANMF", &frame);
            }
            let size = (bytes.len() - 8) as u32;
            bytes[4..8].copy_from_slice(&size.to_le_bytes());
        }
        _ => unreachable!(),
    }
    fs::write(path, bytes).unwrap();
}

#[test]
fn animations_use_frame_delays_and_loop_counts() {
    let dir = Directory::new();
    for ext in ["gif", "apng", "png", "webp"] {
        let path = dir.0.join(format!("two.{ext}"));
        animation_fixture(&path, ext);
        let it = Item::load(path.clone());
        assert_eq!((it.w, it.h), (8, 4), "{ext}");
        assert_eq!(photo::read(&path).unwrap().dimensions(), (8, 4));
        let mut frames = vec![];
        animation::decode(&path, it.animation.unwrap(), 64, |f| {
            frames.push((f.pixels.pixels[0], f.duration.as_millis()));
            frames.len() < 4
        })
        .unwrap();
        assert_eq!(frames.len(), if ext == "gif" { 4 } else { 2 }, "{ext}");
        assert!(frames[0].0.r() > 200 && frames[1].0.b() > 200, "{ext}");
        assert_eq!((frames[0].1, frames[1].1), (100, 200), "{ext}");
        if ext == "gif" {
            assert_eq!(frames[..2], frames[2..]);
        }
    }
}

#[test]
fn advertised_file_types_open_and_scan() {
    use image::ImageFormat;
    let dir = Directory::new();
    for &ext in catalog::FORMATS {
        let path = dir.0.join(format!("照片.{}", ext.to_uppercase()));
        match ext {
            "apng" => animation_fixture(&path, ext),
            "pbm" => fs::write(&path, b"P4\n8 4\n\x33\x66\x99\xff").unwrap(),
            "pgm" => fs::write(&path, [&b"P5\n8 4\n255\n"[..], &[127; 32]].concat()).unwrap(),
            "pnm" | "ppm" => {
                fs::write(&path, [&b"P6\n8 4\n255\n"[..], &[127; 96]].concat()).unwrap()
            }
            "pam" => fs::write(
                &path,
                [
                    &b"P7\nWIDTH 8\nHEIGHT 4\nDEPTH 3\nMAXVAL 255\nTUPLTYPE RGB\nENDHDR\n"[..],
                    &[127; 96],
                ]
                .concat(),
            )
            .unwrap(),
            _ => {
                let kind = match ext {
                    "jpg" | "jpeg" | "jfif" => ImageFormat::Jpeg,
                    _ => ImageFormat::from_extension(ext).unwrap(),
                };
                DynamicImage::new_rgb8(8, 4)
                    .save_with_format(&path, kind)
                    .unwrap();
            }
        }
        let it = Item::load(path.clone());
        assert_eq!((it.w, it.h), (8, 4), "{ext}");
        assert_eq!(photo::read(&path).unwrap().dimensions(), (8, 4), "{ext}");
        if ext == "gif" {
            animation::decode(&path, it.animation.unwrap(), 64, |_| {
                panic!("single-frame GIF should stay still")
            })
            .unwrap();
        } else if ext != "apng" {
            assert!(it.animation.is_none(), "{ext}");
        }
    }
    assert_eq!(catalog::scan(&dir.0, false).len(), catalog::FORMATS.len());
}

#[test]
fn viewer_plays_pauses_and_releases_gif() {
    let dir = Directory::new();
    let path = dir.0.join("测试.gif");
    animation_fixture(&path, "gif");
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), path);
    let deadline = Instant::now() + Duration::from_secs(5);
    let draw = |app: &mut Gallery| {
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| app.viewer(ui)).inner
        });
    };
    loop {
        app.poll(&ctx);
        if app.current.is_some() {
            draw(&mut app);
        }
        if app.player.as_ref().is_some_and(animation::Player::active) {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    let player = app.player.as_mut().unwrap();
    let t = Instant::now();
    player.toggle(t);
    assert!(player.paused());
    player.tick(&ctx, t + Duration::from_secs(20));
    player.toggle(t + Duration::from_secs(20));
    assert!(!player.paused());
    app.action(&ctx, Cmd::Wall).unwrap();
    assert!(app.player.is_none());
}
#[test]
fn settings_at_minimum_window_size() {
    use settings::Page;
    let ctx = Context::default();
    ui::style(&ctx);
    let folder = Directory::new();
    let mut app = Gallery::start(&ctx, Options::default(), folder.0.clone());
    app.dialog = Some(Cmd::Settings);
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 510.))),
                events,
                ..Default::default()
            },
            |ctx| app.dialogs(ctx),
        );
    };
    for _ in 0..3 {
        frame(&mut app, vec![]);
    }
    let click = |app: &mut Gallery, x, y| {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::default(),
                    },
                ],
            );
        }
    };
    click(&mut app, 448., 170.);
    assert_eq!(app.opts.theme, Theme::Dark);
    click(&mut app, 670., 296.);
    assert_eq!(app.opts.language, Language::English);
    click(&mut app, 80., 200.);
    assert_eq!(app.page, Page::Viewer);
    click(&mut app, 665., 117.);
    assert_eq!(app.opts.wheel, wheel::Action::Navigate);
    assert!(app.opts.auto_hide_bars);
    click(&mut app, 696., 185.);
    assert!(!app.opts.auto_hide_bars);
    click(&mut app, 696., 389.);
    assert!(!app.opts.autoplay);
    let display_y = if cfg!(windows) { 286. } else { 243. };
    click(&mut app, 80., display_y);
    assert_eq!(app.page, Page::Screen);
    click(&mut app, 660., 171.);
    assert!(app.opts.display.double_zoom);
    click(&mut app, 690., 236.);
    assert!(!app.opts.display.smooth);
    click(&mut app, 690., 366.);
    assert!(!app.opts.display.disk);
    click(&mut app, 100., 158.);
    assert_eq!(app.page, Page::Wall);
    click(&mut app, 696., 286.);
    assert!(app.opts.recursive);
    #[cfg(windows)]
    {
        click(&mut app, 70., 243.);
        assert_eq!(app.page, Page::Types);
        click(&mut app, 530., 106.);
        assert_eq!(app.opts.language, Language::English);
        click(&mut app, 245., 202.);
        assert!(app.formats.extensions.contains("png"));
    }
}

#[test]
fn old_preferences_keep_autoplay_on() {
    let old: Preferences =
        serde_json::from_str(r#"{"theme":"Dark","wheel":"Navigate","language":"English"}"#)
            .unwrap();
    assert!(old.autoplay);
    assert!(old.auto_hide_bars);
    assert!(!old.compact);
    assert_eq!(old.language, Language::English);
    assert_eq!(old.wheel, wheel::Action::Navigate);
}

#[test]
fn sidebar_viewer_and_context_controls() {
    let folder = Directory::new();
    for i in 0..2 {
        DynamicImage::new_rgb8(120, 80)
            .save(folder.0.join(format!("photo{i}.png")))
            .unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), folder.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    let frame = |app: &mut Gallery, size, events| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    if app.current.is_some() {
                        app.viewer(ui)
                    } else {
                        app.wall(ui)
                    }
                });
            },
        );
    };
    let click = |app: &mut Gallery, size, pos, button| {
        frame(app, size, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                size,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    };
    let wide = vec2(1180., 734.);
    let small = vec2(760., 510.);
    let left = PointerButton::Primary;
    click(&mut app, wide, pos2(155., 36.), left);
    assert!(app.opts.compact);
    click(&mut app, wide, pos2(37., 36.), left);
    assert!(!app.opts.compact);
    click(&mut app, wide, pos2(65., 134.), left);
    assert!(app.starred && app.order.is_empty());
    click(&mut app, wide, pos2(65., 91.), left);
    assert_eq!(app.order.len(), 2);
    click(&mut app, wide, pos2(738., 36.), left);
    frame(&mut app, wide, vec![Event::Text("photo1".into())]);
    assert_eq!(app.order.len(), 1);
    click(&mut app, wide, pos2(905., 36.), left);
    assert_eq!(app.order.len(), 2);
    click(&mut app, small, pos2(723., 36.), left);
    assert!(!app.opts.compact);
    frame(
        &mut app,
        small,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    app.view(0);
    click(&mut app, small, pos2(435., 32.), left);
    assert_eq!(app.cmd.take(), Some(Cmd::Next));
    click(&mut app, small, pos2(384., 478.), left);
    assert!(app.zoom > 0.);
    click(&mut app, small, pos2(438., 478.), left);
    assert_eq!(app.zoom, 0.);
    click(&mut app, wide, pos2(700., 108.), PointerButton::Secondary);
    for _ in 0..3 {
        frame(&mut app, wide, vec![]);
    }
    click(&mut app, wide, pos2(772., 130.), left);
    assert_eq!(app.cmd.take(), Some(Cmd::Copy));
}

#[test]
fn viewer_auto_hide_tracks_edges_menus_and_dragging() {
    let folder = Directory::new();
    DynamicImage::new_rgb8(600, 800)
        .save(folder.0.join("portrait.png"))
        .unwrap();
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), folder.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(0);
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.))),
                ..Default::default()
            },
            |ctx| {
                app.keys(ctx);
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.viewer(ui));
            },
        );
        (app.bars.top, app.bars.bottom)
    };
    let center = pos2(590., 367.);
    let top = pos2(590., 12.);
    let bottom = pos2(1040., 702.);
    let moved = |p| vec![Event::PointerMoved(p)];
    let button = |pos, pressed| {
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]
    };
    // At 100%, this photo can pan 33 points vertically in the full canvas.
    app.zoom = 1.;
    app.pan.y = 100.;
    assert_eq!(frame(&mut app, moved(center)), (false, false));
    assert_eq!(app.pan.y, 33.);
    assert_eq!(frame(&mut app, moved(top)), (true, false));
    assert_eq!(frame(&mut app, moved(pos2(590., 61.))), (true, false));
    assert_eq!(frame(&mut app, moved(center)), (false, false));
    assert_eq!(frame(&mut app, moved(bottom)), (false, true));
    frame(&mut app, button(bottom, true));
    frame(&mut app, button(bottom, false));
    assert!(ctx.memory(|m| m.any_popup_open()));
    assert_eq!(frame(&mut app, moved(pos2(1040., 633.))), (false, true));
    frame(
        &mut app,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(!ctx.memory(|m| m.any_popup_open()));
    assert_eq!(app.cmd, None);
    assert_eq!(frame(&mut app, vec![Event::PointerGone]), (false, false));
    frame(&mut app, moved(center));
    frame(&mut app, button(center, true));
    assert_eq!(frame(&mut app, moved(top)), (false, false));
    assert!(app.pan.y < 0.);
    frame(&mut app, button(top, false));
    app.opts.auto_hide_bars = false;
    app.pan.y = 120.;
    assert_eq!(frame(&mut app, moved(center)), (true, true));
    assert_eq!(app.pan.y, 97.);
    app.opts.auto_hide_bars = true;
    assert_eq!(frame(&mut app, moved(bottom)), (false, true));
    assert_eq!(app.pan.y, 33.);
}

#[test]
fn smooth_zoom_preserves_pointer_and_resets_on_page_change() {
    let dir = Directory::new();
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    let pt = vec2(70., 23.);
    app.scale_by(1., 2., 1., pt);
    app.animate_zoom(&ctx);
    assert!(app.zoom > 1. && app.zoom < 2.);
    assert!(((pt - app.pan) / app.zoom - pt).length() < 0.01);
    for _ in 0..80 {
        app.animate_zoom(&ctx);
    }
    assert_eq!(app.zoom, 2.);
    app.scale_by(2., 1.25, 1., pt);
    app.view(0);
    assert!(app.motion.target.is_none());
    assert_eq!(app.pan, Vec2::ZERO);
}
