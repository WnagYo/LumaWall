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
