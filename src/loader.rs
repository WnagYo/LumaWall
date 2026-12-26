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
        }
    }
    pub fn set_disk(&self, enabled: bool) {
        self.disk.store(enabled && !cfg!(test), Ordering::Relaxed);
    }
    pub fn refocus(&mut self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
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
            let texture = result.map(|im| ctx.load_texture("photo", im, TextureOptions::LINEAR));
            self.cache.insert(
                key,
                Cached {
                    texture,
                    used: self.frame,
                    weight,
                },
            );
        }
        if !self.results.is_empty() {
            ctx.request_repaint();
        }
        let mut weight: usize = self.cache.values().map(|v| v.weight).sum();
        while weight > 240 * 1024 * 1024 || self.cache.len() > 240 {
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
