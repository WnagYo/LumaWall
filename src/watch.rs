//! Scan off the UI thread, re-reading metadata only for new or changed images.
use super::*;
use std::{collections::HashMap, time::SystemTime};
struct Changes {
    removed: HashSet<PathBuf>,
    loaded: Vec<Item>,
    force: bool,
}
#[derive(Default)]
pub struct Monitor {
    checked: Option<Instant>,
    pending: Option<Receiver<Changes>>,
    force: bool,
}
impl Monitor {
    pub fn refresh(&mut self) {
        self.force = true;
        self.checked = None;
    }
}
impl Gallery {
    pub fn watch_folder(&mut self, ctx: &Context) {
        if self.loading.is_some() || self.dialog.is_some() {
            return;
        }
        if let Some(rx) = &self.monitor.pending {
            match rx.try_recv() {
                Ok(changes) => {
                    self.monitor.pending = None;
                    self.monitor.checked = Some(Instant::now());
                    ctx.request_repaint_after(Duration::from_secs(4));
                    if !changes.removed.is_empty() || !changes.loaded.is_empty() || changes.force {
                        self.apply_changes(changes);
                        ctx.request_repaint();
                    }
                }
                Err(crossbeam_channel::TryRecvError::Disconnected) => {
                    self.monitor.pending = None;
                    self.monitor.checked = Some(Instant::now());
                    ctx.request_repaint_after(Duration::from_secs(4));
                }
                _ => ctx.request_repaint_after(Duration::from_millis(250)),
            }
            return;
        }
        let force = self.monitor.force;
        if !force
            && (!self.opts.watch
                || self.opts.folder == catalog::examples()
                    && !self.starred
                    && self.desk.album.is_none())
        {
            return;
        }
        let interval = Duration::from_secs(if self.opts.recursive || self.items.len() > 5000 {
            12
        } else {
            4
        });
        let last = self.monitor.checked.get_or_insert_with(Instant::now);
        if !force && last.elapsed() < interval {
            ctx.request_repaint_after(interval.saturating_sub(last.elapsed()));
            return;
        }
        self.monitor.force = false;
        let (tx, rx) = crossbeam_channel::bounded(1);
        self.monitor.pending = Some(rx);
        let root = self.opts.folder.clone();
        let recursive = self.opts.recursive;
        if self.starred || self.desk.album.is_some() {
            self.library.refresh();
            self.opts.stars = self.library.stars.clone();
        }
        let favorites = self
            .desk
            .album
            .as_ref()
            .map(|key| {
                self.library
                    .book
                    .albums
                    .get(key)
                    .cloned()
                    .unwrap_or_default()
            })
            .or_else(|| self.starred.then(|| self.opts.stars.clone()));
        let mut known: HashMap<PathBuf, (u64, Option<SystemTime>)> = self
            .items
            .iter()
            .map(|i| (i.path.clone(), (i.bytes, i.modified)))
            .collect();
        let use_index = self.opts.display.index;
        let ctx = ctx.clone();
        thread::spawn(move || {
            let files = if let Some(stars) = favorites {
                stars.into_iter().filter(|p| p.is_file()).collect()
            } else if root.is_dir() {
                catalog::paths(&root, recursive)
            } else {
                ctx.request_repaint_after(Duration::from_secs(4));
                return;
            };
            let mut loaded = Vec::new();
            let mut index = None;
            for p in files {
                let old = known.remove(&p);
                let stamp = p.metadata().ok().map(|m| (m.len(), m.modified().ok()));
                if force || old.is_none() || old != stamp {
                    let db = index.get_or_insert_with(|| index::Index::open(use_index));
                    loaded.push(db.load(p, force));
                }
            }
            if let Some(mut db) = index {
                db.flush()
            }
            let _ = tx.send(Changes {
                removed: known.into_keys().collect(),
                loaded,
                force,
            });
            ctx.request_repaint();
        });
    }
    fn apply_changes(&mut self, mut changes: Changes) {
        self.explorer = None;
        let current = self.current.map(|i| self.items[i].path.clone());
        let index = self
            .order
            .iter()
            .position(|&i| Some(i) == self.current)
            .unwrap_or(0);
        let selected: HashSet<_> = self
            .selected
            .iter()
            .map(|&i| self.items[i].path.clone())
            .collect();
        let anchor = self.anchor.map(|i| self.items[i].path.clone());
        let changed = current
            .as_ref()
            .is_some_and(|p| changes.loaded.iter().any(|v| v.path == *p));
        for item in &changes.loaded {
            changes.removed.insert(item.path.clone());
        }
        self.items.retain(|it| !changes.removed.contains(&it.path));
        self.items.append(&mut changes.loaded);
        // The watcher sorts the complete list, replacing the initial scan ranks.
        self.wanted = None;
        self.items
            .sort_by(|a, b| natord::compare(&name(&a.path), &name(&b.path)));
        if !changes.removed.is_empty() {
            self.loader.reset();
        }
        self.filter();
        self.anchor = self
            .items
            .iter()
            .position(|it| Some(&it.path) == anchor.as_ref());
        self.selected = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| selected.contains(&it.path).then_some(i))
            .collect();
        if let Some(p) = current {
            if let Some(id) = self.items.iter().position(|i| i.path == p) {
                self.current = Some(id);
                if changed {
                    self.player = None;
                    self.player_started = false;
                }
            } else if !self.order.is_empty() {
                self.view(self.order[index.min(self.order.len() - 1)]);
            } else {
                self.current = None;
                self.details = false;
                self.player = None;
                self.play = false;
            }
        } else {
            self.library.restore = self.library.last.clone();
        }
    }
}
