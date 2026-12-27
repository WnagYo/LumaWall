use super::*;
use exif::{Field, In, Tag, Value, experimental::Writer};
use image::{DynamicImage, GenericImageView};
use std::io::Cursor;
pub(crate) struct Directory(pub PathBuf);
impl Directory {
    pub fn new() -> Self {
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
        (Tag::PhotographicSensitivity, Value::Short(vec![400])),
        (Tag::LensModel, ascii("50mm")),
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
    assert!(it.exposure.iter().any(|(_, v)| v.contains("400")));
    assert!(it.exposure.iter().any(|(_, v)| v == "50mm"));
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
            "heic"|"heif"=>fs::write(&path,include_bytes!("fixtures/blue.heic")).unwrap(),
            "avif"=>fs::write(&path,include_bytes!("fixtures/blue.avif")).unwrap(),
            "svg"=>fs::write(&path,r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><rect width="8" height="4" fill="blue"/></svg>"#).unwrap(),
            "dng"|"arw"|"nef"|"cr2"|"cr3"|"raf"|"orf"|"rw2"=>{
                let mut data=std::io::Cursor::new(Vec::new());
                DynamicImage::new_rgb8(8,4).write_to(&mut data,ImageFormat::Jpeg).unwrap();
                fs::write(&path,[b"embedded preview".as_slice(),&data.into_inner()].concat()).unwrap();
                assert!(Item::load(path.clone()).embedded);
            },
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
    click(&mut app, 80., 179.);
    assert_eq!(app.page, Page::Viewer);
    click(&mut app, 665., 117.);
    assert_eq!(app.opts.wheel, wheel::Action::Navigate);
    assert!(app.opts.auto_hide_bars);
    click(&mut app, 696., 185.);
    assert!(!app.opts.auto_hide_bars);
    assert!(!app.opts.display.keep_zoom);
    click(&mut app, 696., 281.);
    assert!(app.opts.display.keep_zoom);
    click(&mut app, 696., 389.);
    assert!(!app.opts.autoplay);
    let display_y = if cfg!(windows) { 250. } else { 214. };
    click(&mut app, 80., display_y);
    assert_eq!(app.page, Page::Screen);
    click(&mut app, 660., 171.);
    assert!(app.opts.display.double_zoom);
    click(&mut app, 690., 236.);
    assert!(!app.opts.display.smooth);
    click(&mut app, 690., 366.);
    assert!(!app.opts.display.disk);
    let tools_y = display_y + 36.;
    click(&mut app, 80., tools_y);
    assert_eq!(app.page, Page::Tools);
    click(&mut app, 588., 109.);
    assert_eq!(app.opts.display.tools.strip, display::StripMode::Pinned);
    click(&mut app, 694., 177.);
    assert!(!app.opts.display.tools.map);
    click(&mut app, 694., 245.);
    assert!(!app.opts.display.tools.prefetch);
    click(&mut app, 430., 346.);
    assert_eq!(app.opts.display.tools.background, display::Backdrop::Checks);
    click(&mut app, 80., tools_y + 36.);
    assert_eq!(app.page, Page::Storage);
    click(&mut app, 518., 114.);
    assert_eq!(app.opts.display.tools.memory_mb, 128);
    click(&mut app, 684., 188.);
    assert_eq!(app.opts.display.tools.disk_mb, 2048);
    click(&mut app, 694., 260.);
    assert!(!app.opts.display.index);
    click(&mut app, 80., tools_y + 3. * 36.);
    assert_eq!(app.page, Page::Features);
    assert_eq!(app.opts.display.features, Features::default());
    for (i, y) in [147., 223., 299., 375.].into_iter().enumerate() {
        click(&mut app, 690., y);
        let f = app.opts.display.features;
        assert_eq!(
            [f.favorites, f.albums, f.similar, f.ratings],
            [true, i >= 1, i >= 2, i >= 3]
        );
    }
    click(&mut app, 627., 54.);
    assert!(app.feature_explore);
    assert!(!app.opts.display.features.allows(Cmd::Explore));
    for (i, y) in [147., 223., 299., 375.].into_iter().enumerate() {
        click(&mut app, 690., y);
        let f = app.opts.display.features;
        assert_eq!(
            [f.map, f.calendar, f.memories, f.statistics],
            [true, i >= 1, i >= 2, i >= 3]
        );
        assert!(f.favorites && f.albums && f.similar && f.ratings);
    }
    click(&mut app, 100., 143.);
    assert_eq!(app.page, Page::Wall);
    click(&mut app, 696., 253.);
    assert!(app.opts.recursive);
    #[cfg(windows)]
    {
        click(&mut app, 70., 214.);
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
    app.opts.display.features.favorites = true;
    click(&mut app, wide, pos2(65., 134.), left);
    assert!(app.starred && app.order.is_empty());
    click(&mut app, wide, pos2(65., 91.), left);
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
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
    DynamicImage::new_rgb8(160, 90)
        .save(dir.0.join("zoom.png"))
        .unwrap();
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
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

#[test]
fn date_groups_rail_and_visibility() {
    let dir = Directory::new();
    let file = dir.0.join("p.png");
    DynamicImage::new_rgb8(100, 140).save(&file).unwrap();
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    let base = app.items[0].clone();
    app.items = (0..48)
        .map(|i| {
            let mut it = base.clone();
            it.time = format!("{}.{:02}.01   12:30", 2026 - i / 24, 12 - i % 24 / 2);
            it
        })
        .collect();
    app.opts.sort = 4;
    app.filter();
    assert_eq!(app.wall.sections.len(), 24);
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.wall(ui));
            },
        );
    };
    frame(&mut app, vec![]);
    assert_eq!(app.wall.sections[0].count, 2);
    let y = app.wall.sections[1].y;
    assert!(y > app.wall.rects[0].bottom());
    assert!(app.wall.visible(y, y + 100.).len() < 5);
    let pos = pos2(1100., 195.);
    for pressed in [true, false] {
        frame(
            &mut app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    for _ in 0..6 {
        frame(&mut app, vec![]);
    }
    assert_eq!(app.timeline.active, 2);
    app.opts.sort = 5;
    app.filter();
    assert_eq!(app.wall.sections.len(), 2);
    assert_eq!(app.wall.sections[1].key, "2025");
    app.opts.sort = 0;
    app.filter();
    assert!(app.wall.sections.is_empty());
}

#[test]
fn global_favorites_restore_and_folder_changes() {
    let dir = Directory::new();
    let a = dir.0.join("A");
    let b = dir.0.join("B");
    fs::create_dir_all(&a).unwrap();
    fs::create_dir_all(&b).unwrap();
    let p = a.join("1.png");
    let q = b.join("2.png");
    let img = DynamicImage::new_rgb8(32, 48);
    img.save(&p).unwrap();
    img.save(&q).unwrap();
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), a.clone());
    let finish = |app: &mut Gallery| {
        let end = Instant::now() + Duration::from_secs(5);
        while app.loading.is_some() {
            app.poll(&ctx);
            assert!(Instant::now() < end);
            thread::sleep(Duration::from_millis(5));
        }
    };
    finish(&mut app);
    app.library.favorite(&p, Some(p.clone())).unwrap();
    app.library.favorite(&q, Some(q.clone())).unwrap();
    app.library.last = Some(library::Mark {
        path: p.clone(),
        offset: 0.6,
    });
    app.switch_collection(&ctx, true);
    finish(&mut app);
    assert_eq!(app.order.len(), 2);
    assert!(app.items.iter().any(|i| i.path == q));
    app.switch_collection(&ctx, false);
    finish(&mut app);
    assert_eq!(app.library.restore.as_ref().unwrap().path, p);
    app.view(0);
    let other = a.join("0.png");
    img.save(&other).unwrap();
    DynamicImage::new_rgb8(64, 48).save(&p).unwrap();
    let refresh = |app: &mut Gallery, complete: fn(&Gallery) -> bool| {
        let end = Instant::now() + Duration::from_secs(5);
        app.monitor.refresh();
        while !complete(app) {
            app.watch_folder(&ctx);
            assert!(Instant::now() < end);
            thread::sleep(Duration::from_millis(5));
        }
    };
    refresh(&mut app, |g| g.items.len() == 2);
    assert_eq!(app.items[app.current.unwrap()].path, p);
    assert_eq!(app.items[app.current.unwrap()].w, 64);
    fs::remove_file(&p).unwrap();
    refresh(&mut app, |g| g.items.len() == 1);
    assert_eq!(app.items[app.current.unwrap()].path, other);
}

