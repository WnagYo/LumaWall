use eframe::egui::{Rect, pos2, vec2};

pub const MIN: f32 = 140.;
pub const MAX: f32 = 460.;

fn columns(width: f32, target: f32, paired: bool, gap: f32) -> usize {
    let n = (width + gap) / (target + gap);
    if paired && width >= 2. * MIN + gap {
        ((n / 2.).round().max(1.) as usize) * 2
    } else {
        n.round().max(1.) as usize
    }
}

#[derive(Debug)]
pub struct Section {
    pub start: usize,
    pub count: usize,
    pub key: String,
    pub spans: usize,
    pub y: f32,
}
#[derive(Default)]
pub struct Wall {
    pub rects: Vec<Rect>,
    pub sections: Vec<Section>,
    by_top: Vec<usize>,
    max_bottom: Vec<f32>,
    pub height: f32,
    width: f32,
    target: f32,
    paired: bool,
    spacing: Option<(f32, f32)>,
}
impl Wall {
    pub fn configure(&mut self, gap: f32, caption: f32) {
        if self.spacing != Some((gap, caption)) {
            self.clear();
            self.spacing = Some((gap, caption));
        }
    }
    pub fn clear(&mut self) {
        self.rects.clear();
        self.by_top.clear();
        self.max_bottom.clear();
    }

    pub fn visible(&self, top: f32, bottom: f32) -> &[usize] {
        let start = self.max_bottom.partition_point(|&y| y < top);
        let end = self
            .by_top
            .partition_point(|&i| self.rects[i].top() <= bottom);
        &self.by_top[start.min(end)..end]
    }
    pub fn resize(&self, steps: i32) -> f32 {
        let gap = self.spacing.unwrap_or((9., 0.)).0;
        let n = columns(self.width, self.target, self.paired, gap) as i32;
        let stride = if self.paired && self.width >= 2. * MIN + gap {
            2
        } else {
            1
        };
        let count = (n - steps * stride).max(stride);
        let target = ((self.width + gap) / count as f32 - gap).clamp(MIN, MAX);
        if steps > 0 {
            target.max(self.target)
        } else {
            target.min(self.target)
        }
    }

