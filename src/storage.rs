use super::*;
use std::path::Path;

#[derive(Default, Clone, Copy)]
pub struct Usage {
    pub thumbnails: u64,
    pub files: u64,
    pub index: u64,
    pub rows: u64,
}
#[derive(Default)]
pub struct Storage {
    pub usage: Option<Usage>,
    pub error: bool,
    task: Option<Receiver<Res<Usage>>>,
    next_limit: Option<u64>,
}
impl Storage {
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }
    pub fn refresh(&mut self, limit: Option<u64>, clear_index: bool) {
        if self.busy() {
            if limit.is_some() {
                self.next_limit = limit;
            }
            return;
        }
        if cfg!(test) {
            return;
        }
        let (tx, rx) = crossbeam_channel::bounded(1);
        self.task = Some(rx);
        self.error = false;
        thread::spawn(move || {
            let _ = tx.send(measure(&thumbnail::folder(), limit, clear_index));
        });
    }
    pub fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.task else { return };
        match rx.try_recv() {
            Ok(Ok(stats)) => {
                self.usage = Some(stats);
                self.task = None;
                if let Some(limit) = self.next_limit.take() {
                    self.refresh(Some(limit), false);
                }
            }
            Err(crossbeam_channel::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(80))
            }
            _ => {
                self.error = true;
                self.task = None;
            }
        }
    }
}
fn measure(dir: &Path, limit: Option<u64>, clear_index: bool) -> Res<Usage> {
    if let Some(bytes) = limit {
        thumbnail::trim(dir, bytes);
    }
    let (rows, index) = index::stats(clear_index)?;
    let mut stats = Usage {
        rows,
        index,
        ..Default::default()
    };
    if dir.exists() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
            if thumbnail::is_cache_file(&entry.path()) {
                if let Ok(meta) = entry.metadata() {
                    stats.thumbnails += meta.len();
                    stats.files += 1;
                }
            }
        }
    }
    Ok(stats)
}
pub fn units(bytes: u64) -> String {
    if bytes == 0 {
        "0 MB".into()
    } else if bytes < 1048576 {
        format!("{:.1} KB", bytes as f64 / 1024.)
    } else {
        format!("{:.1} MB", bytes as f64 / 1048576.)
    }
}
