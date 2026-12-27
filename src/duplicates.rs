use super::*;
use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    hash::Hasher,
    io::{self, Read},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::SystemTime,
};

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
    selected: bool,
}
impl Entry {
    fn open(path: PathBuf) -> io::Result<Self> {
        let m = fs::symlink_metadata(&path)?;
        if !m.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Self {
            path,
            bytes: m.len(),
            modified: m.modified()?,
            selected: false,
        })
    }
    fn unchanged(&self) -> bool {
        Self::open(self.path.clone())
            .is_ok_and(|e| e.bytes == self.bytes && e.modified == self.modified)
    }
}

fn fingerprint(path: &Path, stop: &AtomicBool) -> io::Result<u64> {
    let mut f = fs::File::open(path)?;
    let mut buf = vec![0; 65536];
    let mut hash = DefaultHasher::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(hash.finish());
        }
        hash.write(&buf[..n]);
    }
}
fn identical(a: &Entry, b: &Entry, stop: &AtomicBool) -> io::Result<bool> {
    if fs::canonicalize(&a.path)? == fs::canonicalize(&b.path)?
        || a.bytes != b.bytes
        || a.path == b.path
        || !a.unchanged()
        || !b.unchanged()
    {
        return Ok(false);
    }
    let mut left = fs::File::open(&a.path)?;
    let mut right = fs::File::open(&b.path)?;
    let (mut x, mut y) = (vec![0; 65536], vec![0; 65536]);
    let mut remain = a.bytes;
    while remain != 0 {
        if stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let n = remain.min(x.len() as u64) as usize;
        left.read_exact(&mut x[..n])?;
        right.read_exact(&mut y[..n])?;
        if x[..n] != y[..n] {
            return Ok(false);
        }
        remain -= n as u64;
    }
    Ok(a.unchanged() && b.unchanged())
}
type Groups = Vec<Vec<Entry>>;
fn find(paths: Vec<PathBuf>, stop: &AtomicBool, progress: impl Fn(usize)) -> (Groups, usize) {
    let mut skipped = 0;
    let mut sizes = HashMap::new();
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    for path in paths {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match Entry::open(path) {
            Ok(e) if fs::canonicalize(&e.path).is_ok_and(|p| seen.insert(p)) => {
                *sizes.entry(e.bytes).or_insert(0) += 1;
                entries.push(e);
            }
            _ => skipped += 1,
        }
    }
    let mut by_hash: HashMap<(u64, u64), Vec<usize>> = HashMap::new();
    let mut groups: Groups = vec![];
    for (i, e) in entries.into_iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if i % 16 == 0 {
            progress(i)
        }
        if sizes[&e.bytes] < 2 {
            continue;
        }
        let Ok(hash) = fingerprint(&e.path, stop) else {
            skipped += 1;
            continue;
        };
        let candidates = by_hash.entry((e.bytes, hash)).or_default();
        let mut equal = None;
        for &idx in candidates.iter() {
            match identical(&groups[idx][0], &e, stop) {
                Ok(true) => {
                    equal = Some(idx);
                    break;
                }
                Err(_) => {
                    skipped += 1;
                    break;
                }
                Ok(false) => {}
            }
        }
        if let Some(idx) = equal {
            groups[idx].push(e)
        } else {
            candidates.push(groups.len());
            groups.push(vec![e]);
        }
    }
    groups.retain(|group| group.len() > 1);
    (groups, skipped)
}