    // The caller invalidates the cache on filtering, sorting or album changes.
    pub fn arrange(
        &mut self,
        sizes: impl ExactSizeIterator<Item = (u32, u32)> + Clone,
        width: f32,
        target: f32,
    ) {
        let width = width.max(1.);
        if self.width == width && self.target == target && self.rects.len() == sizes.len() {
            return;
        }
        self.width = width;
        self.target = target;
        self.paired = sizes.clone().all(|(w, h)| w > h && h > 0);
        let (gap, caption) = self.spacing.unwrap_or((9., 0.));
        let base = columns(width, target, self.paired, gap);
        let mut cols = base;
        let mut unit = (width + gap) / cols as f32;
        let mut levels = vec![0f32; cols];
        self.rects.clear();
        // A two-column tile can bridge a lower neighbor. Keep a bounded list
        // of these gaps for subsequent single-column photos.
        let mut gaps: Vec<(usize, f32, f32)> = Vec::new();
        let mut sections = self.sections.iter_mut().peekable();
        for (index, (w, h)) in sizes.enumerate() {
            if sections.peek().is_some_and(|s| s.start == index) {
                let y = levels.iter().copied().fold(0_f32, f32::max);
                let section = sections.next().unwrap();
                section.y = y;
                // When exactly one tile would wrap, fit it in the same row if possible.
                cols = if section.spans == base + 1
                    && (width + gap) / (base + 1) as f32 >= MIN + gap
                {
                    base + 1
                } else {
                    base
                };
                unit = (width + gap) / cols as f32;
                levels.resize(cols, 0.);
                levels.fill(y + 44.);
                gaps.clear();
            }
            let span = if w > h && h > 0 && cols > 1 { 2 } else { 1 };
            let tw = unit * span as f32 - gap;
            let th = if w == 0 || h == 0 {
                tw
            } else {
                tw * h as f32 / w as f32
            };
            if span == 1 {
                if let Some(k) = gaps
                    .iter()
                    .position(|&(_, top, bottom)| bottom - top >= th + caption + gap)
                {
                    let (col, top, bottom) = gaps[k];
                    self.rects.push(Rect::from_min_size(
                        pos2(col as f32 * unit, top),
                        vec2(tw, th),
                    ));
                    gaps[k].1 += th + caption + gap;
                    if bottom - gaps[k].1 < unit {
                        gaps.remove(k);
                    }
                    continue;
                }
            }
            let score = |i: usize| {
                let a = levels[i];
                let b = levels[i + span - 1];
                a.max(b) + 0.35 * (a - b).abs()
            };
            let col = (0..=cols - span)
                .min_by(|&a, &b| score(a).total_cmp(&score(b)))
                .unwrap();
            let top = levels[col].max(levels[col + span - 1]);
            for i in col..col + span {
                if top - levels[i] >= unit {
                    if gaps.len() >= 2 * cols {
                        gaps.remove(0);
                    }
                    gaps.push((i, levels[i], top));
                }
                levels[i] = top + th + caption + gap;
            }
            self.rects.push(Rect::from_min_size(
                pos2(col as f32 * unit, top),
                vec2(tw, th),
            ));
        }
        self.by_top = (0..self.rects.len()).collect();
        self.by_top.sort_unstable_by(|&a, &b| {
            self.rects[a]
                .top()
                .total_cmp(&self.rects[b].top())
                .then(a.cmp(&b))
        });
        let mut max = 0_f32;
        self.max_bottom = self
            .by_top
            .iter()
            .map(|&i| {
                max = max.max(self.rects[i].bottom() + caption);
                max
            })
            .collect();
        self.height = (levels.into_iter().fold(0., f32::max) - gap).max(0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spans_and_gap_filling() {
        let mut wall = Wall::default();
        wall.arrange(
            [(90, 180), (400, 100), (100, 100), (700, 900)].into_iter(),
            409.,
            200.,
        );
        let r = &wall.rects;
        assert_eq!(r[0].size(), vec2(200., 400.));
        assert_eq!(r[1].size(), vec2(409., 102.25));
        assert_eq!(r[1].top(), 409.);
        assert_eq!(r[2].min, pos2(209., 0.));
        assert_eq!(r[2].width(), 200.);
    }
    #[test]
    fn proportions_no_overlap_and_bounds() {
        let mut wall = Wall::default();
        let photos: Vec<_> = (0..143)
            .map(|i| (80 + 37 * i % 870, 90 + 55 * i % 580))
            .collect();
        for width in [110., 370., 606., 1100., 2250.] {
            for target in [MIN, 206., MAX] {
                wall.arrange(photos.iter().copied(), width, target);
                for (i, r) in wall.rects.iter().enumerate() {
                    let (w, h) = photos[i];
                    assert!((r.aspect_ratio() - w as f32 / h as f32).abs() < 0.001);
                    assert!(
                        r.left() >= 0.
                            && r.right() <= width + 0.01
                            && r.bottom() <= wall.height + 0.01
                    );
                    assert!(wall.rects[..i].iter().all(|other| !r.intersects(*other)));
                }
            }
        }
    }
    #[test]
    fn landscape_only_and_zoom_steps() {
        let mut wall = Wall::default();
        let photos = [(16, 9); 12];
        wall.arrange(photos.into_iter(), 1100., 230.);
        let w = wall.rects[0].width();
        assert!((wall.rects[1].right() - 1100.).abs() < 0.01);
        wall.arrange(photos.into_iter(), 1100., wall.resize(1));
        assert!(wall.rects[0].width() > w);
        wall.arrange(photos.into_iter(), 1100., wall.resize(-1));
        assert!((wall.rects[0].width() - w).abs() < 0.01);
    }
}
