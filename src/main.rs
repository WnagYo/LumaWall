#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod ahead;
mod animation;
mod storage;
#[macro_use]
mod i18n;
use i18n::{Language, tr};
mod appearance;
#[cfg(windows)]
mod associations;
mod cards;
mod catalog;
mod chrome;
mod compare;
mod controls;
mod details;
mod display;
mod duplicates;
mod explore;
mod extra;
mod thumbnail;
use appearance::{Preferences, Theme};
use display::{Display, Features, Motion, Scale};
mod bindings;
mod dialogs;
mod index;
mod library;
mod loader;
mod organize;
mod photo;
mod settings;
mod similar;
mod system;
mod timeline;
mod ui;
mod updates;
mod viewer_tools;
mod wall;
mod watch;
mod wheel;
use catalog::{Item, home, name};
use crossbeam_channel::{Receiver, unbounded};
use eframe::egui::*;
use photo::{Edit, Op, Res};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

const WHITE: Color32 = Color32::from_rgb(248, 246, 255);
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Options {
    folder: PathBuf,
    bindings: bindings::Bindings,
    auto_updates: bool,
    similarity: u8,
    stars: HashSet<PathBuf>,
    size: f32,
    wheel: wheel::Action,
    theme: Theme,
    language: Language,
    display: Display,
    compact: bool,
    meta: bool,
    recursive: bool,
    delay: u32,
    cycle: bool,
    autoplay: bool,
    auto_hide_bars: bool,
    remember: bool,
    cards: Option<cards::Cards>,
    history: bool,
    watch: bool,
    sort: usize,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            folder: catalog::examples(),
            bindings: bindings::Bindings::default(),
            auto_updates: false,
            similarity: 90,
            stars: HashSet::new(),
            size: 206.,
            wheel: wheel::Action::Zoom,
            theme: Theme::default(),
            language: Language::default(),
            display: Display::default(),
            compact: false,
            meta: true,
            recursive: false,
            delay: 4,
            cycle: true,
            autoplay: true,
            auto_hide_bars: true,
            remember: true,
            cards: None,
            history: true,
            watch: true,
            sort: 0,
        }
    }
}
impl Options {
    fn save(&self) {
        if let Ok(data) = serde_json::to_vec_pretty(self) {
            let _ = fs::write(home().join("settings.json"), data);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    Open,
    Folder,
    Wall,
    Star,
    Settings,
    Help,
    Info,
    Compare,
    Duplicates,
    Albums,
    Mark,
    Filter,
    Similar,
    Explore,
    Updates,
    Bindings,
    Label(organize::Change),
    Delete,
    Copy,
    Other,
    Reveal,
    Top,
    Full,
    Play,
    Prev,
    Next,
    Wallpaper,
    Default,
    SystemPrint,
    Edit(Op),
    Batch(Op),
    Refresh,
    Demo,
    Close,
}
struct Gallery {
    opts: Options,
    library: library::Library,
    desk: organize::Desk,
    updates: updates::Updates,
    similar: Option<similar::Similar>,
    explorer: Option<explore::Browser>,
    monitor: watch::Monitor,
    timeline: timeline::Navigation,
    marquee: cards::Marquee,
    last_view: Preferences,
    last_check: Instant,
    page: settings::Page,
    feature_explore: bool,
    sample_sheet: Option<TextureHandle>,
    #[cfg(windows)]
    formats: associations::Selection,
    items: Vec<Item>,
    order: Vec<usize>,
    selected: HashSet<usize>,
    current: Option<usize>,
    details: bool,
    comparison: Option<compare::Compare>,
    duplicates: Option<duplicates::Scan>,
    anchor: Option<usize>,
    starred: bool,
    search: String,
    loading: Option<Receiver<Vec<Item>>>,
    wanted: Option<PathBuf>,
    album: u64,
    loader: loader::Loader,
    player: Option<animation::Player>,
    player_started: bool,
    wall: wall::Wall,
    wheel: wheel::Wheel,
    paging: wheel::Paging,
    motion: Motion,
    direction: isize,
    pace: ahead::Pace,
    storage: storage::Storage,
    zoom: f32,
    pan: Vec2,
    angle: usize,
    top: bool,
    full: bool,
    bars: chrome::ViewerBars,
    film: viewer_tools::Film,
    play: bool,
    tick: Instant,
    cmd: Option<Cmd>,
    dialog: Option<Cmd>,
    edit: Option<Edit>,
    preview: Option<(String, TextureHandle)>,
    job: Option<Receiver<(usize, usize, String)>>,
    progress: String,
    toast: Option<(String, Instant)>,
    select_mode: bool,
    clipboard: Option<arboard::Clipboard>,
    reveal: bool,
}
impl Gallery {
    fn new(ctx: &Context) -> Self {
        ui::style(ctx);
        let _ = fs::create_dir_all(home());
        let mut opts: Options = fs::read(home().join("settings.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_default();
        opts.sort = opts.sort.min(5);
        opts.size = opts.size.clamp(wall::MIN, wall::MAX);
        if let Some(p) = Preferences::read(&home()) {
            p.apply(&mut opts);
        } else {
            if cfg!(feature = "preview") && !home().join("settings.json").exists() {
                opts.wheel = wheel::Action::Navigate;
            }
            let _ = Preferences::of(&opts).store(&home());
        }
        opts.language.activate(ctx);
        opts.theme.set(ctx);
        let path = std::env::args_os()
            .nth(1)
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .map(|p| std::path::absolute(&p).unwrap_or(p))
            .unwrap_or_else(|| {
                if opts.remember && opts.folder.is_dir() {
                    opts.folder.clone()
                } else {
                    catalog::examples()
                }
            });
        let app = Self::start(ctx, opts, path);
        #[cfg(windows)]
        {
            let mut app = app;
            if std::env::args_os()
                .nth(1)
                .is_some_and(|s| s == "--associations")
                || (std::env::args_os().nth(1).is_none() && associations::pending())
            {
                let _ = app.action(ctx, Cmd::Default);
            }
            app
        }
        #[cfg(not(windows))]
        app
    }
    fn start(ctx: &Context, opts: Options, path: PathBuf) -> Self {
        let library = library::Library::open((!cfg!(test)).then(home), &opts.stars);
        ctx.data_mut(|data| data.insert_temp(Id::new("shortcuts"), opts.bindings.clone()));
        let mut app = Self {
            library,
            desk: organize::Desk::default(),
            updates: updates::Updates::default(),
            similar: None,
            explorer: None,
            monitor: watch::Monitor::default(),
            timeline: timeline::Navigation::default(),
            marquee: cards::Marquee::default(),
            last_view: Preferences::of(&opts),
            last_check: Instant::now(),
            page: settings::Page::General,
            feature_explore: false,
            sample_sheet: None,
            #[cfg(windows)]
            formats: associations::Selection::default(),
            opts,
            items: vec![],
            order: vec![],
            selected: HashSet::new(),
            current: None,
            details: false,
            comparison: None,
            duplicates: None,
            anchor: None,
            starred: false,
            search: String::new(),
            loading: None,
            wanted: None,
            album: 0,
            loader: loader::Loader::new(ctx),
            player: None,
            player_started: false,
            wall: wall::Wall::default(),
            wheel: wheel::Wheel::default(),
            paging: wheel::Paging::default(),
            motion: Motion::default(),
            direction: 1,
            pace: ahead::Pace::default(),
            storage: storage::Storage::default(),
            zoom: 0.,
            pan: Vec2::ZERO,
            angle: 0,
            top: false,
            full: false,
            bars: chrome::ViewerBars::default(),
            film: viewer_tools::Film::default(),
            play: false,
            tick: Instant::now(),
            cmd: None,
            dialog: None,
            edit: None,
            preview: None,
            job: None,
            progress: String::new(),
            toast: None,
            select_mode: false,
            clipboard: None,
            reveal: false,
        };
        app.opts.stars = app.library.stars.clone();
        app.load(ctx, path);
        app
    }
    fn load(&mut self, ctx: &Context, path: PathBuf) {
        self.open_album(ctx, path, false);
    }
    fn switch_collection(&mut self, ctx: &Context, favorites: bool) {
        if favorites != self.starred || self.desk.album.is_some() {
            self.open_album(ctx, self.opts.folder.clone(), favorites);
        }
    }
    fn open_album(&mut self, ctx: &Context, path: PathBuf, favorites: bool) {
        self.open_source(ctx, path, favorites, None);
    }
    fn open_source(
        &mut self,
        ctx: &Context,
        path: PathBuf,
        favorites: bool,
        album: Option<String>,
    ) {
        self.details = false;
        self.comparison = None;
        self.film = viewer_tools::Film::default();
        self.remember_position();
        self.library.refresh();
        self.opts.stars = self.library.stars.clone();
        self.library.last = None;
        self.library.restore = None;
        self.explorer = None;
        self.desk = organize::Desk {
            album,
            ..Default::default()
        };
        self.monitor = watch::Monitor::default();
        self.paging = wheel::Paging::default();
        self.pace = ahead::Pace::default();
        self.marquee = cards::Marquee::default();
        self.timeline = timeline::Navigation::default();
        self.wall.sections.clear();
        let (tx, rx) = unbounded();
        self.loading = Some(rx);
        self.items.clear();
        self.order.clear();
        self.current = None;
        self.selected.clear();
        self.anchor = None;
        self.search.clear();
        self.starred = favorites;
        self.loader.reset();
        self.player = None;
        self.wall.clear();
        self.play = false;
        self.select_mode = false;
        self.album += 1;
        self.wanted = (!favorites && path.is_file()).then_some(path.clone());
        let root = if self.wanted.is_some() {
            path.parent().unwrap_or(&path).to_owned()
        } else {
            path
        };
        self.opts.folder = root.clone();
        if self.opts.history && !favorites && self.desk.album.is_none() && self.wanted.is_none() {
            self.library.restore = self
                .library
                .recent
                .iter()
                .find(|e| e.folder == root)
                .and_then(|e| e.mark.clone());
        }
        let stars = self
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
            .or_else(|| favorites.then(|| self.opts.stars.clone()));
        let recursive = self.opts.recursive;
        let use_index = self.opts.display.index;
        let first = self.wanted.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            if !favorites && root == catalog::examples() {
                let _ = catalog::samples();
            }
            let mut index = index::Index::open(use_index);
            if let Some(p) = first.clone() {
                if tx.send(vec![index.load(p, false)]).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
            let files = if let Some(stars) = stars {
                let mut files: Vec<_> = stars
                    .into_iter()
                    .filter(|p| p.is_file() && catalog::supported(p))
                    .collect();
                files.sort_by(|a, b| natord::compare(&name(a), &name(b)).then(a.cmp(b)));
                files
            } else {
                catalog::scan(&root, recursive)
            };
            index.flush();
            // Send the immediate neighbors before reading the rest of a large
            // folder. Grow a contiguous range so a turn cannot skip a gap.
            let pivot = first
                .as_ref()
                .and_then(|p| files.iter().position(|f| f == p));
            let mut send = |ids: &[usize]| {
                let v = ids
                    .iter()
                    .map(|&i| {
                        let mut item = index.load(files[i].clone(), false);
                        item.scan_rank = i;
                        item
                    })
                    .collect();
                if tx.send(v).is_err() {
                    return false;
                }
                ctx.request_repaint();
                index.flush();
                true
            };
            if let Some(at) = pivot {
                let mut next = at + 1..files.len();
                let mut prev = (0..at).rev();
                let mut batch = Vec::with_capacity(64);
                let mut limit = 2;
                while !next.is_empty() || prev.len() != 0 {
                    batch.extend(next.next());
                    batch.extend(prev.next());
                    if batch.len() >= limit {
                        if !send(&batch) {
                            return;
                        }
                        batch.clear();
                        limit = (limit * 4).min(64);
                    }
                }
                if !batch.is_empty() {
                    send(&batch);
                }
            } else {
                for start in (0..files.len()).step_by(64) {
                    let ids: Vec<_> = (start..(start + 64).min(files.len())).collect();
                    if !send(&ids) {
                        break;
                    }
                }
            }
        });
    }
    fn filter(&mut self) {
        self.wall.clear();
        let q = self.search.trim().to_lowercase();
        let items = &self.items;
        self.order = (0..items.len())
            .filter(|&i| {
                let it = &items[i];
                let note = self.library.book.note(&it.path);
                (!self.starred || self.opts.stars.contains(&it.path))
                    && self.desk.filter.matches(it, note)
                    && (q.is_empty()
                        || it.display_name().to_lowercase().contains(&q)
                        || name(&it.path).to_lowercase().contains(&q)
                        || it.location().to_lowercase().contains(&q)
                        || (self.opts.display.features.ratings
                            && note.tags.to_lowercase().contains(&q))
                        || it.time.contains(&q))
            })
            .collect();
        match self.opts.sort {
            1 | 4 | 5 => self
                .order
                .sort_by(|&i, &j| items[j].time.cmp(&items[i].time)),
            2 => self
                .order
                .sort_by(|&i, &j| items[i].time.cmp(&items[j].time)),
            3 => self
                .order
                .sort_by(|&i, &j| items[i].location().cmp(items[j].location())),
            _ => {
                // Neighbors arrive before more distant files. Restore natural
                // order without comparing file names on every incoming batch.
                if self.wanted.is_some() {
                    let start = usize::from(self.order.first() == Some(&0));
                    self.order[start..].sort_by_key(|&i| items[i].scan_rank);
                }
                if self.wanted.is_some() && self.order.first() == Some(&0) {
                    let first = name(&items[0].path);
                    let slot = self.order[1..].partition_point(|&i| {
                        natord::compare(&name(&items[i].path), &first).is_lt()
                    });
                    self.order[..=slot].rotate_left(1);
                }
            }
        }
        if self.current.is_none()
            && (!self.selected.is_empty() || self.anchor.is_some())
            && self.order.len() != self.items.len()
        {
            let visible: HashSet<_> = self.order.iter().copied().collect();
            self.selected.retain(|i| visible.contains(i));
            self.anchor = self.anchor.filter(|i| visible.contains(i));
        }
        self.wall.sections.clear();
        if self.opts.sort >= 4 {
            self.wall.sections = timeline::sections(&self.items, &self.order, self.opts.sort == 5);
        }
    }
    fn view(&mut self, id: usize) {
        self.paging.pending = 0;
        if self.current.is_none() {
            self.paging = wheel::Paging::default();
            self.bars = chrome::ViewerBars::default();
        }
        self.player = None;
        self.player_started = false;
        self.loader.clear_queue();
        self.motion.reset();
        self.pace.advance(Instant::now());
        if id >= self.items.len() {
            self.pan = Vec2::ZERO;
            self.zoom = 0.;
            return;
        }
        let angle = self.library.book.note(&self.items[id].path).rotation % 4;
        if let Some(old) = self.current.filter(|&i| {
            i < self.items.len() && self.opts.display.keep_zoom && self.zoom > 0. && !self.play
        }) {
            // Match the same relative center in the displayed orientation,
            // while keeping a constant pixel magnification across resolutions.
            let dimensions = |i: usize, angle: usize| {
                let it = &self.items[i];
                let size = vec2(it.w.max(1) as f32, it.h.max(1) as f32);
                if angle % 2 == 1 {
                    vec2(size.y, size.x)
                } else {
                    size
                }
            };
            self.pan = self.pan / dimensions(old, self.angle) * dimensions(id, angle);
        } else {
            self.zoom = 0.;
            self.pan = Vec2::ZERO;
        }
        self.current = Some(id);
        self.angle = angle;
        self.tick = Instant::now();
    }
    fn browse(&mut self, n: isize) {
        let turns = (self.paging.pending + n).clamp(-100, 100);
        self.paging.pending = 0;
        if turns == 0 {
            return;
        }
        if self.loading.is_some() {
            let at = self.order.iter().position(|i| Some(*i) == self.current);
            // Wrapping a partial list could show the same image or the wrong
            // neighbor. Date and place order also need the complete metadata.
            if self.opts.sort != 0
                || at.is_none_or(|at| {
                    !(0..self.order.len() as isize).contains(&(at as isize + turns))
                })
            {
                self.paging.pending = turns;
                return;
            }
        }
        if self.current.is_some() {
            self.step(turns);
        }
    }
    fn step(&mut self, n: isize) {
        if self.order.is_empty() {
            return;
        }
        let pos = self
            .order
            .iter()
            .position(|v| Some(*v) == self.current)
            .unwrap_or(0) as isize
            + n;
        let len = self.order.len() as isize;
        let target = if self.opts.cycle {
            pos.rem_euclid(len)
        } else {
            pos.clamp(0, len - 1)
        };
        if target != pos && !self.opts.cycle {
            self.play = false;
        }
        let id = self.order[target as usize];
        if Some(id) != self.current {
            self.direction = n.signum();
            self.view(id);
        }
    }
    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }
    fn poll(&mut self, ctx: &Context) {
        self.loader.configure(self.opts.display);
        self.storage.poll(ctx);
        self.loader.poll(ctx);
        if let Some(rx) = self.loading.clone() {
            let old = self.items.len();
            for _ in 0..12 {
                match rx.try_recv() {
                    Ok(chunk) => self.items.extend(chunk),
                    Err(crossbeam_channel::TryRecvError::Disconnected) => {
                        self.loading = None;
                        break;
                    }
                    Err(_) => break,
                }
            }
            if self.items.len() != old {
                if old == 0 && self.wanted.is_some() {
                    let paging = std::mem::take(&mut self.paging);
                    self.view(0);
                    self.paging = paging;
                }
                if self.opts.sort == 0
                    && self.search.is_empty()
                    && !self.starred
                    && !self.desk.filter.active()
                    && self.wanted.is_none()
                {
                    self.order.extend(old..self.items.len());
                } else {
                    self.filter();
                }
            }
            if self.dialog.is_some() || self.comparison.is_some() {
                // Never change the target underneath a modal action.
                self.paging.pending = 0;
            } else if self.paging.pending != 0
                && (self.items.len() != old || self.loading.is_none())
            {
                self.browse(0);
                ctx.request_repaint();
            }
            ctx.request_repaint_after(Duration::from_millis(40));
        }
        if let Some(rx) = self.job.clone() {
            for (i, n, msg) in rx.try_iter() {
                self.progress = fmt_tr!("正在处理  {i} / {n}", "Processing  {i} / {n}");
                if i == n {
                    self.job = None;
                    self.notify(msg);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(70));
        }
        if self.play && self.dialog.is_none() && self.paging.pending == 0 {
            if self.tick.elapsed().as_secs() >= self.opts.delay as u64 {
                self.tick = Instant::now();
                self.browse(1)
            }
            ctx.request_repaint_after(Duration::from_millis(120));
        }
    }
    fn action(&mut self, ctx: &Context, c: Cmd) -> Res<()> {
        use Cmd::*;
        if !self.opts.display.features.allows(c) {
            return Ok(());
        }
        match c {
            Open => {
                if let Some(p) = pick().pick_file() {
                    self.load(ctx, p)
                }
            }
            Folder => {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    self.load(ctx, p)
                }
            }
            Explore => {
                if self.loading.is_some() || self.job.is_some() {
                    return Err(
                        tr("请等待图片读取完成", "Wait for the current task to finish").into(),
                    );
                }
                self.play = false;
                if self.explorer.is_some() {
                    return self.action(ctx, Wall);
                }
                self.explorer = Some(explore::Browser::new(self));
                self.dialog = Some(Explore);
            }
            Mark | Albums | Filter => self.desk_start(c),
            Label(change) => self.apply_change(change),
            Updates => {
                self.updates.check();
                self.dialog = Some(c)
            }
            Bindings => self.dialog = Some(c),
            Similar => {
                if self.loading.is_some() || self.job.is_some() {
                    return Err(
                        tr("请等待当前任务完成", "Wait for the current task to finish").into(),
                    );
                }
                self.similar.get_or_insert_with(similar::Similar::default);
                self.dialog = Some(c);
            }
            Demo => self.load(ctx, catalog::examples()),
            Refresh => self.monitor.refresh(),
            Top => {
                self.top = !self.top;
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                }));
            }
            Full => {
                self.motion.last_input = ctx.input(|i| i.time);
                self.full = !self.full;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.full));
            }
            Compare => {
                self.comparison = Some(compare::Compare::new(self)?);
                self.player = None;
                self.player_started = false;
                self.play = false;
                self.loader.refocus();
            }
            Duplicates => {
                if self.loading.is_some() || self.job.is_some() {
                    return Err(
                        tr("请等待当前任务完成", "Wait for the current task to finish").into(),
                    );
                }
                self.duplicates = Some(duplicates::Scan::start(self));
                self.dialog = Some(c);
            }
            Wall => {
                self.paging = wheel::Paging::default();
                self.details = false;
                self.loader.refocus();
                self.reveal = self.current.is_some();
                self.anchor = self.current.or(self.anchor);
                self.player = None;
                self.current = None;
                self.play = false;
                self.filter();
                if let Some(mut browser) = self.explorer.take() {
                    browser.refresh(self);
                    self.explorer = Some(browser);
                    self.dialog = Some(Explore);
                    self.reveal = false;
                }
            }
            Close => {
                if self.dialog.is_some() {
                    self.dialog = None;
                    self.edit = None;
                    self.preview = None
                } else if self.details {
                    self.details = false;
                } else if self.full {
                    self.action(ctx, Full)?
                } else if self.current.is_some() {
                    self.action(ctx, Wall)?
                } else {
                    self.selected.clear();
                    self.select_mode = false;
                }
            }
            Settings => {
                self.page = settings::Page::General;
                #[cfg(windows)]
                {
                    self.formats = associations::Selection::read();
                }
                self.dialog = Some(c);
            }
            Help => self.dialog = Some(c),
            Prev | Next => {
                let turn = if c == Prev { -1 } else { 1 };
                if self.current.is_some() {
                    self.browse(turn)
                } else {
                    self.step(turn)
                }
            }
            Play => {
                if self.current.is_none() {
                    if let Some(&id) = self.order.first() {
                        self.view(id)
                    } else {
                        return Ok(());
                    }
                }
                self.play = !self.play;
                self.tick = Instant::now();
            }
            #[cfg(windows)]
            Default => {
                self.formats = associations::Selection::read();
                self.page = settings::Page::Types;
                self.dialog = Some(Default);
            }
            Batch(op) => {
                if self.job.is_some() {
                    return Err(tr(
                        "请等待上一项任务完成",
                        "Wait for the current task to finish.",
                    )
                    .into());
                }
                let files: Vec<_> = if self.selected.is_empty() {
                    pick().pick_files().unwrap_or_default()
                } else {
                    self.order
                        .iter()
                        .filter(|i| self.selected.contains(i))
                        .map(|&i| self.items[i].path.clone())
                        .collect()
                };
                if !files.is_empty() {
                    self.edit = Some(photo::Edit::new(op, files, true, 0, 0));
                    self.dialog = Some(c);
                }
            }
            _ => {
                let id = self.current.or(self.anchor).ok_or(tr(
                    "请先打开或右键选择图片",
                    "Open or right-click a photo first.",
                ))?;
                let it = &self.items[id];
                let p = &it.path;
                match c {
                    Star => {
                        self.toggle_favorite(&p.clone());
                    }
                    Info => {
                        if self.current.is_none() {
                            self.view(id);
                            self.details = true;
                        } else {
                            self.details = !self.details;
                        }
                    }
                    Delete => self.dialog = Some(c),
                    Copy => {
                        let image = photo::read(p)?.to_rgba8();
                        let (w, h) = image.dimensions();
                        let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
                        cb.set_image(arboard::ImageData {
                            width: w as _,
                            height: h as _,
                            bytes: image.into_raw().into(),
                        })
                        .map_err(|e| e.to_string())?;
                        self.clipboard = Some(cb);
                        self.notify(tr("已复制图片", "Image copied"));
                    }
                    Other => system::other(p)?,
                    Reveal => system::reveal(p)?,
                    #[cfg(windows)]
                    Wallpaper => system::wallpaper(p)?,
                    SystemPrint => {
                        #[cfg(windows)]
                        system::print(p, 1., 0)?;
                        #[cfg(not(windows))]
                        {
                            self.dialog = Some(Edit(Op::Print));
                            self.edit = Some(photo::Edit::new(
                                Op::Print,
                                vec![p.clone()],
                                false,
                                it.w,
                                it.h,
                            ));
                        }
                    }
                    Edit(op) => {
                        if self.job.is_some() {
                            return Err(tr(
                                "请等待上一项任务完成",
                                "Wait for the current task to finish.",
                            )
                            .into());
                        }
                        let mut ed = photo::Edit::new(op, vec![p.clone()], false, it.w, it.h);
                        if op == Op::Save && self.current.is_some() {
                            ed.angle = self.angle;
                        }
                        self.edit = Some(ed);
                        self.dialog = Some(c);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
fn pick() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter(tr("图片", "Images"), catalog::FORMATS)
}

impl eframe::App for Gallery {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.sync_view(ctx);
        self.poll(ctx);
        self.poll_updates(ctx);
        if self.comparison.is_none() {
            self.check_collection(ctx);
            self.watch_folder(ctx);
        }
        if self.dialog.is_none() && self.comparison.is_none() {
            if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
            {
                self.load(ctx, p);
            }
            if self.current.is_none()
                && self.loading.is_some()
                && self.wanted.is_some()
                && self.items.is_empty()
                && self.opts.wheel == wheel::Action::Navigate
                && !ctx.memory(|m| m.any_popup_open())
            {
                let pages = ctx.input(|i| self.paging.pages(&i.events, i.time));
                if pages != 0 {
                    self.browse(pages);
                }
            }
            self.keys(ctx);
        }
        let theme = self.opts.theme;
        let margins = Margin::ZERO;
        CentralPanel::default()
            .frame(Frame::NONE.fill(theme.surface()).inner_margin(margins))
            .show(ctx, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                    ui.set_opacity(1.);
                }
                if let Some(mut comparison) = self.comparison.take() {
                    if comparison.show(ui, self) {
                        self.comparison = Some(comparison)
                    } else {
                        self.loader.refocus();
                        if self.similar.is_some() {
                            self.cmd = Some(Cmd::Similar);
                        }
                        ui.ctx().request_repaint();
                    }
                } else if self.current.is_some() {
                    self.viewer(ui)
                } else {
                    self.wall(ui)
                }
            });
        self.dialogs(ctx);
        self.sync_view(ctx);
        if let Some(c) = self.cmd.take() {
            if let Err(e) = self.action(ctx, c) {
                self.notify(e);
            }
            ctx.request_repaint();
        }
        if let Some((msg, t)) = &self.toast {
            if t.elapsed().as_secs() < 6 {
                Area::new("message".into())
                    .interactable(false)
                    .order(Order::Tooltip)
                    .anchor(Align2::CENTER_BOTTOM, [0., -50.])
                    .show(ctx, |ui| {
                        Frame::popup(ui.style())
                            .fill(theme.panel())
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.set_max_width(560.);
                                ui.label(msg);
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                self.toast = None;
            }
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.details = false;
        self.comparison = None;
        self.film = viewer_tools::Film::default();
        self.remember_position();
        self.library.refresh();
        self.opts.stars = self.library.stars.clone();
        self.opts.save();
    }
}
fn main() -> eframe::Result {
    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--unregister")
    {
        associations::uninstall();
        return Ok(());
    }
    let mut viewport = ViewportBuilder::default()
        .with_inner_size([1180., 734.])
        .with_min_inner_size([760., 510.])
        .with_drag_and_drop(true);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(&include_bytes!("App.ico")[22..]) {
        viewport = viewport.with_icon(icon);
    }
    eframe::run_native(
        if cfg!(feature = "preview") {
            concat!("LumaWall Preview ", env!("CARGO_PKG_VERSION"))
        } else {
            "LumaWall"
        },
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Gallery::new(&cc.egui_ctx)))),
    )
}

#[cfg(test)]
mod tests;
