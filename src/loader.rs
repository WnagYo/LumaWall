use crate::i18n::tr;
use crate::photo;
use crossbeam_channel::{Receiver, Sender, bounded};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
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
    results: Receiver<(Key, Result<ColorImage, String>)>,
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
        for rx in [rx.clone(), rx, view] {
            let tx = tx.clone();
            let ctx = ctx.clone();
            thread::spawn(move || {
                while let Ok(key) = rx.recv() {
                    let limit = if key.1 {
                        ctx.input(|i| i.max_texture_side.min(8192)) as u32
                    } else {
                        680
                    };
                    let result = std::panic::catch_unwind(|| {
                        let mut im = photo::read(&key.0)?;
                        let limit = if !key.1 && im.width() > im.height() {
                            1024
                        } else {
                            limit
                        };
                        if im.width().max(im.height()) > limit {
                            im = im.thumbnail(limit, limit);
                        }
                        Ok(color(&im))
                    })
                    .unwrap_or_else(|_| Err(tr("无法解码", "Decoding failed").into()));
                    if tx.send((key, result)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
        }
        Self {
            queue,
            full,
            results,
            cache: HashMap::new(),
            waiting: HashSet::new(),
            frame: 0,
            generation: 0,
        }
    }
    pub fn reset(&mut self) {
        self.generation += 1;
        self.cache.clear();
        self.waiting.clear();
    }
    pub fn poll(&mut self, ctx: &Context) {
        self.frame += 1;
        for (key, result) in self.results.try_iter().take(5) {
            self.waiting.remove(&key);
            if key.2 != self.generation {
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
