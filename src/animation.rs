//! Only the current image streams animation frames. Dropping the player cancels its worker.
use crate::{catalog::Item, loader, photo};
use crossbeam_channel::{Receiver, TryRecvError, bounded};
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use image::{
    AnimationDecoder, DynamicImage, Frames, ImageDecoder, ImageFormat,
    codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder},
    metadata::{LoopCount, Orientation},
};
use std::{
    fs::File,
    io::BufReader,
    path::Path,
    thread,
    time::{Duration, Instant},
};

struct Stream {
    frames: Frames<'static>,
    plays: Option<u32>,
    orientation: Orientation,
}

fn stream(path: &Path, kind: ImageFormat) -> image::ImageResult<Stream> {
    let reader = BufReader::new(File::open(path)?);
    fn open(d: impl AnimationDecoder<'static>, orientation: Orientation, gif: bool) -> Stream {
        let plays = match d.loop_count() {
            LoopCount::Infinite => None,
            // GIF stores repeats after the first pass. APNG and WebP store total passes.
            LoopCount::Finite(n) => Some(n.get().saturating_add(gif as u32)),
        };
        Stream {
            frames: d.into_frames(),
            plays,
            orientation,
        }
    }
    Ok(match kind {
        ImageFormat::Gif => open(GifDecoder::new(reader)?, Orientation::NoTransforms, true),
        ImageFormat::Png => {
            let mut d = PngDecoder::new(reader)?;
            let orientation = d.orientation().unwrap_or(Orientation::NoTransforms);
            open(d.apng()?, orientation, false)
        }
        ImageFormat::WebP => {
            let mut d = WebPDecoder::new(reader)?;
            let orientation = d.orientation().unwrap_or(Orientation::NoTransforms);
            open(d, orientation, false)
        }
        _ => unreachable!(),
    })
}

pub(crate) struct Packet {
    pub(crate) pixels: ColorImage,
    pub(crate) duration: Duration,
}
pub(crate) fn decode(
    path: &Path,
    kind: ImageFormat,
    limit: u32,
    mut send: impl FnMut(Packet) -> bool,
) -> Result<(), String> {
    let mut pass = 0u32;
    loop {
        let Stream {
            mut frames,
            plays,
            orientation,
        } = stream(path, kind).map_err(|e| e.to_string())?;
        let Some(first) = frames.next() else {
            return Ok(());
        };
        let Some(second) = frames.next() else {
            first.map_err(|e| e.to_string())?;
            return Ok(());
        };
        for frame in [first, second].into_iter().chain(frames) {
            let frame = frame.map_err(|e| e.to_string())?;
            let (num, den) = frame.delay().numer_denom_ms();
            let ms = num as f64 / den as f64;
            let duration = if ms == 0. {
                Duration::from_millis(100)
            } else {
                Duration::from_secs_f64(ms.max(10.) / 1000.)
            };
            let mut img = DynamicImage::ImageRgba8(frame.into_buffer());
            img.apply_orientation(orientation);
            if img.width().max(img.height()) > limit {
                img = img.thumbnail(limit, limit);
            }
            if !send(Packet {
                pixels: loader::color(&img),
                duration,
            }) {
                return Ok(());
            }
        }
        pass = pass.saturating_add(1);
        if plays.is_some_and(|n| pass >= n) {
            return Ok(());
        }
    }
}

pub struct Player {
    rx: Option<Receiver<Result<Packet, String>>>,
    texture: Option<TextureHandle>,
    next: Instant,
    paused: Option<Instant>,
    started: bool,
    pub error: Option<String>,
}
impl Player {
    pub fn new(ctx: &Context, item: &Item) -> Option<Self> {
        let kind = item.animation?;
        if photo::check(item.w, item.h).is_err()
            || u64::from(item.w) * u64::from(item.h) > 16_000_000
        {
            return Some(Self {
                rx: None,
                texture: None,
                next: Instant::now(),
                paused: None,
                started: false,
                error: Some(
                    crate::i18n::tr(
                        "动图超过 1600 万像素，显示静态预览",
                        "Animation exceeds 16 MP. Showing a still preview.",
                    )
                    .into(),
                ),
            });
        }
        let ctx = ctx.clone();
        let path = item.path.clone();
        let limit = ctx.input(|i| i.max_texture_side.min(8192)) as u32;
        let (tx, rx) = bounded(1);
        thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                decode(&path, kind, limit, |packet| {
                    if tx.send(Ok(packet)).is_err() {
                        return false;
                    }
                    ctx.request_repaint();
                    true
                })
            }))
            .unwrap_or_else(|_| Err("Invalid animation".into()));
            if let Err(e) = result {
                let _ = tx.send(Err(e));
            }
            drop(tx);
            ctx.request_repaint();
        });
        Some(Self {
            rx: Some(rx),
            texture: None,
            next: Instant::now(),
            paused: None,
            started: false,
            error: None,
        })
    }
    pub fn apply_autoplay(&mut self, autoplay: bool) {
        if self.active() && !self.started {
            self.started = true;
            if !autoplay {
                self.toggle(Instant::now());
            }
        }
    }
    pub fn active(&self) -> bool {
        self.texture.is_some() && self.rx.is_some()
    }
    pub fn paused(&self) -> bool {
        self.paused.is_some()
    }
    pub fn toggle(&mut self, now: Instant) {
        if let Some(t) = self.paused.take() {
            self.next += now.saturating_duration_since(t);
        } else {
            self.paused = Some(now);
        }
    }
    pub fn tick(&mut self, ctx: &Context, now: Instant) -> Option<TextureHandle> {
        if let Some(rx) = &self.rx {
            if !self.paused() {
                if now >= self.next {
                    match rx.try_recv() {
                        Ok(Ok(frame)) => {
                            let next = if self.texture.is_some() {
                                self.next + frame.duration
                            } else {
                                now + frame.duration
                            };
                            self.next = if next <= now {
                                now + frame.duration
                            } else {
                                next
                            };
                            if let Some(t) = &mut self.texture {
                                t.set(frame.pixels, TextureOptions::LINEAR)
                            } else {
                                self.texture = Some(ctx.load_texture(
                                    "animation",
                                    frame.pixels,
                                    TextureOptions::LINEAR,
                                ))
                            }
                        }
                        Ok(Err(e)) => {
                            self.error = Some(e);
                            self.rx = None;
                        }
                        Err(TryRecvError::Disconnected) => self.rx = None,
                        Err(TryRecvError::Empty) => {}
                    }
                }
                if self.rx.is_some() && self.next > now {
                    ctx.request_repaint_after(self.next - now);
                }
            }
        }
        self.texture.clone()
    }
}