#[test]
fn marquee_selects_intersecting_cards_only() {
    let folder = Directory::new();
    let img = DynamicImage::new_rgb8(80, 100);
    for i in 0..10 {
        img.save(folder.0.join(format!("{i}.png"))).unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), folder.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.select_mode = true;
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.wall(ui));
            },
        );
    };
    let a = pos2(260., 155.);
    let b = pos2(490., 200.);
    let click = |pos, pressed| Event::PointerButton {
        button: PointerButton::Primary,
        pressed,
        pos,
        modifiers: Modifiers::NONE,
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![Event::PointerMoved(a), click(a, true)]);
    frame(&mut app, vec![Event::PointerMoved(b)]);
    frame(&mut app, vec![click(b, false)]);
    assert_eq!(app.selected, HashSet::from([0, 1]));
}
#[test]
fn large_wall_visible_ranges_match_slow_reference() {
    let mut wall = wall::Wall::default();
    wall.configure(9., 47.);
    wall.arrange(
        (0..10000).map(|i| if i % 4 == 0 { (1200, 600) } else { (600, 900) }),
        1200.,
        200.,
    );
    for top in [0., 1000., 50000., wall.height - 510.] {
        let range = wall.visible(top, top + 510.);
        assert!(range.len() < 100);
        for (i, r) in wall.rects.iter().enumerate() {
            if r.top() <= top + 510. && r.bottom() + 47. >= top {
                assert!(range.contains(&i));
            }
        }
    }
}

