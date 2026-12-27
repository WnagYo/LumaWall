//! Per-folder scroll anchors and favorites shared by independently opened windows.
use super::*;
use std::path::Path;
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Mark {
    pub path: PathBuf,
    pub offset: f32,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Recent {
    pub folder: PathBuf,
    pub mark: Option<Mark>,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Library {
    pub recent: Vec<Recent>,
    #[serde(default)]
    pub book: organize::Collection,
    pub stars: HashSet<PathBuf>,
    #[serde(skip)]
    pub dir: Option<PathBuf>,
    #[serde(skip)]
    pub last: Option<Mark>,
    #[serde(skip)]
    pub restore: Option<Mark>,
}
impl Library {
    pub fn open(dir: Option<PathBuf>, initial: &HashSet<PathBuf>) -> Self {
        let mut library = dir
            .as_ref()
            .and_then(|d| Self::read(d))
            .unwrap_or_else(|| Self {
                stars: initial.clone(),
                ..Default::default()
            });
        library.dir = dir;
        library
    }
    pub fn read(dir: &Path) -> Option<Self> {
        serde_json::from_slice(&fs::read(dir.join("library.json")).ok()?).ok()
    }
    // Merge changes while holding the same short-lived lock in every window.
    pub fn change(&mut self, apply: impl FnOnce(&mut Self)) -> std::io::Result<()> {
        let Some(dir) = self.dir.clone() else {
            apply(self);
            return Ok(());
        };
        let lock = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(dir.join("library.lock"))?;
        lock.lock()?;
        let mut next = if dir.join("library.json").try_exists()? {
            Self::read(&dir).ok_or_else(|| {
                std::io::Error::other(tr(
                    "资料库无法读取，已保留原文件",
                    "Cannot read library. Existing file preserved.",
                ))
            })?
        } else {
            Self {
                stars: self.stars.clone(),
                ..Self::default()
            }
        };
        apply(&mut next);
        let tmp = dir.join(format!("library-{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec(&next)?)?;
        fs::rename(tmp, dir.join("library.json"))?;
        self.recent = next.recent;
        self.stars = next.stars;
        self.book = next.book;
        Ok(())
    }
    pub fn refresh(&mut self) {
        if let Some(saved) = self.dir.as_deref().and_then(Self::read) {
            self.recent = saved.recent;
            self.stars = saved.stars;
            self.book = saved.book;
        }
    }
    pub fn save_mark(&mut self, folder: PathBuf, mark: Option<Mark>) -> std::io::Result<()> {
        self.change(|lib| {
            lib.recent.retain(|e| e.folder != folder);
            lib.recent.insert(0, Recent { folder, mark });
            lib.recent.truncate(12);
        })
    }
    pub fn clear_history(&mut self) -> std::io::Result<()> {
        self.last = None;
        self.restore = None;
        self.change(|lib| lib.recent.clear())
    }
    pub fn favorite(&mut self, src: &Path, new: Option<PathBuf>) -> std::io::Result<()> {
        self.change(|lib| {
            lib.stars.remove(src);
            if let Some(path) = new {
                lib.stars.insert(path);
            }
        })
    }
}
impl Gallery {
    pub fn remember_position(&mut self) {
        if !self.opts.history
            || self.starred
            || self.desk.album.is_some()
            || self.album == 0
            || self.opts.folder == catalog::examples()
        {
            return;
        }
        let mark = self
            .current
            .map(|i| Mark {
                path: self.items[i].path.clone(),
                offset: 0.,
            })
            .or_else(|| self.library.restore.clone())
            .or_else(|| self.library.last.clone());
        if let Err(e) = self.library.save_mark(self.opts.folder.clone(), mark) {
            self.notify(e.to_string());
        }
    }
    pub fn update_favorite(&mut self, path: &Path, new: Option<PathBuf>) {
        if let Err(e) = self.library.favorite(path, new) {
            self.notify(e.to_string());
        }
        self.opts.stars = self.library.stars.clone();
        self.opts.save();
    }
    pub fn toggle_favorite(&mut self, path: &Path) {
        self.update_favorite(
            path,
            (!self.opts.stars.contains(path)).then(|| path.to_owned()),
        );
        if self.current.is_none() && self.starred {
            self.filter();
        }
    }
    pub fn recent_menu(&mut self, ui: &mut Ui, b: &Response) {
        if b.clicked() {
            self.library.refresh();
        }
        controls::popup(ui, b, |ui| {
            ui.set_width(235.);
            if self.library.recent.is_empty() {
                ui.label(tr("暂无最近文件夹", "No recent folders"));
                return;
            }
            let mut target = None;
            ScrollArea::vertical().max_height(205.).show(ui, |ui| {
                for entry in &self.library.recent {
                    let folder = &entry.folder;
                    let label = if name(folder).is_empty() {
                        folder.display().to_string()
                    } else {
                        name(folder)
                    };
                    if ui
                        .add_sized([235., 26.], Button::new(label).frame(false).truncate())
                        .on_hover_text(folder.display().to_string())
                        .clicked()
                    {
                        target = Some(folder.clone());
                    }
                }
            });
            ui.separator();
            if ui.button(tr("清空浏览记录", "Clear history")).clicked() {
                if let Err(e) = self.library.clear_history() {
                    self.notify(e.to_string());
                }
                ui.memory_mut(|m| m.close_popup());
            }
            if let Some(folder) = target {
                ui.memory_mut(|m| m.close_popup());
                if folder.is_dir() {
                    self.load(ui.ctx(), folder)
                } else {
                    self.notify(tr("该文件夹暂不可用", "Folder unavailable"))
                }
            }
        });
    }
}
#[test]
fn merge_windows_and_remember_anchor() {
    let dir = std::env::temp_dir().join(format!("lw-library-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut a = Library::open(Some(dir.clone()), &HashSet::new());
    let mut b = Library::open(Some(dir.clone()), &HashSet::new());
    let p = PathBuf::from("a/image.jpg");
    let q = PathBuf::from("b/other.png");
    a.favorite(&p, Some(p.clone())).unwrap();
    b.favorite(&q, Some(q.clone())).unwrap();
    a.save_mark(
        "a".into(),
        Some(Mark {
            path: p.clone(),
            offset: 0.25,
        }),
    )
    .unwrap();
    b.refresh();
    assert!(b.stars.contains(&p) && b.stars.contains(&q));
    assert_eq!(b.recent[0].mark.as_ref().unwrap().offset, 0.25);
    b.clear_history().unwrap();
    a.refresh();
    assert!(a.recent.is_empty());
    assert_eq!(a.stars.len(), 2);
    let _ = fs::remove_dir_all(dir);
}