fn clean(groups: &Groups, mut remove: impl FnMut(&Path) -> bool) -> (Vec<PathBuf>, usize) {
    let mut moved = vec![];
    let mut failed = 0;
    for group in groups {
        let keep = group.iter().find(|e| !e.selected);
        for e in group.iter().filter(|e| e.selected) {
            if keep.is_some_and(|k| identical(k, e, &AtomicBool::new(false)).unwrap_or(false))
                && remove(&e.path)
            {
                moved.push(e.path.clone());
            } else {
                failed += 1
            }
        }
    }
    (moved, failed)
}
enum Event {
    Progress(usize),
    Found(Groups, usize),
    Done(Vec<PathBuf>, usize),
}
pub struct Scan {
    rx: Receiver<Event>,
    stop: Arc<AtomicBool>,
    total: usize,
    checked: usize,
    skipped: usize,
    groups: Option<Groups>,
    confirm: bool,
    moving: bool,
}
impl Drop for Scan {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed)
    }
}
impl Scan {
    pub fn start(app: &Gallery) -> Self {
        let (tx, rx) = unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let paths: Vec<_> = app
            .order
            .iter()
            .map(|&id| app.items[id].path.clone())
            .collect();
        let total = paths.len();
        thread::spawn(move || {
            let (groups, skipped) = find(paths, &flag, |i| {
                let _ = tx.send(Event::Progress(i));
            });
            let _ = tx.send(Event::Found(groups, skipped));
        });
        Self {
            rx,
            stop,
            total,
            checked: 0,
            skipped: 0,
            groups: None,
            confirm: false,
            moving: false,
        }
    }
    pub fn show(&mut self, ctx: &Context, app: &mut Gallery) -> bool {
        for event in self.rx.try_iter() {
            match event {
                Event::Progress(i) => self.checked = i,
                Event::Found(groups, n) => {
                    self.groups = Some(groups);
                    self.skipped = n;
                }
                Event::Done(paths, failed) => {
                    let count = paths.len();
                    if let Err(e) = app.library.change(|lib| {
                        for path in &paths {
                            lib.book.move_path(path, None)
                        }
                    }) {
                        app.notify(e.to_string());
                    }
                    for path in paths {
                        if app.opts.stars.contains(&path) {
                            app.update_favorite(&path, None)
                        }
                    }
                    app.monitor.refresh();
                    app.notify(fmt_tr!(
                        "已移到回收站 {count} 张，跳过 {failed} 张",
                        "Moved {count} to trash, skipped {failed}"
                    ));
                    return false;
                }
            }
        }
        let t = app.opts.theme;
        let mut close = false;
        let mut submit = false;
        let frame = Frame::window(&ctx.style())
            .fill(t.panel())
            .inner_margin(24)
            .corner_radius(16)
            .stroke(Stroke::NONE);
        let modal=Modal::new(Id::new("duplicates")).frame(frame).show(ctx,|ui|{
            ui.set_width(614.);
            ui.style_mut().wrap_mode=Some(TextWrapMode::Wrap);
            ui.spacing_mut().item_spacing.y=10.;
            ui.horizontal(|ui|{
                ui.label(RichText::new(tr("查找重复图片","Find duplicates")).font(ui::title_font(20.)));
                if !self.moving{
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                        close=controls::icon(ui,controls::Icon::Close,tr("关闭","Close"),false).clicked();
                    });
                }
            });
            let n=self.total;
            if self.moving || self.groups.is_none(){
                ui.horizontal(|ui|{
                    ui.spinner();
                    ui.label(if self.moving{tr("正在复核并移到回收站…","Verifying and moving to trash…").to_owned()}else{fmt_tr!("正在检查当前列表  {} / {n}","Scanning current list  {} / {n}",self.checked)});
                });
                ctx.request_repaint_after(Duration::from_millis(80));
                return
            }
            let groups=self.groups.as_mut().unwrap();
            let count=groups.len();
            ui.label(RichText::new(fmt_tr!("当前列表 {n} 张   ·   {count} 组内容完全相同   ·   跳过 {} 张","{n} images   ·   {count} exact duplicate groups   ·   {} skipped",self.skipped)).color(t.muted()).size(13.));
            ui.separator();
            if groups.is_empty(){ui.label(tr("没有发现重复文件","No duplicates found"));return}
            if self.confirm{
                ui.label(RichText::new(tr("确认将勾选的文件移到回收站？每组至少保留一张。","Move checked files to trash? At least one copy per group will be kept.")).color(t.accent()));
            }else{
                ui.label(tr("勾选要移到回收站的文件，每组至少保留一张。","Check files to move to trash. Keep at least one copy per group."));
            }
            ScrollArea::vertical().max_height((ctx.screen_rect().height()-298.).clamp(155.,460.)).id_salt(self.confirm).show(ui,|ui|{
                for (idx,group) in groups.iter_mut().enumerate(){
                    if self.confirm&&!group.iter().any(|e|e.selected){continue}
                    let k=idx+1;
                    ui.add_space(3.);
                    let bytes=group[0].bytes as f64/1024.;
                    ui.horizontal(|ui|{
                        let (rect,_)=ui.allocate_exact_size(vec2(52.,40.),Sense::hover());
                        if ui.is_rect_visible(rect){
                            if let Some(Ok(tex))=app.loader.get(&group[0].path,false){
                                let sz=tex.size_vec2();
                                let fit=Scale::Fit.factor(sz,rect.size(),1.);
                                ui.painter().image(tex.id(),Rect::from_center_size(rect.center(),sz*fit),Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),Color32::WHITE);
                            }
                        }
                        ui.label(RichText::new(fmt_tr!("第 {k} 组   ·   {bytes:.1} KB / 张","Group {k}   ·   {bytes:.1} KB each")).font(ui::title_font(14.)));
                    });
                    let mut remaining=group.iter().filter(|e|!e.selected).count();
                    for e in group{
                        let path=e.path.display().to_string();
                        if self.confirm{
                            let label=if e.selected{tr("移除","Trash")}else{tr("保留","Keep")};
                            ui.add(Label::new(RichText::new(format!("{label}    {path}")).size(13.).color(if e.selected{t.fg()}else{t.muted()})).wrap());
                        }else{
                            let enabled=e.selected||remaining>1;
                            if ui.add_enabled(enabled,Checkbox::new(&mut e.selected,RichText::new(path).size(13.))).changed(){
                                if e.selected{remaining-=1}else{remaining+=1}
                            }
                        }
                    }
                    ui.separator();
                }
            });
            let files=groups.iter().flatten().filter(|e|e.selected).count();
            ui.horizontal(|ui|{
                if self.confirm{
                    if ui.button(tr("返回选择","Back")).clicked(){self.confirm=false;}
                }else if ui.button(tr("每组保留首张","Keep first of each")).clicked(){
                    for g in groups.iter_mut(){for (i,e) in g.iter_mut().enumerate(){e.selected=i>0;}}
                }else if ui.button(tr("清空选择","Clear")).clicked(){
                    for e in groups.iter_mut().flatten(){e.selected=false;}
                }
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    let text=if self.confirm{fmt_tr!("确认移到回收站 ({files})","Move to trash ({files})")}else{fmt_tr!("检查选择 ({files})","Review ({files})")};
                    if ui.add_enabled_ui(files>0,|ui|ui::primary(ui,&text)).inner.clicked(){
                        if self.confirm{submit=true}else{self.confirm=true}
                    }
                });
            });
        });
        if submit {
            let (tx, rx) = unbounded();
            self.rx = rx;
            self.moving = true;
            let groups = self.groups.take().unwrap();
            thread::spawn(move || {
                let (paths, failed) = clean(&groups, |p| trash::delete(p).is_ok());
                let _ = tx.send(Event::Done(paths, failed));
            });
        }
        self.moving || !(close || modal.should_close())
    }
}

