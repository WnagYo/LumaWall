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