// Minimal uncompressed Bayer DNG with a rotated, non-square sensor.
#[test]
fn develops_dng_without_preview() {
    let dir = Directory::new();
    let path = dir.0.join("sensor.dng");
    let mut fields: [(u16, u16, u32, u32); 16] = [
        (254, 4, 1, 0),
        (256, 4, 1, 32),
        (257, 4, 1, 16),
        (258, 3, 1, 16),
        (259, 3, 1, 1),
        (262, 3, 1, 32803),
        (273, 4, 1, 8 + 2 + 16 * 12 + 4),
        (274, 3, 1, 6),
        (277, 3, 1, 1),
        (278, 4, 1, 16),
        (279, 4, 1, 1024),
        (33421, 3, 2, 0x0002_0002),
        (33422, 1, 4, 0x0201_0100),
        (50706, 1, 4, 0x0401),
        (50707, 1, 4, 0x0101),
        (50717, 4, 1, 65535),
    ];
    fields.sort_unstable();
    let mut data = b"II*\0\x08\0\0\0\x10\0".to_vec();
    for (tag, ty, count, value) in fields {
        data.extend(tag.to_le_bytes());
        data.extend(ty.to_le_bytes());
        data.extend(count.to_le_bytes());
        data.extend(value.to_le_bytes());
    }
    data.extend([0; 4]);
    for i in 0..512u16 {
        data.extend((i * 100).to_le_bytes());
    }
    fs::write(&path, data).unwrap();
    let im = photo::read(&path).unwrap();
    let item = Item::load(path);
    assert!(!item.embedded);
    assert_eq!(im.dimensions(), (16, 32));
    assert_eq!(im.dimensions(), (item.w, item.h));
    assert_ne!(im.get_pixel(3, 2), im.get_pixel(10, 22));
}

#[test]
fn comparisons_and_details_follow_navigation() {
    let folder = Directory::new();
    for i in 0..3 {
        DynamicImage::new_rgb8(120, 80)
            .save(folder.0.join(format!("{i}.png")))
            .unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), folder.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.selected.extend([0, 2]);
    app.action(&ctx, Cmd::Compare).unwrap();
    let mut compare = app.comparison.take().unwrap();
    assert_eq!(compare.ids, [0, 2]);
    compare.step(&app.order, 1);
    assert_eq!(compare.ids, [0, 1]);
    for _ in 0..2 {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 510.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    assert!(compare.show(ui, &mut app));
                });
            },
        );
    }
    app.view(0);
    app.action(&ctx, Cmd::Info).unwrap();
    app.action(&ctx, Cmd::Next).unwrap();
    assert_eq!(app.current, Some(1));
    assert!(app.details && app.dialog.is_none());
    app.action(&ctx, Cmd::Close).unwrap();
    assert!(!app.details && app.current == Some(1));
}

