use crate::i18n::tr;
use ab_glyph::{Font, FontArc, ScaleFont, point};
use image::{
    DynamicImage as Img, GenericImageView, ImageDecoder, ImageFormat as F, ImageReader, Pixel,
    Rgba,
    imageops::{self, FilterType},
};
use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub type Res<T> = Result<T, String>;
pub static FONT: LazyLock<Option<Vec<u8>>> = LazyLock::new(|| {
    let mut list = vec![];
    if let Some(root) = std::env::var_os("WINDIR") {
        list.push(PathBuf::from(root).join("Fonts/msyh.ttc"));
    }
    for p in [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
    ] {
        list.push(PathBuf::from(p));
    }
    list.iter().find_map(|p| fs::read(p).ok())
});
pub fn read(path: &Path) -> Res<Img> {
    if let Some(kind) = crate::extra::kind(path) {
        return kind.read(path);
    }
    let reader = ImageReader::open(path)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| e.to_string())?;
    let ico = reader.format() == Some(F::Ico);
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let (w, h) = decoder.dimensions();
    check(w, h)?;
    let orient = decoder.orientation().ok();
    let mut im = match Img::from_decoder(decoder) {
        Ok(im) => im,
        Err(e) if ico => icon_png(path, w, h).ok_or_else(|| e.to_string())?,
        Err(e) => return Err(e.to_string()),
    };
    if let Some(o) = orient {
        im.apply_orientation(o);
    }
    Ok(im)
}
// Some ICO writers embed RGB or indexed PNGs. The standard ICO decoder requires RGBA.
fn icon_png(path: &Path, w: u32, h: u32) -> Option<Img> {
    use std::io::{Read, Seek, SeekFrom};
    if w > 256 || h > 256 {
        return None;
    }
    let mut file = std::io::BufReader::new(fs::File::open(path).ok()?);
    let mut header = [0; 6];
    file.read_exact(&mut header).ok()?;
    if header[..4] != [0, 0, 1, 0] {
        return None;
    }
    let mut candidate = None;
    for _ in 0..u16::from_le_bytes([header[4], header[5]]) {
        let mut e = [0; 16];
        file.read_exact(&mut e).ok()?;
        let size = |v: u8| if v == 0 { 256 } else { u32::from(v) };
        if (size(e[0]), size(e[1])) != (w, h) {
            continue;
        }
        let len = u32::from_le_bytes(e[8..12].try_into().ok()?);
        let offset = u32::from_le_bytes(e[12..16].try_into().ok()?);
        if len <= 4_194_304 {
            candidate = Some((len, offset));
            break;
        }
    }
    let (len, offset) = candidate?;
    file.seek(SeekFrom::Start(offset.into())).ok()?;
    let mut data = vec![0; len as usize];
    file.read_exact(&mut data).ok()?;
    let png = image::codecs::png::PngDecoder::new(std::io::Cursor::new(data)).ok()?;
    if png.dimensions() != (w, h) {
        return None;
    }
    Img::from_decoder(png).ok()
}
pub fn check(w: u32, h: u32) -> Res<()> {
    if w == 0 || h == 0 || w as u64 * h as u64 > 120_000_000 || w.max(h) > 100_000 {
        return Err(tr(
            "尺寸无效或超过 1.2 亿像素",
            "Invalid dimensions or over 120 megapixels.",
        )
        .into());
    }
    Ok(())
}
pub const OUTPUT: [&str; 6] = ["png", "jpg", "webp", "bmp", "tiff", "gif"];
pub fn save(img: &Img, path: &Path, quality: u8) -> Res<()> {
    let f = F::from_path(path).map_err(|e| e.to_string())?;
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| fmt_tr!("无法新建 {}：{e}", "Cannot create {}. {e}", path.display()))?;
    let mut writer = BufWriter::new(file);
    let result = match f {
        F::Jpeg => {
            let mut rgb = image::RgbImage::new(img.width(), img.height());
            for (x, y, p) in img.pixels() {
                let a = p[3] as u16;
                let mix = |v: u8| ((v as u16 * a + 255 * (255 - a)) / 255) as u8;
                rgb.put_pixel(x, y, image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]));
            }
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, quality)
                .encode_image(&rgb)
        }
        _ => Img::ImageRgba8(img.to_rgba8()).write_to(&mut writer, f),
    };
    use std::io::Write;
    let result = result
        .map_err(|e| e.to_string())
        .and_then(|_| writer.flush().map_err(|e| e.to_string()));
    drop(writer);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Save,
    Convert,
    Adjust,
    Crop,
    Resize,
    Rename,
    Watermark,
    Text,
    Auto,
    Print,
}
impl Op {
    pub fn label(self) -> &'static str {
        match self {
            Self::Save => tr("图片另存为", "Save image as"),
            Self::Convert => tr("格式转换", "Convert"),
            Self::Adjust => tr("图片美化", "Adjust colors"),
            Self::Crop => tr("裁剪", "Crop"),
            Self::Resize => tr("修改图片尺寸", "Resize"),
            Self::Rename => tr("重命名", "Rename"),
            Self::Watermark => tr("添加图片水印", "Add watermark"),
            Self::Text => tr("添加文字", "Add text"),
            Self::Auto => tr("照片转正", "Auto-orient"),
            Self::Print => tr("高级打印", "Advanced print"),
        }
    }
}
#[derive(Clone)]
pub struct Edit {
    pub op: Op,
    pub batch: bool,
    pub files: Vec<PathBuf>,
    pub format: usize,
    pub quality: u8,
    pub area: [u32; 4],
    pub lock: bool,
    pub bright: i32,
    pub contrast: f32,
    pub sat: f32,
    pub angle: usize,
    pub text: String,
    pub mark: Option<PathBuf>,
    pub pos: usize,
    pub ratio: f32,
    pub opacity: f32,
    pub scale: f32,
}
impl Edit {
    pub fn new(op: Op, files: Vec<PathBuf>, batch: bool, w: u32, h: u32) -> Self {
        let text = if op == Op::Rename {
            if batch {
                tr("照片_", "Photo_").to_string()
            } else {
                files[0]
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            tr("映廊", "LumaWall").into()
        };
        Self {
            op,
            files,
            batch,
            format: 0,
            quality: 92,
            area: [0, 0, w, h],
            lock: true,
            bright: 0,
            contrast: 0.,
            sat: 1.,
            angle: 0,
            text,
            mark: None,
            pos: 0,
            ratio: if op == Op::Text { 0.05 } else { 0.18 },
            opacity: 0.8,
            scale: 1.,
        }
    }
    pub fn apply(&self, mut im: Img) -> Res<Img> {
        let (w, h) = im.dimensions();
        let [x, y, a, b] = self.area;
        match self.op {
            Op::Crop => {
                check(a, b)?;
                if x.saturating_add(a) > w || y.saturating_add(b) > h {
                    return Err(
                        tr("裁剪区域超出图片范围", "Crop area is outside the image.").into(),
                    );
                }
                im = im.crop_imm(x, y, a, b)
            }
            Op::Resize => {
                check(a, b)?;
                im = im.resize_exact(a, b, FilterType::Lanczos3);
            }
            Op::Adjust => {
                let mut pixels = im.to_rgba8();
                for p in pixels.pixels_mut() {
                    let grey = 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
                    for c in &mut p.0[..3] {
                        *c = (((*c as f32 - grey) * self.sat + grey - 128.) * (1. + self.contrast)
                            + 128.
                            + self.bright as f32)
                            .round()
                            .clamp(0., 255.) as u8;
                    }
                }
                im = Img::ImageRgba8(pixels)
            }
            Op::Text | Op::Watermark => {
                let height = ((w.min(h) as f32 * self.ratio) as u32).max(1);
                let mut mark = if self.op == Op::Text {
                    label(self.text.trim(), height, w)?
                } else {
                    let source = read(
                        self.mark
                            .as_ref()
                            .ok_or(tr("请选择水印图片", "Choose a watermark image."))?,
                    )?;
                    source
                        .resize((w * 95 / 100).max(1), height, FilterType::Lanczos3)
                        .to_rgba8()
                };
                for p in mark.pixels_mut() {
                    p[3] = (p[3] as f32 * self.opacity) as u8;
                }
                let margin = w.min(h) / 40;
                let dx = w.saturating_sub(mark.width());
                let dy = h.saturating_sub(mark.height());
                let (left, top) = match self.pos {
                    1 => (dx / 2, dy / 2),
                    2 => (margin, margin),
                    3 => (dx.saturating_sub(margin), margin),
                    4 => (margin, dy.saturating_sub(margin)),
                    _ => (dx.saturating_sub(margin), dy.saturating_sub(margin)),
                };
                let mut dest = im.to_rgba8();
                imageops::overlay(&mut dest, &mark, left as i64, top as i64);
                im = Img::ImageRgba8(dest);
            }
            _ => {}
        }
        Ok(match self.angle % 4 {
            1 => im.rotate90(),
            2 => im.rotate180(),
            3 => im.rotate270(),
            _ => im,
        })
    }
    pub fn output(&self, dir: &Path, index: usize) -> Res<PathBuf> {
        let path = &self.files[index];
        if self.op == Op::Rename {
            let stem = self.text.trim();
            if stem.is_empty()
                || stem.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                || stem == ".."
                || stem == "."
            {
                return Err(tr("文件名无效", "Invalid filename").into());
            }
            let suffix = if self.batch {
                format!("{:04}", index + 1)
            } else {
                String::new()
            };
            return Ok(dir.join(format!(
                "{stem}{suffix}.{}",
                path.extension().unwrap_or_default().to_string_lossy()
            )));
        }
        Ok(dir.join(format!(
            "{}.{}",
            path.file_stem().unwrap_or_default().to_string_lossy(),
            OUTPUT[self.format]
        )))
    }
    pub fn export(&self, index: usize, target: &Path) -> Res<()> {
        if self.op == Op::Rename {
            let mut input = fs::File::open(&self.files[index]).map_err(|e| e.to_string())?;
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)
                .map_err(|e| e.to_string())?;
            if let Err(e) = std::io::copy(&mut input, &mut output) {
                drop(output);
                let _ = fs::remove_file(target);
                return Err(e.to_string());
            }
            return Ok(());
        }
        save(
            &self.apply(read(&self.files[index])?)?,
            target,
            self.quality,
        )
    }
}
fn label(text: &str, height: u32, max: u32) -> Res<image::RgbaImage> {
    if text.is_empty() {
        return Err(tr("请输入文字", "Enter some text.").into());
    }
    let font = FontArc::try_from_vec(
        FONT.as_ref()
            .ok_or(tr("请安装中文字体", "Install a compatible font."))?
            .clone(),
    )
    .map_err(|_| tr("无法加载字体", "Could not load font."))?;
    let len = |size: f32| {
        let scaled = font.as_scaled(size);
        text.chars()
            .map(|c| scaled.h_advance(font.glyph_id(c)))
            .sum::<f32>()
    };
    let size = (height as f32).min(max as f32 * 0.90 / len(1.).max(0.01));
    let scaled = font.as_scaled(size);
    let mut out = image::RgbaImage::new(len(size).ceil() as u32 + 4, size.ceil() as u32 + 4);
    for offset in [2, 0] {
        let mut x = 1.;
        for c in text.chars() {
            let id = font.glyph_id(c);
            if let Some(g) =
                font.outline_glyph(id.with_scale_and_position(size, point(x, scaled.ascent() + 1.)))
            {
                let b = g.px_bounds();
                g.draw(|u, v, a| {
                    let col = if offset == 0 { 255 } else { 0 };
                    if let Some(p) = out.get_pixel_mut_checked(
                        (b.min.x as i32 + u as i32 + offset) as u32,
                        (b.min.y as i32 + v as i32 + offset) as u32,
                    ) {
                        p.blend(&Rgba([col, col, col, (a * 255.) as u8]));
                    }
                });
            }
            x += scaled.h_advance(id);
        }
    }
    Ok(out)
}