#[test]
fn exact_only_keeps_a_copy_and_rechecks_changes() {
    let dir = std::env::temp_dir().join(format!("lumawall-dupes-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let paths = ["first.png", "second.png", "other.png", "third.png"].map(|n| dir.join(n));
    for path in &paths {
        fs::write(path, vec![3u8; 132000]).unwrap();
    }
    let mut other = vec![3u8; 132000];
    other[131999] = 2;
    fs::write(&paths[2], &other).unwrap();
    let (mut groups, skip) = find(paths.to_vec(), &AtomicBool::new(false), |_| {});
    assert_eq!((groups.len(), groups[0].len(), skip), (1, 3, 0));
    assert!(groups[0].iter().all(|e| !e.selected));
    for entry in &mut groups[0] {
        entry.selected = true;
    }
    assert_eq!(clean(&groups, |_| panic!()).1, 3);
    groups[0][0].selected = false;
    fs::write(&paths[3], other).unwrap();
    let (moved, failed) = clean(&groups, |_| true);
    assert_eq!(moved, vec![paths[1].clone()]);
    assert_eq!(failed, 1);
    fs::remove_file(&paths[0]).unwrap();
    assert_eq!(clean(&groups, |_| panic!()).1, 2);
    fs::remove_dir_all(dir).unwrap();
}