#[test]
fn svg_alpha_and_invalid_size() {
    let dir = Directory::new();
    let p = dir.0.join("vector.svg");
    fs::write(&p,r#"<svg width="16" height="8" xmlns="http://www.w3.org/2000/svg"><rect width="16" height="8" fill="red" opacity="0.5"/></svg>"#).unwrap();
    let rgba = photo::read(&p).unwrap().get_pixel(3, 2);
    assert_eq!(rgba[0], 255);
    assert!((127..=128).contains(&rgba[3]));
    fs::write(
        &p,
        r#"<svg width="20000" height="20000" xmlns="http://www.w3.org/2000/svg"/>"#,
    )
    .unwrap();
    assert!(photo::read(&p).is_err());
}

#[test]
fn film_hover_click_and_scroll() {
    use display::StripMode;
    let dir = Directory::new();
    for i in 0..12 {
        DynamicImage::new_rgb8(60, 40)
            .save(dir.0.join(format!("{i}.png")))
            .unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(5);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.));
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                events,
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                app.loader.poll(ctx);
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.viewer(ui));
            },
        );
    };
    let moved = |p| vec![Event::PointerMoved(p)];
    let click = |pos, pressed| {
        vec![Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }]
    };
    frame(&mut app, moved(screen.center()));
    assert!(!app.film.visible());
    frame(&mut app, moved(pos2(500., 720.)));
    assert!(app.film.visible());
    let next = pos2(668., 629.);
    frame(&mut app, moved(next));
    assert!(app.bars.bottom);
    frame(&mut app, click(next, true));
    frame(&mut app, click(next, false));
    assert_eq!(app.current, Some(6));
    app.opts.wheel = wheel::Action::Navigate;
    frame(
        &mut app,
        vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -72.),
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(app.current, Some(6));
    assert_eq!(app.film.position(), 8.);
    assert_eq!(app.zoom, 0.);
    frame(&mut app, moved(screen.center()));
    assert!(!app.film.visible());
    app.opts.display.tools.strip = StripMode::Pinned;
    frame(&mut app, vec![]);
    assert!(app.film.visible());
    assert_eq!(app.film.position(), 6.);
    let pinned = pos2(668., 693.);
    frame(&mut app, moved(pinned));
    for pressed in [true, false] {
        frame(&mut app, click(pinned, pressed));
    }
    assert_eq!(app.current, Some(7));
    app.opts.display.tools.strip = StripMode::Off;
    frame(&mut app, moved(pos2(480., 729.)));
    assert!(!app.film.visible());
}
#[test]
fn navigate_zoomed_photo_by_clicking_map() {
    let dir = Directory::new();
    let path = dir.0.join("photo.png");
    DynamicImage::new_rgb8(240, 160).save(&path).unwrap();
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(&ctx, Options::default(), path.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(0);
    app.zoom = 10.;
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.));
    let frame = |app: &mut Gallery, events| {
        let _ = ctx.run(
            RawInput {
                events,
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                app.loader.poll(ctx);
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| app.viewer(ui));
            },
        );
    };
    for _ in 0..100 {
        frame(&mut app, vec![]);
        if app.loader.loaded(&path).is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(8));
    }
    assert!(app.loader.loaded(&path).is_some());
    let at = pos2(1120., 643.);
    frame(&mut app, vec![Event::PointerMoved(at)]);
    for pressed in [true, false] {
        frame(
            &mut app,
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert!(app.pan.x < -100. && app.pan.y < -100., "{:?}", app.pan);
    assert_eq!(app.cmd, None);
}
#[test]
fn viewer_tool_preferences_and_checker() {
    let mut opts: Options = serde_json::from_str(r#"{"display":{"disk":false}}"#).unwrap();
    assert!(!opts.display.disk);
    assert_eq!(opts.display.tools.strip, display::StripMode::Auto);
    opts.display.tools.strip = display::StripMode::Pinned;
    opts.display.tools.background = display::Backdrop::Custom;
    opts.display.tools.custom = [12, 68, 104];
    opts.display.tools.disk_mb = 128;
    opts.display.index = false;
    let prefs = Preferences::of(&opts);
    let v: Preferences = serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
    assert_eq!(prefs, v);
    assert_eq!(v.display.tools.disk_bytes(), 128 << 20);
    assert_eq!(
        viewer_tools::solid(
            v.display.tools.background,
            Theme::Paper,
            v.display.tools.custom,
            None
        ),
        Color32::from_rgb(12, 68, 104)
    );
}

#[test]
fn raw_thumbnail_can_use_preview_without_changing_original() {
    let dir = Directory::new();
    let path = dir.0.join("sample.nef");
    let mut data = Cursor::new(Vec::new());
    DynamicImage::new_rgb8(1200, 800)
        .write_to(&mut data, image::ImageFormat::Jpeg)
        .unwrap();
    let data = [b"embedded".as_slice(), data.get_ref()].concat();
    fs::write(&path, &data).unwrap();
    assert_eq!(extra::raw_preview(&path).unwrap().dimensions(), (1200, 800));
    assert_eq!(thumbnail::load(&path, None).unwrap().width(), 1024);
    assert_eq!(fs::read(path).unwrap(), data);
}

#[test]
fn keyboard_ratings_and_rotations_survive_filtering_and_restart() {
    use organize::Change;
    let dir = Directory::new();
    let path = dir.0.join("山.png");
    DynamicImage::new_rgb8(60, 30).save(&path).unwrap();
    let original = fs::read(&path).unwrap();
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.opts.display.features.ratings = true;
    app.library = library::Library::open(Some(dir.0.clone()), &HashSet::new());
    app.filter();
    assert_eq!(app.order, vec![0]);
    app.selected.insert(0);
    let press = |app: &mut Gallery, key| {
        let input = RawInput {
            events: [true, false]
                .into_iter()
                .map(|pressed| Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::default(),
                })
                .collect(),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.keys(ctx));
        let cmd = app.cmd.take().unwrap();
        app.action(&ctx, cmd).unwrap();
    };
    for key in [Key::Num4, Key::Num8, Key::P, Key::R] {
        press(&mut app, key);
    }
    app.desk.tags = "旅行 Hiking".into();
    app.apply_change(Change::Tags);
    app.library = library::Library::open(Some(dir.0.clone()), &HashSet::new());
    let note = app.library.book.note(&path);
    assert_eq!(
        (note.stars, note.color, note.flag, note.rotation),
        (4, 3, 1, 1)
    );
    app.search = "hiking".into();
    app.desk.filter = organize::Filter {
        stars: 4,
        flag: 1,
        color: 3,
        direction: 2,
        tag: "旅行".into(),
        format: "PNG".into(),
        ..Default::default()
    };
    app.filter();
    assert_eq!(app.order, vec![0]);
    app.view(0);
    assert_eq!(app.angle, 1);
    press(&mut app, Key::X);
    app.action(&ctx, Cmd::Wall).unwrap();
    assert!(app.order.is_empty() && app.selected.is_empty() && app.targets().is_empty());
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn virtual_albums_merge_across_windows_and_preserve_corrupt_library() {
    let dir = Directory::new();
    let sub = dir.0.join("sub");
    fs::create_dir(&sub).unwrap();
    let a = dir.0.join("a.png");
    let b = sub.join("b.png");
    for p in [&a, &b] {
        DynamicImage::new_rgb8(15, 20).save(p).unwrap();
    }
    let file = dir.0.join("library.json");
    fs::write(&file, r#"{"recent":[],"stars":[]}"#).unwrap();
    let open = || library::Library::open(Some(dir.0.clone()), &HashSet::new());
    let mut first = open();
    let mut second = open();
    first
        .change(|lib| {
            lib.book
                .albums
                .insert("Test".into(), HashSet::from([a.clone(), b.clone()]));
            lib.book
                .albums
                .insert("Other".into(), HashSet::from([b.clone()]));
            lib.book.notes.entry(b.clone()).or_default().stars = 5;
        })
        .unwrap();
    second.favorite(&a, Some(a.clone())).unwrap();
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.library = open();
    app.open_source(&ctx, dir.0.clone(), false, Some("Test".into()));
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    assert_eq!(app.order.len(), 2);
    assert!(app.library.stars.contains(&a));
    let dest = sub.join("new.png");
    first
        .change(|lib| lib.book.move_path(&b, Some(&dest)))
        .unwrap();
    let saved = open();
    assert_eq!(saved.book.note(&dest).stars, 5);
    assert_eq!(saved.book.albums.len(), 2);
    assert!(
        saved
            .book
            .albums
            .values()
            .all(|items| items.contains(&dest) && !items.contains(&b))
    );
    assert!(b.is_file() && !dest.exists());
    fs::write(&file, "invalid json").unwrap();
    assert!(second.change(|_| {}).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "invalid json");
}

// A real 4K image, but deterministic delivery of the directory scan. The
// second file must become visible without a second input event.
fn wheel_frame(app: &mut Gallery, ctx: &Context, unit: MouseWheelUnit, delta: f32) -> FullOutput {
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180., 734.))),
            events: vec![
                Event::PointerMoved(pos2(550., 300.)),
                Event::MouseWheel {
                    unit,
                    delta: vec2(0., delta),
                    modifiers: Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |ctx| {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| app.viewer(ui));
        },
    )
}

