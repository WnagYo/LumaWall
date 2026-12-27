//! Local perceptual matching. A similarity score never authorizes removing a file.
use super::*;
use image::imageops::FilterType;
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
#[derive(Clone, Debug)]
struct Signature {
    edges: u128,
    palette: [u8; 48],
    aspect: f32,
    sharpness: f32,
}
impl Signature {
    fn from_image(im: &image::DynamicImage) -> Self {
        let little = im.resize_exact(9, 9, FilterType::Triangle).to_luma8();
        let mut edges = 0u128;
        for y in 0..8 {
            for x in 0..8 {
                let a = little.get_pixel(x, y).0[0];
                for (dx, dy) in [(1, 0), (0, 1)] {
                    let b = little.get_pixel(x + dx, y + dy).0[0];
                    edges = (edges << 1) | u128::from(a.saturating_add(3) < b);
                }
            }
        }
        let mut palette = [0; 48];
        palette.copy_from_slice(
            im.resize_exact(4, 4, FilterType::Triangle)
                .to_rgb8()
                .as_raw(),
        );
        let gray = im.resize_exact(128, 128, FilterType::Triangle).to_luma8();
        let data = gray.as_raw();
        let mut energy = 0.;
        for y in 1..127 {
            for x in 1..127 {
                let i = y * 128 + x;
                let v = data[i] as f32 * 4.
                    - data[i + 1] as f32
                    - data[i - 1] as f32
                    - data[i + 128] as f32
                    - data[i - 128] as f32;
                energy += v * v;
            }
        }
        Self {
            edges,
            palette,
            aspect: im.width() as f32 / im.height() as f32,
            sharpness: (energy / 15876_f32).sqrt(),
        }
    }
    fn score(&self, other: &Self) -> u8 {
        let ratio = self.aspect.min(other.aspect) / self.aspect.max(other.aspect);
        if ratio < 0.77 {
            return 0;
        }
        let edges = (self.edges ^ other.edges).count_ones() as f32 / 128.;
        if edges > 0.43 {
            return 0;
        }
        let color = self
            .palette
            .iter()
            .zip(&other.palette)
            .map(|(a, b)| a.abs_diff(*b) as u32)
            .sum::<u32>() as f32
            / 48.;
        (100. - edges * 67. - color * 0.64 - (1. - ratio) * 42.)
            .clamp(0., 100.)
            .round() as u8
    }
}
#[derive(Clone)]
struct Photo {
    id: usize,
    path: PathBuf,
    bytes: u64,
    stamp: std::time::SystemTime,
    hash: [u8; 32],
    mark: Signature,
    width: u32,
    height: u32,
    selected: bool,
    protected: bool,
    score: u8,
}
fn digest(path: &Path, stop: &AtomicBool) -> io::Result<[u8; 32]> {
    let mut f = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 65536];
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(sha.finalize().into());
        }
        sha.update(&buf[..n]);
    }
}
impl Photo {
    fn valid(&self) -> bool {
        fs::symlink_metadata(&self.path).is_ok_and(|m| {
            m.is_file() && m.modified().ok() == Some(self.stamp) && m.len() == self.bytes
        })
    }
    fn unchanged(&self) -> bool {
        self.valid()
            && digest(&self.path, &AtomicBool::new(false)).ok() == Some(self.hash)
            && self.valid()
    }
    fn read(id: usize, path: PathBuf, width: u32, height: u32, stop: &AtomicBool) -> Option<Self> {
        let meta = fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() || width == 0 || height == 0 {
            return None;
        }
        let hash = digest(&path, stop).ok()?;
        let im = thumbnail::load(&path, None).ok()?;
        let photo = Self {
            id,
            path,
            bytes: meta.len(),
            stamp: meta.modified().ok()?,
            hash,
            mark: Signature::from_image(&im),
            width,
            height,
            selected: false,
            protected: false,
            score: 100,
        };
        photo.valid().then_some(photo)
    }
    fn quality(&self) -> f32 {
        let pixels = self.width as f32 * self.height as f32;
        pixels.log2() + self.mark.sharpness.clamp(0., 80.) / 40.
    }
}
type Groups = Vec<Vec<Photo>>;
fn group(mut all: Vec<Photo>, threshold: u8, stop: &AtomicBool) -> Groups {
    // Compare to the highest-quality representative, avoiding transitive chains.
    all.sort_by(|a, b| b.quality().total_cmp(&a.quality()));
    let mut groups: Groups = vec![];
    let mut index: std::collections::HashMap<(u8, u8), Vec<usize>> = Default::default();
    let mut tried = vec![usize::MAX; all.len()];
    for (i, mut photo) in all.into_iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            return vec![];
        }
        let mut candidate = None;
        let bands = photo.mark.edges.to_le_bytes();
        for (k, b) in bands.iter().enumerate() {
            if let Some(bucket) = index.get(&(k as u8, *b)) {
                for &idx in bucket {
                    if tried[idx] == i {
                        continue;
                    }
                    tried[idx] = i;
                    let score = photo.mark.score(&groups[idx][0].mark);
                    if score >= threshold && candidate.is_none_or(|(_, s)| s < score) {
                        candidate = Some((idx, score))
                    }
                    if score == 100 {
                        break;
                    }
                }
            }
            if matches!(candidate, Some((_, 100))) {
                break;
            }
        }
        if let Some((idx, score)) = candidate {
            photo.score = score;
            groups[idx].push(photo);
        } else {
            for (k, b) in bands.into_iter().enumerate() {
                index.entry((k as u8, b)).or_default().push(groups.len());
            }
            groups.push(vec![photo]);
        }
    }
    groups.retain(|g| g.len() > 1);
    groups
}
fn protected(library: &library::Library, path: &Path) -> bool {
    let note = library.book.note(path);
    library.stars.contains(path) || note.stars >= 4 || note.flag == 1
}
fn cleanup(
    groups: &Groups,
    book: &library::Library,
    mut remove: impl FnMut(&Path) -> bool,
) -> (Vec<PathBuf>, usize) {
    let mut moved = vec![];
    let mut skipped = 0;
    for g in groups {
        let Some(keep) = g.iter().find(|e| !e.selected) else {
            skipped += g.len();
            continue;
        };
        if !g.iter().any(|p| p.selected) {
            continue;
        }
        for item in g.iter().filter(|p| p.selected) {
            let safe = item.id != keep.id
                && !item.protected
                && !protected(book, &item.path)
                && keep.unchanged()
                && item.unchanged()
                && matches!((fs::canonicalize(&keep.path),fs::canonicalize(&item.path)),(Ok(a),Ok(b)) if a!=b);
            if safe && remove(&item.path) {
                moved.push(item.path.clone())
            } else {
                skipped += 1
            }
        }
    }
    (moved, skipped)
}
enum Msg {
    Progress(usize),
    Done(Groups, usize),
    Moved(Vec<PathBuf>, usize),
}
#[derive(Default)]
pub struct Similar {
    stop: Arc<AtomicBool>,
    rx: Option<Receiver<Msg>>,
    groups: Option<Groups>,
    checked: usize,
    skipped: usize,
    total: usize,
    review: bool,
    confirm_after: Option<std::time::Instant>,
    pub(super) moving: bool,
}
impl Drop for Similar {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed)
    }
}
impl Similar {
    fn scan(&mut self, app: &Gallery, threshold: u8) {
        *self = Self::default();
        let jobs: Vec<_> = app
            .order
            .iter()
            .map(|&id| {
                let i = &app.items[id];
                (id, i.path.clone(), i.w, i.h)
            })
            .collect();
        self.total = jobs.len();
        let stop = self.stop.clone();
        let (tx, rx) = unbounded();
        self.rx = Some(rx);
        thread::spawn(move || {
            let mut all = vec![];
            let mut skipped = 0;
            for (k, (id, path, w, h)) in jobs.into_iter().enumerate() {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                match std::panic::catch_unwind(|| Photo::read(id, path, w, h, &stop)) {
                    Ok(Some(p)) => all.push(p),
                    _ => skipped += 1,
                }
                let _ = tx.send(Msg::Progress(k + 1));
            }
            let _ = tx.send(Msg::Done(group(all, threshold, &stop), skipped));
        });
    }
    pub fn show(&mut self, app: &mut Gallery, ctx: &Context) -> bool {
        if let Some(rx) = self.rx.clone() {
            for msg in rx.try_iter() {
                match msg {
                    Msg::Progress(i) => self.checked = i,
                    Msg::Done(mut groups, n) => {
                        app.library.refresh();
                        for p in groups.iter_mut().flatten() {
                            p.protected = protected(&app.library, &p.path);
                        }
                        self.groups = Some(groups);
                        self.skipped = n;
                        self.rx = None;
                    }
                    Msg::Moved(paths, failed) => {
                        let n = paths.len();
                        if let Err(e) = app.library.change(|lib| {
                            for p in &paths {
                                lib.book.move_path(p, None)
                            }
                        }) {
                            app.notify(e.to_string());
                        }
                        app.monitor.refresh();
                        app.notify(fmt_tr!(
                            "已移至回收站 {n} 张，跳过 {failed} 张",
                            "Moved {n} to trash, skipped {failed}"
                        ));
                        return false;
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let t = app.opts.theme;
        let mut close = false;
        let mut start = false;
        let mut submit = false;
        let mut pair = None;
        let busy = self.rx.is_some();
        let modal=Modal::new(Id::new("similar")).frame(Frame::window(&ctx.style()).fill(t.panel()).inner_margin(22).corner_radius(16)).show(ctx,|ui|{
            ui.set_width(637.);
            ui.spacing_mut().item_spacing=vec2(10.,11.);
            ui.horizontal(|ui|{
                ui.label(RichText::new(tr("相似图片","Similar photos")).font(ui::title_font(20.)));
                if !self.moving{ui.with_layout(Layout::right_to_left(Align::Center),|ui|{close=controls::icon(ui,controls::Icon::Close,tr("关闭","Close"),false).clicked();});}
            });
            if !self.review&&!busy{
                ui.horizontal(|ui|{
                    ui.label(tr("相似度阈值","Similarity threshold"));
                    let changed=ui.add(Slider::new(&mut app.opts.similarity,75..=100).suffix("%")).changed();
                    if changed{self.groups=None;}
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                        start=ui::primary(ui,tr("扫描当前列表","Scan current list")).clicked();
                    });
                });
            }
            if busy{
                if self.moving{ui.horizontal(|ui|{ui.spinner();ui.label(tr("复核文件并移到回收站…","Rechecking files before moving to trash…"));});}
                else{ui.add(ProgressBar::new(self.checked as f32/self.total.max(1) as f32).text(format!("{} / {}",self.checked,self.total)));}
                return
            }
            ui.label(RichText::new(tr("相似度仅供参考。收藏、精选和四星以上照片受保护。","Review matches carefully. Favorites, picks and 4–5 star photos are protected.")).size(13.).color(t.muted()));
            let Some(groups)=&mut self.groups else{
                ui.separator();
                ui.label(fmt_tr!("当前列表共 {} 张。会在本机比较画面结构和颜色，默认不勾选。","{} images. Visual structure and colors are compared locally. Nothing is preselected.",app.order.len()));
                return
            };
            let n=groups.len();let skipped=self.skipped;
            ui.separator();
            if self.review{ui.colored_label(t.accent(),tr("确认将以下勾选的文件移到回收站？","Move the following selected files to trash?"));}
            else{ui.label(fmt_tr!("找到 {n} 组   ·   跳过 {skipped} 张   ·   首张为建议保留项","{n} groups   ·   {skipped} skipped   ·   First image is the suggested keeper"));}
            if n==0{return}
            ScrollArea::vertical().id_salt(("similar-list",self.review)).max_height((ctx.screen_rect().height()-315.).clamp(138.,425.)).show(ui,|ui|{
                ui.set_width(617.);
                for (idx,g) in groups.iter_mut().enumerate(){
                    if self.review&&!g.iter().any(|p|p.selected){continue}
                    let k=idx+1;
                    let first=g[0].id;
                    let mut kept=g.iter().filter(|p|!p.selected).count();
                    ui.label(RichText::new(fmt_tr!("第 {k} 组  ·  {} 张","Group {k}  ·  {} photos",g.len())).font(ui::title_font(14.)));
                    for (i,photo) in g.iter_mut().enumerate(){
                        ui.push_id((k,i),|ui|{
                            ui.horizontal(|ui|{
                                if !self.review{
                                    if ui.add_enabled(!photo.protected&&(photo.selected||kept>1),Checkbox::without_text(&mut photo.selected)).changed(){
                                        if photo.selected{kept-=1}else{kept+=1}
                                    }
                                }else{
                                    ui.colored_label(if photo.selected{Color32::from_rgb(208,96,79)}else{t.muted()},if photo.selected{tr("移除","Trash")}else{tr("保留","Keep")});
                                }
                                let (r,_)=ui.allocate_exact_size(vec2(78.,58.),Sense::hover());
                                if ui.is_rect_visible(r){
                                    if let Some(Ok(tex))=app.loader.get(&photo.path,false){
                                        let size=tex.size_vec2();
                                        let fit=Scale::Fit.factor(size,r.size(),1.);
                                        Image::new(&tex).corner_radius(4).paint_at(ui,Rect::from_center_size(r.center(),size*fit));
                                    }
                                }
                                let label=if photo.protected{tr("受保护","Protected").to_owned()}else if i==0{tr("建议保留","Suggested").to_owned()}else{format!("{}%",photo.score)};
                                let (r,resp)=ui.allocate_exact_size(vec2(337.,56.),Sense::hover());
                                chrome::single_line(ui.painter(),r.left_top()+vec2(0.,13.),r.width(),&name(&photo.path),ui::title_font(14.),t.fg());
                                chrome::single_line(ui.painter(),r.left_top()+vec2(0.,38.),r.width(),&format!("{} × {}    ·    {}    ·    {}",photo.width,photo.height,storage::units(photo.bytes),label),FontId::proportional(12.5),if i==0||photo.protected{t.accent()}else{t.muted()});
                                resp.on_hover_text(photo.path.display().to_string());
                                if i!=0&&!self.review&&ui.button(tr("与首张对比","Compare")).clicked(){pair=Some([first,photo.id]);}
                            });
                            if self.review{ui.add(Label::new(RichText::new(photo.path.display().to_string()).size(12.).color(t.muted())).wrap());}
                        });
                    }
                    ui.separator();
                }
            });
            let selected=groups.iter().flatten().filter(|p|p.selected).count();
            ui.horizontal(|ui|{
                if self.review{
                    if ui.button(tr("返回选择","Back")).clicked(){self.review=false;}
                }else{
                    if ui.button(tr("选择未受保护的其余项","Select unprotected alternatives")).clicked(){
                        for g in groups.iter_mut(){for (i,p) in g.iter_mut().enumerate(){p.selected=i>0&&!p.protected;}}
                    }
                    if ui.button(tr("清空","Clear")).clicked(){for p in groups.iter_mut().flatten(){p.selected=false;}}
                }
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    let text=if self.review{fmt_tr!("确认移到回收站 ({selected})","Confirm trash ({selected})")}else{fmt_tr!("检查选择 ({selected})","Review ({selected})")};
                    let ready=!self.review||self.confirm_after.is_some_and(|at| std::time::Instant::now()>=at);
                    if !ready {ctx.request_repaint_after(std::time::Duration::from_millis(100));}
                    if ui.add_enabled_ui(selected>0&&ready,|ui|ui::primary(ui,&text)).inner.clicked(){
                        if self.review{submit=true}else{self.review=true;self.confirm_after=Some(std::time::Instant::now()+std::time::Duration::from_millis(600));}
                    }
                });
            });
        });
        if start {
            self.scan(app, app.opts.similarity);
        }
        if let Some(ids) = pair {
            app.comparison = Some(compare::Compare::pair(ids));
            app.player = None;
            app.player_started = false;
            app.play = false;
            app.loader.refocus();
            app.dialog = None;
            ctx.request_repaint();
            return true;
        }
        if submit {
            if let Err(e) = app.library.change(|_| {}) {
                app.notify(e.to_string());
                return true;
            }
            let groups = self.groups.take().unwrap();
            let (tx, rx) = unbounded();
            self.rx = Some(rx);
            self.moving = true;
            thread::spawn(move || {
                let Some(book) = library::Library::read(&home()) else {
                    let _ = tx.send(Msg::Moved(
                        vec![],
                        groups.iter().flatten().filter(|p| p.selected).count(),
                    ));
                    return;
                };
                let (paths, n) = cleanup(&groups, &book, |p| trash::delete(p).is_ok());
                let _ = tx.send(Msg::Moved(paths, n));
            });
        }
        self.moving || !(close || modal.should_close())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgb, RgbImage};
    #[test]
    fn matches_reencoded_images_but_not_unrelated_ones() {
        let dir = crate::tests::Directory::new();
        let pixels = RgbImage::from_fn(320, 210, |x, y| {
            Rgb([
                ((x / 32 + y / 42) % 2 * 200) as u8,
                (y % 230) as u8,
                (x / 2) as u8,
            ])
        });
        let im = DynamicImage::ImageRgb8(pixels);
        let a = dir.0.join("a.png");
        let b = dir.0.join("b.jpg");
        let c = dir.0.join("c.png");
        im.save(&a).unwrap();
        im.resize_exact(160, 105, FilterType::Triangle)
            .save(&b)
            .unwrap();
        DynamicImage::new_rgb8(160, 105).save(&c).unwrap();
        let running = AtomicBool::new(false);
        let list = [(&a, 320, 210), (&b, 160, 105), (&c, 160, 105)]
            .into_iter()
            .enumerate()
            .map(|(id, (p, w, h))| Photo::read(id, p.clone(), w, h, &running).unwrap())
            .collect();
        let mut groups = group(list, 90, &running);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);
        assert_eq!(groups[0][0].path, a);
        assert!(!groups[0][0].selected && !groups[0][1].selected);
        let mut lib = library::Library::default();
        groups[0][1].selected = true;
        assert_eq!(cleanup(&groups, &lib, |_| true).0, vec![b.clone()]);
        lib.stars.insert(b.clone());
        assert_eq!(cleanup(&groups, &lib, |_| panic!()).1, 1);
        lib.stars.clear();
        lib.book.notes.entry(b.clone()).or_default().stars = 4;
        assert_eq!(cleanup(&groups, &lib, |_| panic!()).1, 1);
        lib.book.notes.clear();
        lib.book.notes.entry(b.clone()).or_default().flag = 1;
        assert_eq!(cleanup(&groups, &lib, |_| panic!()).1, 1);
        lib.book.notes.clear();
        fs::write(&a, b"modified").unwrap();
        assert_eq!(cleanup(&groups, &lib, |_| panic!()).1, 1);
        groups[0][0].selected = true;
        assert_eq!(cleanup(&groups, &lib, |_| panic!()).1, 2);
    }
}
