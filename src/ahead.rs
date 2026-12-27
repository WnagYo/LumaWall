//! Prioritize small previews while scrubbing, full textures after a brief pause.
use super::*;
#[derive(Default)]
pub struct Pace {
    last: Option<Instant>,
    streak: usize,
}
impl Pace {
    pub fn advance(&mut self, now: Instant) {
        self.streak = if self
            .last
            .is_some_and(|prev| now.saturating_duration_since(prev) < Duration::from_millis(230))
        {
            (self.streak + 1).min(4)
        } else {
            0
        };
        self.last = Some(now);
    }
    pub fn delay(&self) -> Duration {
        if self.streak < 2 {
            return Duration::ZERO;
        }
        Duration::from_millis(85).saturating_sub(self.last.map(|t| t.elapsed()).unwrap_or_default())
    }
    fn offsets(&self, d: isize) -> Vec<isize> {
        let ahead = 2 + self.streak.min(3) as isize;
        (1..=ahead).map(|n| n * d).chain([-d]).collect()
    }
}
pub fn prefetch(
    loader: &mut loader::Loader,
    items: &[Item],
    order: &[usize],
    pos: usize,
    cycle: bool,
    pace: &Pace,
    direction: isize,
) {
    let len = order.len() as isize;
    if len < 2 {
        return;
    }
    let weight = |it: &Item| u64::from(it.w) * u64::from(it.h) * 4;
    let mut spare = loader.budget().saturating_mul(3) / 4;
    spare = spare.saturating_sub(weight(&items[order[pos]]));
    let mut seen = vec![pos];
    for delta in pace.offsets(direction) {
        let n = pos as isize + delta;
        if !cycle && !(0..len).contains(&n) {
            continue;
        }
        let j = n.rem_euclid(len) as usize;
        if seen.contains(&j) {
            continue;
        }
        seen.push(j);
        let item = &items[order[j]];
        let bytes = weight(item);
        if bytes == 0 {
            continue;
        }
        if bytes <= spare && bytes <= 64 * 1024 * 1024 && item.animation.is_none() {
            spare -= bytes;
            let _ = loader.get(&item.path, true);
        } else if delta.abs() <= 2 && bytes <= 128 * 1024 * 1024 {
            let _ = loader.get(&item.path, false);
        }
    }
}
#[test]
fn fast_browsing_changes_queue_depth() {
    let mut p = Pace::default();
    let now = Instant::now();
    p.advance(now);
    assert_eq!(p.offsets(1), [1, 2, -1]);
    p.advance(now + Duration::from_millis(40));
    p.advance(now + Duration::from_millis(80));
    assert_eq!(p.offsets(-1), [-1, -2, -3, -4, 1]);
    p.advance(now + Duration::from_secs(1));
    assert_eq!(p.offsets(-1), [-1, -2, 1]);
}