#[test]
fn page_4k_before_neighbors_are_known() {
    let dir = Directory::new();
    let first = dir.0.join("2.jpg");
    let next = dir.0.join("10.jpg");
    let prev = dir.0.join("1.jpg");
    DynamicImage::new_rgb8(3840, 2160).save(&first).unwrap();
    fs::copy(&first, &next).unwrap();
    fs::copy(&first, &prev).unwrap();
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(
        &ctx,
        Options {
            wheel: wheel::Action::Navigate,
            ..Default::default()
        },
        first.clone(),
    );
    let (tx, rx) = unbounded();
    app.loading = Some(rx);
    tx.send(vec![Item::load(first)]).unwrap();
    app.poll(&ctx);
    assert_eq!((app.items[0].w, app.items[0].h), (3840, 2160));
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, -1.);
    tx.send(vec![Item::load(prev), Item::load(next.clone())])
        .unwrap();
    drop(tx);
    app.poll(&ctx);
    assert_eq!(app.items[app.current.unwrap()].path, next);
    app.poll(&ctx);
    assert_eq!(app.items[app.current.unwrap()].path, next);
}

#[test]
fn page_4k_first_short_wheel_signal_and_reverse() {
    let dir = Directory::new();
    let first = dir.0.join("a.jpg");
    DynamicImage::new_rgb8(3840, 2160).save(&first).unwrap();
    for n in ["b.jpg", "c.jpg"] {
        fs::copy(&first, dir.0.join(n)).unwrap();
    }
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(
        &ctx,
        Options {
            wheel: wheel::Action::Navigate,
            ..Default::default()
        },
        dir.0.clone(),
    );
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(0);
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, -0.5);
    assert_eq!(app.current, Some(1));
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, 0.5);
    assert_eq!(app.current, Some(0));
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Point, -30.);
    assert_eq!(app.current, Some(1));
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, -1.);
    assert_eq!(app.current, Some(2));
    wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, -1.);
    assert_eq!(app.current, Some(0));
}

