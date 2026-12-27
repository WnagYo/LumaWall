//! Additional still-image readers. Keep catalog dimensions and rendered pixels in sync.
use crate::{Res, photo::check, tr};
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, metadata::Orientation};
use resvg::{tiny_skia, usvg};
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy)]
pub enum Kind {
    Heif,
    Svg,
    Raw,
}

pub fn kind(path: &Path) -> Option<Kind> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "avif" | "heif" | "heic" => Some(Kind::Heif),
        "svg" => Some(Kind::Svg),
        "dng" | "arw" | "nef" | "cr2" | "cr3" | "raf" | "orf" | "rw2" => Some(Kind::Raw),
        _ => None,
    }
}

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes(path: &Path, limit: u64) -> Res<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)
        .map_err(error)?
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(error)?;
    if data.len() as u64 > limit {
        return Err(tr("文件过大", "File too large").into());
    }
    Ok(data)
}
fn svg(path: &Path) -> Res<usvg::Tree> {
    thread_local! {static FONTS:usvg::FontdbResolver=usvg::FontdbResolver::new(||{
        let mut db=usvg::fontdb::Database::new();
        db.load_system_fonts();
        Arc::new(db)
    });}
    let data = bytes(path, 16 << 20)?;
    // Only plain SVG, no compressed streams or external resource lookups.
    if data.starts_with(&[31, 139]) {
        return Err("SVGZ".into());
    }
    let tree = FONTS
        .with(|fonts| {
            let mut resolvers = usvg::Resolvers {
                font: fonts,
                ..Default::default()
            };
            resolvers.image_href.resolve_string = Box::new(|_, _, _| None);
            usvg::Tree::from_data(&data, &usvg::Options::default(), &resolvers)
        })
        .map_err(error)?;
    let size = tree.size().to_int_size();
    check(size.width(), size.height())?;
    Ok(tree)
}

fn render(tree: usvg::Tree) -> Res<DynamicImage> {
    let size = tree.size().to_int_size();
    let mut pix = tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("SVG")?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pix.as_mut());
    let mut data = pix.take();
    for px in data.chunks_exact_mut(4) {
        let a = px[3] as u16;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u16 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    image::RgbaImage::from_raw(size.width(), size.height(), data)
        .map(DynamicImage::ImageRgba8)
        .ok_or("SVG".into())
}

// Bound concurrent working sets across album scanning, thumbnails, and prefetch.
static RAW_LOCK: Mutex<()> = Mutex::new(());
enum Raw {
    Sensor(Box<fcs_raw::Raw>),
    Preview(DynamicImage),
}
fn raw(path: &Path) -> Res<Raw> {
    let data = bytes(path, 512 << 20)?;
    match fcs_raw::decode_within(&data, 80_000_000) {
        Ok(r) if !r.partial => {
            check(r.width as _, r.height as _)?;
            Ok(Raw::Sensor(Box::new(r)))
        }
        _ => preview(&data, 120_000_000)
            .map(Raw::Preview)
            .ok_or_else(|| {
                tr(
                    "无法解码此相机的 RAW 或内嵌预览",
                    "Unsupported camera RAW or missing preview",
                )
                .into()
            }),
    }
}
// Bounded, preview-only pass for gallery thumbnails. Full view and exports always use read().
pub fn raw_preview(path: &Path) -> Option<DynamicImage> {
    // A small embedded JPEG must not wait behind the full RAW development lock.
    static PREVIEW_LOCK: Mutex<()> = Mutex::new(());
    let _guard = PREVIEW_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = Vec::new();
    File::open(path)
        .ok()?
        .take(24 << 20)
        .read_to_end(&mut data)
        .ok()?;
    let end = data.windows(2).rposition(|w| w == [255, 217])? + 2;
    let im = preview(&data[..end], 12_000_000)?;
    (im.width().max(im.height()) >= 512).then_some(im)
}
fn preview(data: &[u8], max_pixels: u32) -> Option<DynamicImage> {
    let mut candidates = Vec::new();
    for (i, _) in data
        .windows(3)
        .enumerate()
        .filter(|(_, p)| *p == [255, 216, 255])
        .take(48)
    {
        let reader = ImageReader::with_format(Cursor::new(&data[i..]), ImageFormat::Jpeg);
        if let Ok((w, h)) = reader.into_dimensions() {
            if check(w, h).is_ok() && w * h <= max_pixels {
                candidates.push((w * h, i));
            }
        }
    }
    candidates.sort_unstable();
    candidates.into_iter().rev().take(4).find_map(|(_, i)| {
        let mut dec = ImageReader::with_format(Cursor::new(&data[i..]), ImageFormat::Jpeg)
            .into_decoder()
            .ok()?;
        use image::ImageDecoder;
        let o = dec.orientation().ok();
        let mut im = DynamicImage::from_decoder(dec).ok()?;
        if let Some(o) = o {
            im.apply_orientation(o);
        }
        Some(im)
    })
}
impl Kind {
    pub fn dimensions(self, path: &Path) -> Res<((u32, u32), bool)> {
        let size = match self {
            Self::Heif => {
                let file = File::open(path).map_err(error)?;
                let info = heifer::read_info_reader(file).map_err(error)?;
                (info.width, info.height)
            }
            Self::Svg => {
                let size = svg(path)?.size().to_int_size();
                (size.width(), size.height())
            }
            Self::Raw => {
                let _guard = RAW_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                match raw(path)? {
                    Raw::Sensor(r) => {
                        let (_, _, w, h) = r.crop;
                        if (5..=8).contains(&r.orientation) {
                            (h, w)
                        } else {
                            (w, h)
                        }
                    }
                    Raw::Preview(im) => return Ok((im.dimensions(), true)),
                }
            }
        };
        check(size.0, size.1)?;
        Ok((size, false))
    }
    pub fn read(self, path: &Path) -> Res<DynamicImage> {
        match self {
            Self::Svg => render(svg(path)?),
            Self::Heif => {
                let opts = heifer::Options::new()
                    .with_max_threads(2)
                    .with_max_pixels(120_000_000);
                let data = bytes(path, 512 << 20)?;
                let info = heifer::read_info(&data).map_err(error)?;
                check(info.width, info.height)?;
                let img = heifer::decode_srgb_rgba8(&data, &opts).map_err(error)?;
                image::RgbaImage::from_raw(img.width, img.height, img.data)
                    .map(DynamicImage::ImageRgba8)
                    .ok_or("HEIF".into())
            }
            Self::Raw => {
                let _guard = RAW_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                match raw(path)? {
                    Raw::Preview(im) => Ok(im),
                    Raw::Sensor(r) => {
                        let rgb = r.develop().map_err(error)?;
                        let mut im = DynamicImage::ImageRgb8(
                            image::RgbImage::from_raw(rgb.width as _, rgb.height as _, rgb.pixels)
                                .ok_or("RAW")?,
                        );
                        if let Some(o) = Orientation::from_exif(r.orientation as u8) {
                            im.apply_orientation(o);
                        }
                        Ok(im)
                    }
                }
            }
        }
    }
}
