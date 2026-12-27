use crate::i18n::tr;
use crate::{photo, thumbnail};
use crossbeam_channel::{Receiver, Sender, bounded};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    thread,
};
pub fn color(img: &image::DynamicImage) -> ColorImage {
    if let Some(buf) = img.as_rgba8() {
        return ColorImage::from_rgba_unmultiplied([buf.width() as _, buf.height() as _], buf);
    }
    ColorImage::from_rgba_unmultiplied([img.width() as _, img.height() as _], &img.to_rgba8())
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct Key(PathBuf, bool, u64);
struct Cached {
    texture: Result<TextureHandle, String>,
    used: u64,
    weight: usize,
    tone: Option<[u8; 3]>,
}
pub struct Loader {
    queue: Sender<Key>,
    full: Sender<Key>,
    pending_full: Receiver<Key>,
    pending_small: Receiver<Key>,
    disk: Arc<AtomicBool>,
    epoch: Arc<AtomicU64>,
    results: Receiver<(Key, u64, Result<ColorImage, String>)>,
    cache: HashMap<Key, Cached>,
    waiting: HashSet<Key>,
    frame: u64,
    generation: u64,
    budget: u64,
}
impl Loader {
    pub fn new(ctx: &Context) -> Self {
        let (queue, rx) = bounded::<Key>(16);
        let (full, view) = bounded::<Key>(1);
        let (tx, results) = bounded(6);
        let pending_small = rx.clone();
        let pending_full = view.clone();
        let disk = Arc::new(AtomicBool::new(false));
        let epoch = Arc::new(AtomicU64::new(0));
        for rx in [rx.clone(), rx, view] {
            let disk = disk.clone();
            let epoch = epoch.clone();
            let tx = tx.clone();
            let ctx = ctx.clone();
            thread::spawn(move || {
                while let Ok(key) = rx.recv() {
                    let ticket = epoch.load(Ordering::Relaxed);
                    let limit = if key.1 {
                        ctx.input(|i| i.max_texture_side.min(8192)) as u32
                    } else {
                        680
                    };
                    let result = std::panic::catch_unwind(|| {
                        if !key.1 {
                            let folder = disk.load(Ordering::Relaxed).then(thumbnail::folder);
                            return thumbnail::load(&key.0, folder.as_deref()).map(|im| color(&im));
                        }
                        let mut im = photo::read(&key.0)?;
                        if ticket != epoch.load(Ordering::Relaxed) {
                            return Err(String::new());
                        }
                        if im.width().max(im.height()) > limit {
                            im = im.thumbnail(limit, limit);
                        }
                        Ok(color(&im))
                    })
                    .unwrap_or_else(|_| Err(tr("无法解码", "Decoding failed").into()));
                    if tx.send((key, ticket, result)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
        Self {
            queue,
            pending_full,
            pending_small,
            disk,
            epoch,
            full,
            results,
            cache: HashMap::new(),
            waiting: HashSet::new(),
            frame: 0,
            generation: 0,
            budget: 256 << 20,
        }
    }
    pub fn configure(&mut self, display: crate::Display) {
        self.budget = display.tools.budget();
        thumbnail::set_limit(display.tools.disk_bytes());
        let enabled = display.disk;
        self.disk.store(enabled && !cfg!(test), Ordering::Relaxed);
    }
    pub fn budget(&self) -> u64 {
        self.budget
    }
    pub fn usage(&self) -> u64 {
        self.cache.values().map(|v| v.weight as u64).sum()
    }
    pub fn tone(&self, path: &std::path::Path) -> Option<[u8; 3]> {
        [true, false].into_iter().find_map(|full| {
            self.cache
                .get(&Key(path.to_owned(), full, self.generation))?
                .tone
        })
    }
    pub fn refocus(&mut self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
        self.clear_queue();
    }
    // A page turn often targets the full-size image already being decoded.
    // Retire queued work but let the one in-flight decoder populate the cache.
    pub fn clear_queue(&mut self) {
        for key in self
            .pending_full
            .try_iter()
            .chain(self.pending_small.try_iter())
        {
            self.waiting.remove(&key);
        }
    }
    pub fn preview(&mut self, path: &std::path::Path) -> Option<Result<TextureHandle, String>> {
        let c = self
            .cache
            .get_mut(&Key(path.to_owned(), false, self.generation))?;
        c.used = self.frame;
        Some(c.texture.clone())
    }
    pub fn reset(&mut self) {
        self.refocus();
        self.generation += 1;
        self.cache.clear();
        self.waiting.clear();
    }
    pub fn poll(&mut self, ctx: &Context) {
        self.frame += 1;
        for (key, ticket, result) in self.results.try_iter().take(5) {
            self.waiting.remove(&key);
            if key.2 != self.generation || (key.1 && ticket != self.epoch.load(Ordering::Relaxed)) {
                continue;
            }
            let weight = result.as_ref().map(|im| im.pixels.len() * 4).unwrap_or(0);
            let tone = result.as_ref().ok().and_then(average);
            let texture = result.map(|im| ctx.load_texture("photo", im, TextureOptions::LINEAR));
            self.cache.insert(
                key,
                Cached {
                    texture,
                    used: self.frame,
                    weight,
                    tone,
                },
            );
        }
        if !self.results.is_empty() {
            ctx.request_repaint();
        }
        let mut weight: usize = self.cache.values().map(|v| v.weight).sum();
        while weight > self.budget as usize || self.cache.len() > 240 {
            let Some(key) = self
                .cache
                .iter()
                .filter(|(_, v)| v.used + 1 < self.frame)
                .min_by_key(|(_, v)| v.used)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            weight -= self.cache.remove(&key).unwrap().weight;
        }
    }
    pub fn loaded(&mut self, path: &std::path::Path) -> Option<Result<TextureHandle, String>> {
        let cached = self
            .cache
            .get_mut(&Key(path.to_owned(), true, self.generation))?;
        cached.used = self.frame;
        Some(cached.texture.clone())
    }
    pub fn get(
        &mut self,
        path: &std::path::Path,
        full: bool,
    ) -> Option<Result<TextureHandle, String>> {
        let key = Key(path.to_owned(), full, self.generation);
        if let Some(c) = self.cache.get_mut(&key) {
            c.used = self.frame;
            return Some(c.texture.clone());
        }
        let tx = if full { &self.full } else { &self.queue };
        if !self.waiting.contains(&key) && tx.try_send(key.clone()).is_ok() {
            self.waiting.insert(key);
        }
        None
    }
}

fn average(img: &ColorImage) -> Option<[u8; 3]> {
    let mut sum = [0u32; 3];
    let mut n = 0;
    for p in img.pixels.iter().step_by((img.pixels.len() / 997).max(1)) {
        if p.a() < 192 {
            continue;
        }
        for (k, c) in sum.iter_mut().enumerate() {
            *c += u32::from(p[k]);
        }
        n += 1;
    }
    (n > 0).then(|| sum.map(|v| (v / n) as u8))
}

#[test]
fn page_turn_reuses_finished_preload_before_next_poll() {
    use std::time::{Duration, Instant};
    let dir = crate::tests::Directory::new();
    let file = dir.0.join("preload.jpg");
    image::DynamicImage::new_rgb8(3840, 2160)
        .save(&file)
        .unwrap();
    let ctx = Context::default();
    let mut loader = Loader::new(&ctx);
    assert!(loader.get(&file, true).is_none());
    let deadline = Instant::now() + Duration::from_secs(12);
    while loader.results.is_empty() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    loader.clear_queue();
    loader.poll(&ctx);
    assert!(matches!(loader.loaded(&file), Some(Ok(_))));
}