#[test]
fn direct_open_reads_neighbors_first_then_restores_natural_order() {
    let dir = Directory::new();
    let path = |n| dir.0.join(format!("photo {n}.png"));
    DynamicImage::new_rgb8(10, 5).save(path(0)).unwrap();
    for i in 1..140 {
        fs::copy(path(0), path(i)).unwrap();
    }
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), path(97));
    let rx = app.loading.take().unwrap();
    app.items = rx.recv().unwrap();
    let neighbors = rx.recv().unwrap();
    assert_eq!(
        neighbors
            .iter()
            .map(|it| it.path.clone())
            .collect::<Vec<_>>(),
        [path(98), path(96)]
    );
    app.items.extend(neighbors);
    app.view(0);
    app.filter();
    app.browse(-1);
    assert_eq!(app.items[app.current.unwrap()].path, path(96));
    for chunk in rx {
        app.items.extend(chunk);
        app.filter();
    }
    assert_eq!(app.order.len(), 140);
    for (n, &id) in app.order.iter().enumerate() {
        assert_eq!(app.items[id].path, path(n));
    }
    assert_eq!(app.items[app.current.unwrap()].path, path(96));
    app.opts.cycle = false;
    app.browse(90);
    assert_eq!(app.items[app.current.unwrap()].path, path(139));
    app.browse(1);
    assert_eq!(app.items[app.current.unwrap()].path, path(139));
}

