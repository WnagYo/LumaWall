//! Local thumbnail cache. Original files are never opened for writing.
use image::{DynamicImage, ImageDecoder, ImageFormat};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, AtomicUsize, Ordering},
};
static WRITES: AtomicUsize = AtomicUsize::new(0);
static LIMIT: AtomicU64 = AtomicU64::new(512 * 1024 * 1024);
pub fn set_limit(bytes: u64) {
    LIMIT.store(bytes, Ordering::Relaxed);
}
pub fn is_cache_file(path: &Path) -> bool {
    path.extension().is_some_and(|s| s == "thumb")
        && path
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        && !path.is_symlink()
}
pub fn folder() -> PathBuf {
    crate::catalog::home().join("thumbs-v1")
}
fn key(dir: &Path, path: &Path) -> Option<PathBuf> {
    let m = path.metadata().ok()?;
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    m.len().hash(&mut hash);
    m.modified().ok()?.hash(&mut hash);
    Some(dir.join(format!("{:016x}.thumb", hash.finish())))
}
fn read(file: &Path) -> Option<DynamicImage> {
    let mut reader = image::ImageReader::open(file)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(24 * 1024 * 1024);
    reader.limits(limits);
    let decoder = reader.into_decoder().ok()?;
    if decoder.dimensions().0 > 1024 || decoder.dimensions().1 > 1024 {
        return None;
    }
    DynamicImage::from_decoder(decoder).ok()
}
fn store(file: &Path, img: &DynamicImage) -> std::io::Result<()> {
    fs::create_dir_all(file.parent().unwrap())?;
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let tmp = file.with_extension(format!("{}-{n}.part", std::process::id()));
    let mut out = std::io::BufWriter::new(fs::File::create_new(&tmp)?);
    let result = (|| {
        if img.color().has_alpha() {
            img.write_to(&mut out, ImageFormat::Png)
                .map_err(std::io::Error::other)?;
        } else {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
                .encode_image(&img.to_rgb8())
                .map_err(std::io::Error::other)?;
        }
        out.flush()?;
        drop(out);
        fs::rename(&tmp, file)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    if n % 128 == 0 {
        trim(file.parent().unwrap(), LIMIT.load(Ordering::Relaxed));
    }
    result
}
pub fn trim(dir: &Path, limit: u64) {
    let mut files = Vec::new();
    let mut size = 0;
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = e.path();
        if !is_cache_file(&path) {
            continue;
        }
        if let Ok(m) = e.metadata() {
            size += m.len();
            files.push((m.modified().ok(), m.len(), path));
        }
    }
    if size <= limit {
        return;
    }
    files.sort_unstable();
    for (_, n, path) in files {
        if fs::remove_file(path).is_ok() {
            size -= n;
        }
        if size <= limit {
            break;
        }
    }
}
pub fn load(path: &Path, dir: Option<&Path>) -> Result<DynamicImage, String> {
    let file = dir.and_then(|d| key(d, path));
    if let Some(hit) = file.as_deref().and_then(read) {
        return Ok(hit);
    }
    let mut im = if matches!(crate::extra::kind(path), Some(crate::extra::Kind::Raw)) {
        crate::extra::raw_preview(path)
            .map(Ok)
            .unwrap_or_else(|| crate::photo::read(path))?
    } else {
        crate::photo::read(path)?
    };
    let limit = if im.width() > im.height() { 1024 } else { 680 };
    if im.width().max(im.height()) > limit {
        im = im.thumbnail(limit, limit);
    }
    if let Some(file) = file.filter(|f| key(f.parent().unwrap(), path).as_ref() == Some(f)) {
        let _ = store(&file, &im);
    }
    Ok(im)
}
#[test]
fn cache_hit_damage_change_and_cleanup() {
    let root = std::env::temp_dir().join(format!("lw-cache-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("source.png");
    DynamicImage::new_rgba8(1500, 750).save(&path).unwrap();
    let first = load(&path, Some(&root)).unwrap();
    assert_eq!(first.width(), 1024);
    let file = key(&root, &path).unwrap();
    assert!(read(&file).is_some());
    assert_eq!(first, load(&path, Some(&root)).unwrap());
    fs::write(&file, b"bad").unwrap();
    assert_eq!(first, load(&path, Some(&root)).unwrap());
    DynamicImage::new_rgba8(32, 24).save(&path).unwrap();
    assert_ne!(file, key(&root, &path).unwrap());
    assert_eq!(load(&path, Some(&root)).unwrap().width(), 32);
    let other = root.join("user.thumb");
    fs::write(&other, b"untouched").unwrap();
    trim(&root, 0);
    assert!(other.exists());
    assert!(path.exists() && !file.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
#[ignore = "local disk timing, not a CI assertion"]
fn measure_cache() {
    use std::time::Instant;
    let root = std::env::temp_dir().join(format!("lw-timing-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let im = image::imageops::resize(
        &image::load_from_memory(crate::catalog::ART)
            .unwrap()
            .to_rgb8(),
        3000,
        2000,
        image::imageops::FilterType::Triangle,
    );
    let paths: Vec<_> = (0..6).map(|i| root.join(format!("{i}.jpg"))).collect();
    for p in &paths {
        im.save(p).unwrap();
    }
    for pass in ["cold", "warm"] {
        let timer = Instant::now();
        for p in &paths {
            assert_eq!(load(p, Some(&root)).unwrap().width(), 1024);
        }
        println!("{pass} six 3000x2000 JPEG thumbnails {:?}", timer.elapsed());
    }
    let _ = fs::remove_dir_all(root);
}
