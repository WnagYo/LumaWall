use chrono::{DateTime, Local, NaiveDateTime};
use exif::{Exif, In, Tag, Value};
use image::{ImageDecoder, ImageReader, metadata::Orientation};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::LazyLock,
};
pub const FORMATS: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "bmp", "webp", "gif", "tiff", "tif", "ico", "pnm", "ppm", "qoi",
    "tga",
];
pub fn supported(p: &Path) -> bool {
    p.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| FORMATS.iter().any(|ext| s.eq_ignore_ascii_case(ext)))
}
pub fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn home() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("LumaWall")
}
pub fn examples() -> PathBuf {
    home().join("示例画廊")
}
const PLACES: [&str; 12] = [
    "喜马拉雅山",
    "太平洋",
    "富士山",
    "热带雨林",
    "星际漫游",
    "黄金海岸",
    "纽约",
    "多洛米蒂",
    "西西里",
    "撒哈拉",
    "南太平洋",
    "托斯卡纳",
];
pub fn samples() -> Result<(), Box<dyn std::error::Error>> {
    let dir = examples();
    std::fs::create_dir_all(&dir)?;
    if dir.join(".ready").exists() {
        return Ok(());
    }
    let sheet = image::load_from_memory(include_bytes!("Art.png"))?;
    let (w, h) = (sheet.width() / 4, sheet.height() / 3);
    for (i, place) in PLACES.iter().enumerate() {
        let path = dir.join(format!("{:02} {place}.png", i + 1));
        let height = [455, 392, 170, 445, 166, 348, 431, 162, 388, 370, 459, 164][i];
        let x = i as u32 % 4 * w + 3;
        let y = i as u32 / 4 * h + (h - height) / 2;
        if !path.exists() {
            sheet.crop_imm(x, y, w - 6, height).save(path)?;
        }
    }
    std::fs::write(dir.join(".ready"), b"1")?;
    Ok(())
}
type City = (f64, f64, &'static str, &'static str);
static CITIES: LazyLock<Vec<City>> = LazyLock::new(|| {
    include_str!("cities.tsv")
        .lines()
        .filter_map(|l| {
            let mut a = l.split('\t');
            Some((
                a.next()?.parse().ok()?,
                a.next()?.parse().ok()?,
                a.next()?,
                a.next()?,
            ))
        })
        .collect()
});

pub fn nearby(lat: f64, lon: f64) -> String {
    let mut best = 0.45_f64.powi(2);
    let mut result = format!("{lat:.3}°, {lon:.3}°");
    let scale = lat.to_radians().cos();
    for &(y, x, n, country) in CITIES.iter() {
        if (y - lat).abs() > 0.45 {
            continue;
        }
        let dx = (x - lon).abs();
        let d = (y - lat).powi(2) + (dx.min(360. - dx) * scale).powi(2);
        if d < best {
            best = d;
            result = format!("{n} · {country}");
        }
    }
    result
}
fn gps(ex: &Exif, tag: Tag, sign: Tag) -> Option<f64> {
    let Value::Rational(v) = &ex.get_field(tag, In::PRIMARY)?.value else {
        return None;
    };
    let Value::Ascii(s) = &ex.get_field(sign, In::PRIMARY)?.value else {
        return None;
    };
    let d = v.first()?.to_f64() + v.get(1)?.to_f64() / 60. + v.get(2)?.to_f64() / 3600.;
    let f = match s.first()?.first()? {
        b'S' | b'W' => -1.,
        b'N' | b'E' => 1.,
        _ => return None,
    };
    d.is_finite().then_some(d * f)
}

#[derive(Clone, Debug)]
pub struct Item {
    pub path: PathBuf,
    pub w: u32,
    pub h: u32,
    pub place: String,
    pub time: String,
    pub source: &'static str,
    pub coords: Option<(f64, f64)>,
    pub camera: String,
    pub bytes: u64,
}
impl Item {
    pub fn load(path: PathBuf) -> Self {
        let meta = path.metadata().ok();
        let ex = File::open(&path).ok().and_then(|f| {
            exif::Reader::new()
                .read_from_container(&mut BufReader::new(f))
                .ok()
        });
        let text = |t| -> Option<String> {
            let Value::Ascii(v) = &ex.as_ref()?.get_field(t, In::PRIMARY)?.value else {
                return None;
            };
            Some(String::from_utf8_lossy(v.first()?).trim().to_owned())
        };
        let coords = ex.as_ref().and_then(|e| {
            let a = gps(e, Tag::GPSLatitude, Tag::GPSLatitudeRef)?;
            let b = gps(e, Tag::GPSLongitude, Tag::GPSLongitudeRef)?;
            (a.abs() <= 90. && b.abs() <= 180. && (a != 0. || b != 0.)).then_some((a, b))
        });
        let mut place = coords
            .map(|(a, b)| nearby(a, b))
            .unwrap_or_else(|| "地点未知".into());
        let shot = text(Tag::DateTimeOriginal)
            .and_then(|s| NaiveDateTime::parse_from_str(&s, "%Y:%m:%d %H:%M:%S").ok());
        let (mut time, mut source) = if let Some(t) = shot {
            (t.format("%Y.%m.%d   %H:%M").to_string(), "拍摄")
        } else {
            (
                meta.as_ref()
                    .and_then(|m| m.modified().ok())
                    .map(|m| {
                        DateTime::<Local>::from(m)
                            .format("%Y.%m.%d   %H:%M")
                            .to_string()
                    })
                    .unwrap_or_else(|| "时间未知".into()),
                "修改",
            )
        };
        if path.parent() == Some(examples().as_path()) {
            for (i, p) in PLACES.iter().enumerate() {
                if name(&path) == format!("{:02} {p}.png", i + 1) {
                    place = p.to_string();
                    time = format!(
                        "2026.{:02}.{:02}   {:02}:{:02}",
                        12 - i,
                        4 + i * 2,
                        [6, 21, 9, 14, 23, 12, 18, 7, 15, 17, 10, 16][i],
                        (i * 13 + 12) % 60
                    );
                    source = "示例";
                }
            }
        }
        let (w, h) = (|| {
            let mut dec = ImageReader::open(&path)
                .ok()?
                .with_guessed_format()
                .ok()?
                .into_decoder()
                .ok()?;
            let (w, h) = dec.dimensions();
            let flipped = matches!(
                dec.orientation().ok(),
                Some(
                    Orientation::Rotate90
                        | Orientation::Rotate270
                        | Orientation::Rotate90FlipH
                        | Orientation::Rotate270FlipH
                )
            );
            Some(if flipped { (h, w) } else { (w, h) })
        })()
        .unwrap_or((0, 0));
        Self {
            w,
            h,
            place,
            time,
            source,
            coords,
            camera: text(Tag::Model).unwrap_or_default(),
            bytes: meta.map(|m| m.len()).unwrap_or(0),
            path,
        }
    }
}

pub fn scan(root: &Path, recursive: bool) -> Vec<PathBuf> {
    let mut files: Vec<_> = walkdir::WalkDir::new(root)
        .max_depth(if recursive { usize::MAX } else { 1 })
        .into_iter()
        .filter_map(Result::ok)
        .filter(|f| f.file_type().is_file() && supported(f.path()))
        .map(|f| f.into_path())
        .collect();
    files.sort_by(|a, b| natord::compare(&name(a), &name(b)));
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn location() {
        assert!(nearby(39.9075, 116.39723).contains("北京"));
        assert!(nearby(-40., -130.).contains('°'));
    }
}