#[test]
fn retained_zoom_respects_rotated_dimensions_and_resets_on_exit() {
    let dir = Directory::new();
    let a = dir.0.join("a.png");
    let b = dir.0.join("b.png");
    DynamicImage::new_rgb8(160, 90).save(&a).unwrap();
    DynamicImage::new_rgb8(45, 80).save(&b).unwrap();
    let ctx = Context::default();
    let mut app = Gallery::start(&ctx, Options::default(), dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.library.book.notes.entry(b).or_default().rotation = 1;
    app.view(0);
    app.opts.display.keep_zoom = true;
    app.zoom = 12.;
    app.pan = vec2(96., -36.);
    app.browse(1);
    assert_eq!(app.zoom, 12.);
    assert!((app.pan - vec2(48., -18.)).length() < 0.01);
    app.browse(-1);
    assert!((app.pan - vec2(96., -36.)).length() < 0.01);
    app.action(&ctx, Cmd::Wall).unwrap();
    app.view(1);
    assert_eq!(app.zoom, 0.);
    assert_eq!(app.pan, Vec2::ZERO);
    app.zoom = 8.;
    app.opts.display.keep_zoom = false;
    app.browse(-1);
    assert_eq!(app.zoom, 0.);
    let opts: Options = serde_json::from_str(r#"{"display":{"smooth":true}}"#).unwrap();
    assert!(!opts.display.keep_zoom);
}

#[test]
fn page_4k_paints_preloaded_target_on_input_frame() {
    let dir = Directory::new();
    let a = dir.0.join("a.jpg");
    let b = dir.0.join("b.jpg");
    DynamicImage::new_rgb8(3840, 2160).save(&a).unwrap();
    fs::copy(&a, &b).unwrap();
    let ctx = Context::default();
    ui::style(&ctx);
    let mut app = Gallery::start(
        &ctx,
        Options {
            wheel: wheel::Action::Navigate,
            ..Default::default()
        },
        dir.0.clone(),
    );
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(0);
    let deadline = Instant::now() + Duration::from_secs(12);
    let texture = loop {
        app.loader.poll(&ctx);
        if let Some(result) = app.loader.get(&b, true) {
            break result.unwrap();
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    };
    let out = wheel_frame(&mut app, &ctx, MouseWheelUnit::Line, -1.);
    assert_eq!(app.current, Some(1));
    assert!(
        out.shapes
            .iter()
            .any(|s| matches!(&s.shape,Shape::Mesh(m) if m.texture_id==texture.id()))
    );
}

#[test]
fn feature_switches_default_off_and_preserve_records() {
    let old: Options =
        serde_json::from_str(r#"{"display":{"scale":"Fit","tools":{"prefetch":true}}}"#).unwrap();
    assert_eq!(old.display.features, Features::default());
    let ctx = Context::default();
    let dir = Directory::new();
    let file = dir.0.join("photo.jpg");
    DynamicImage::new_rgb8(40, 20).save(&file).unwrap();
    let mut app = Gallery::start(&ctx, old, dir.0.clone());
    app.items = app.loading.take().unwrap().iter().flatten().collect();
    app.filter();
    app.view(0);
    let change = Cmd::Label(organize::Change::Rating(5));
    for cmd in [Cmd::Mark, Cmd::Albums, Cmd::Similar, Cmd::Star, change] {
        app.action(&ctx, cmd).unwrap();
        assert!(app.dialog.is_none());
    }
    assert!(app.library.stars.is_empty() && app.library.book.notes.is_empty());
    assert!(
        app.opts
            .display
            .features
            .allows(Cmd::Label(organize::Change::Rotate))
    );
    assert!(app.opts.display.features.allows(Cmd::Filter));
    let on = Features {
        favorites: true,
        albums: true,
        ratings: true,
        similar: false,
        calendar: true,
        statistics: true,
        ..Features::default()
    };
    app.opts.display.features = on;
    Preferences::of(&app.opts).store(&dir.0).unwrap();
    let mut restored = Options::default();
    Preferences::read(&dir.0).unwrap().apply(&mut restored);
    assert_eq!(restored.display.features, on);
    app.action(&ctx, change).unwrap();
    app.action(&ctx, Cmd::Star).unwrap();
    app.library
        .book
        .albums
        .insert("Album".into(), HashSet::from([file.clone()]));
    app.opts.display.features = Features::default();
    app.action(&ctx, Cmd::Star).unwrap();
    app.action(&ctx, Cmd::Label(organize::Change::Rating(0)))
        .unwrap();
    assert!(app.library.stars.contains(&file));
    assert!(app.library.book.albums["Album"].contains(&file));
    assert_eq!(app.library.book.note(&file).stars, 5);
}
