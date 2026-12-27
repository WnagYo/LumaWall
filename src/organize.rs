//! Personal metadata is part of the user library. Neither cache owns these records.
use super::*;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Note {
    pub stars: u8,
    pub color: u8,
    pub flag: i8,
    pub rotation: usize,
    pub tags: String,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Collection {
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub notes: HashMap<PathBuf, Note>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub albums: BTreeMap<String, HashSet<PathBuf>>,
}
impl Collection {
    pub fn note(&self, path: &Path) -> &Note {
        static EMPTY: std::sync::LazyLock<Note> = std::sync::LazyLock::new(Note::default);
        self.notes.get(path).unwrap_or(&EMPTY)
    }
    pub fn move_path(&mut self, old: &Path, new: Option<&Path>) {
        if let Some(value) = self.notes.remove(old) {
            if let Some(p) = new {
                self.notes.insert(p.to_owned(), value);
            }
        }
        for members in self.albums.values_mut() {
            if members.remove(old) {
                if let Some(p) = new {
                    members.insert(p.to_owned());
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Rating(u8),
    Color(u8),
    Flag(i8),
    Rotate,
    Tags,
}
impl Change {
    fn apply(self, n: &mut Note, tags: &str) {
        match self {
            Self::Rating(v) => n.stars = v.min(5),
            Self::Color(v) => n.color = v.min(5),
            Self::Flag(v) => n.flag = v.clamp(-1, 1),
            Self::Rotate => n.rotation = (n.rotation + 1) % 4,
            Self::Tags => n.tags = tags.trim().chars().take(180).collect(),
        }
    }
}
pub fn palette(i: u8) -> Color32 {
    let c = [
        [143, 150, 158],
        [227, 83, 85],
        [235, 174, 45],
        [51, 164, 117],
        [73, 141, 232],
        [160, 111, 217],
    ][i.min(5) as usize];
    Color32::from_rgb(c[0], c[1], c[2])
}
pub fn colors() -> [&'static str; 6] {
    [
        tr("无", "None"),
        tr("红", "Red"),
        tr("黄", "Yellow"),
        tr("绿", "Green"),
        tr("蓝", "Blue"),
        tr("紫", "Purple"),
    ]
}
pub fn badge(p: &Painter, r: Rect, n: &Note) {
    if r.width() < 126.
        || r.height() < 88.
        || (n.stars == 0 && n.flag == 0 && n.color == 0 && n.tags.is_empty())
    {
        return;
    }
    let flag = match n.flag {
        1 => "P  ",
        -1 => "X  ",
        _ => "",
    };
    let rating = if n.stars == 0 {
        String::new()
    } else {
        format!("{} ★", n.stars)
    };
    let text = format!(
        "{flag}{rating}{}",
        if n.tags.is_empty() { "" } else { "  #" }
    );
    let font = ui::title_font(12.);
    let size = p.layout_no_wrap(text.clone(), font.clone(), WHITE).size().x;
    let extra = if n.color == 0 { 0. } else { 15. };
    let w = (size + extra + 14.).max(24.);
    let origin = r.center_top() + vec2(0., 22.);
    let area = Rect::from_center_size(origin, vec2(w, 24.));
    p.rect_filled(area, 7, Color32::from_black_alpha(175));
    if n.color != 0 {
        p.circle_filled(area.left_center() + vec2(12., 0.), 5., palette(n.color));
    }
    p.text(
        origin + vec2(extra / 2., 0.),
        Align2::CENTER_CENTER,
        text,
        font,
        WHITE,
    );
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub stars: u8,
    pub flag: i8,
    pub color: u8,
    pub direction: u8,
    pub long_edge: u32,
    pub format: String,
    pub from: String,
    pub to: String,
    pub place: String,
    pub camera: String,
    pub tag: String,
    pub min_mb: u32,
}
impl Filter {
    pub fn active(&self) -> bool {
        self != &Self::default()
    }
    pub fn valid(&self) -> bool {
        let valid = |s: &str| {
            s.is_empty()
                || s.len() == 10 && chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
        };
        valid(&self.from) && valid(&self.to) && (self.to.is_empty() || self.from <= self.to)
    }
    pub fn matches(&self, it: &Item, n: &Note) -> bool {
        if self.stars > n.stars
            || self.color != 0 && n.color != self.color
            || self.flag != 0 && n.flag != self.flag
        {
            return false;
        }
        let (w, h) = if n.rotation % 2 == 1 {
            (it.h, it.w)
        } else {
            (it.w, it.h)
        };
        if self.direction != 0
            && self.direction
                != if w == h {
                    3
                } else if w > h {
                    1
                } else {
                    2
                }
        {
            return false;
        }
        if w.max(h) < self.long_edge || it.bytes < self.min_mb as u64 * 1_048_576 {
            return false;
        }
        if !self.format.is_empty()
            && !it
                .path
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(&self.format))
        {
            return false;
        }
        if !self.from.is_empty() || !self.to.is_empty() {
            let Some(date) = it.time.get(..10) else {
                return false;
            };
            let date = date.replace('.', "-");
            if date < self.from || !self.to.is_empty() && date > self.to {
                return false;
            }
        }
        let has = |s: &str, q: &str| {
            q.trim().is_empty() || s.to_lowercase().contains(&q.trim().to_lowercase())
        };
        has(it.location(), &self.place)
            && has(&n.tags, &self.tag)
            && (has(&it.camera, &self.camera)
                || it
                    .exposure
                    .iter()
                    .any(|(tag, s)| *tag == exif::Tag::LensModel && has(s, &self.camera)))
    }
}
#[derive(Default)]
pub struct Desk {
    pub formats: Vec<String>,
    pub album: Option<String>,
    pub filter: Filter,
    pub draft: Filter,
    pub album_name: String,
    pub tags: String,
    pub remove: Option<String>,
    pub message: String,
}

impl Gallery {
    pub fn targets(&self) -> Vec<PathBuf> {
        if let Some(id) = self.current {
            return vec![self.items[id].path.clone()];
        }
        if !self.selected.is_empty() {
            return self
                .order
                .iter()
                .filter(|i| self.selected.contains(i))
                .map(|&i| self.items[i].path.clone())
                .collect();
        }
        self.anchor
            .filter(|i| self.order.contains(i))
            .map(|i| vec![self.items[i].path.clone()])
            .unwrap_or_default()
    }
    fn change_notes(&mut self, c: Change) -> Res<()> {
        let paths = self.targets();
        if paths.is_empty() {
            return Err(tr("请先选择照片", "Select photos first").into());
        }
        let tags = &self.desk.tags;
        self.library
            .change(|lib| {
                for path in &paths {
                    let n = lib.book.notes.entry(path.clone()).or_default();
                    c.apply(n, tags);
                    if *n == Note::default() {
                        lib.book.notes.remove(path);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let note = self.library.book.note(&paths[0]);
        if c == Change::Rotate {
            self.wall.clear();
        }
        if c == Change::Rotate && self.current.is_some() {
            self.angle = note.rotation;
            self.motion.reset();
            self.zoom = 0.;
            self.pan = Vec2::ZERO;
        }
        let msg = match c {
            Change::Rating(k) => fmt_tr!("评分  {k} / 5", "Rating  {k} / 5"),
            Change::Flag(1) => tr("已标记精选", "Picked").into(),
            Change::Flag(-1) => tr("已标记待删除", "Flagged for review").into(),
            Change::Flag(_) => tr("已取消标记", "Flag cleared").into(),
            Change::Color(i) => fmt_tr!("颜色标签 · {}", "Color label · {}", colors()[i as usize]),
            Change::Tags => tr("已保存文字标签", "Tags saved").into(),
            Change::Rotate => String::new(),
        };
        if self.current.is_none() && self.dialog.is_none() {
            self.refilter_after_edit();
        }
        if !msg.is_empty() {
            if self.dialog.is_some() {
                self.desk.message = msg;
            } else {
                self.notify(msg);
            }
        }
        Ok(())
    }
    pub fn refilter_after_edit(&mut self) {
        if self.desk.filter.active() || !self.search.is_empty() {
            self.filter();
        }
    }
    pub fn apply_change(&mut self, c: Change) {
        if let Err(err) = self.change_notes(c) {
            self.notify(err)
        }
    }
    pub fn desk_start(&mut self, c: Cmd) {
        self.desk.message.clear();
        self.desk.remove = None;
        self.desk.draft = self.desk.filter.clone();
        if c == Cmd::Filter {
            self.desk.formats = self
                .items
                .iter()
                .filter_map(|i| i.path.extension()?.to_str().map(str::to_ascii_uppercase))
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            self.desk.formats.sort();
        }
        self.desk.tags = match self.targets().as_slice() {
            [path] => self.library.book.note(path).tags.clone(),
            _ => String::new(),
        };
        self.dialog = Some(c);
    }
    pub fn desk_ui(&mut self, ctx: &Context, c: Cmd) {
        let t = self.opts.theme;
        let mut close = false;
        let mut next = None;
        let mut switch = None;
        let mut edit = None;
        let mut album_action = None;
        let frame = Frame::window(&ctx.style())
            .fill(t.panel())
            .inner_margin(22)
            .corner_radius(15)
            .stroke(Stroke::NONE);
        let modal=Modal::new(Id::new("organize")).frame(frame).show(ctx,|ui|{
            ui.set_width(585.);
            ui.spacing_mut().item_spacing=vec2(9.,10.);
            ui.horizontal(|ui|{
                ui.label(RichText::new(tr("照片管理","Organize")).font(ui::title_font(19.)));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    close=controls::icon(ui,controls::Icon::Close,tr("完成","Done"),false).clicked();
                });
            });
            ui.horizontal(|ui|{
                for (cmd,label) in [(Cmd::Mark,tr("评分与标记","Rate & label")),(Cmd::Albums,tr("我的相册","Albums")),(Cmd::Filter,tr("智能筛选","Filters"))]{
                    if !self.opts.display.features.allows(cmd){continue;}
                    if ui.selectable_label(c==cmd,label).clicked()&&c!=cmd{next=Some(cmd);}
                }
            });
            ui.separator();
            let paths=self.targets();
            let n=paths.len();
            ScrollArea::vertical().id_salt(("organize-body",format!("{c:?}"))).auto_shrink([false,true]).max_height((ctx.screen_rect().height()-235.).clamp(204.,450.)).show(ui,|ui|{
                ui.set_width(568.);
                match c{
                    Cmd::Mark=>{
                        if n==0{ui.label(tr("请先在照片墙选择图片，或在单图中打开此面板。","Select photos in the gallery or open a photo first."));return}
                        let value=self.library.book.note(&paths[0]);
                        ui.horizontal(|ui|{
                            if let Some(Ok(tex))=self.loader.get(&paths[0],false){
                                ui.add(Image::new(&tex).fit_to_exact_size(vec2(64.,48.)).maintain_aspect_ratio(true).corner_radius(5));
                            }
                            if n==1{ui.add(Label::new(RichText::new(name(&paths[0])).font(ui::title_font(15.))).truncate());}else{
                                ui.label(fmt_tr!("将应用到选中的 {n} 张照片","Changes apply to {n} selected photos"));
                            }
                        });
                        ui.add_space(5.);
                        Grid::new("labels").min_col_width(94.).spacing(vec2(16.,17.)).show(ui,|ui|{
                            ui.label(tr("星级评分","Rating"));
                            ui.horizontal(|ui|{
                                for k in 1..=5u8{
                                    if ui.selectable_label(n==1&&value.stars>=k,RichText::new("★").size(20.).color(if n==1&&value.stars>=k{Color32::from_rgb(228,165,51)}else{t.muted()})).on_hover_text(format!("{k} / 5")).clicked(){edit=Some(Change::Rating(k));}
                                }
                                if ui.small_button(tr("清除","Clear")).clicked(){edit=Some(Change::Rating(0));}
                            });ui.end_row();
                            ui.label(tr("颜色标签","Color"));
                            ui.horizontal(|ui|{
                                for (i,s) in colors().into_iter().enumerate(){
                                    let k=i as u8;
                                    let b=Button::new(RichText::new(if i==0{"–"}else{"●"}).color(palette(k)).size(19.)).selected(n==1&&value.color==k).min_size(vec2(34.,28.));
                                    if ui.add(b).on_hover_text(s).clicked(){edit=Some(Change::Color(k));}
                                }
                            });ui.end_row();
                            ui.label(tr("筛选标记","Flag"));
                            ui.horizontal(|ui|{
                                for (k,s) in [(1,tr("精选","Pick")),(-1,tr("待删除","Reject")),(0,tr("无标记","Unflag"))]{
                                    let s=format!("{s}  {}",self.opts.bindings.hint(Cmd::Label(Change::Flag(k))).unwrap_or_default());
                                    if ui.selectable_label(n==1&&value.flag==k,s).clicked(){edit=Some(Change::Flag(k));}
                                }
                            });ui.end_row();
                            ui.label(tr("文字标签","Tags"));
                            ui.horizontal(|ui|{
                                ui.add(TextEdit::singleline(&mut self.desk.tags).char_limit(180).desired_width(275.).hint_text(tr("旅行、风景","Travel, nature")));
                                if ui.button(tr("保存标签","Save tags")).clicked(){edit=Some(Change::Tags);}
                            });ui.end_row();
                        });
                        ui.label(RichText::new(tr("评分与标记立即保存，待删除标记不会移动文件。","Ratings and flags save immediately. Rejecting leaves files in place.")).size(12.).color(t.muted()));
                    }
                    Cmd::Filter=>{
                        let d=&mut self.desk.draft;
                        let formats=&self.desk.formats;
                        Grid::new("filter-grid").min_col_width(105.).spacing(vec2(16.,13.)).show(ui,|ui|{
                            if self.opts.display.features.ratings {
                            ui.label(tr("最低评分","Rating from"));ui.horizontal(|ui|{
                                for k in 0..=5{ui.selectable_value(&mut d.stars,k,if k==0{tr("全部","Any").to_string()}else{format!("{k} ★")});}
                            });ui.end_row();
                            ui.label(tr("标记","Flag"));ui.horizontal(|ui|{
                                for (k,v) in [(0,tr("全部","Any")),(1,tr("精选","Pick")),(-1,tr("待删除","Rejected"))]{ui.selectable_value(&mut d.flag,k,v);}
                            });ui.end_row();
                            ui.label(tr("颜色标签","Color"));ui.horizontal(|ui|{
                                ui.selectable_value(&mut d.color,0,tr("全部","Any"));
                                for k in 1..=5u8{ui.selectable_value(&mut d.color,k,RichText::new("●").size(18.).color(palette(k))).on_hover_text(colors()[k as usize]);}
                            });ui.end_row();
                            }
                            ui.label(tr("图片方向","Orientation"));ui.horizontal(|ui|{
                                for (i,v) in [tr("全部","Any"),tr("横图","Landscape"),tr("竖图","Portrait"),tr("方图","Square")].iter().enumerate(){ui.selectable_value(&mut d.direction,i as u8,*v);}
                            });ui.end_row();
                            ui.label(tr("格式与尺寸","Format & size"));
                            ui.horizontal(|ui|{
                                let all=tr("全部格式","All formats");
                                ComboBox::from_id_salt("format").selected_text(if d.format.is_empty(){all}else{&d.format}).show_ui(ui,|ui|{
                                    ui.selectable_value(&mut d.format,String::new(),all);
                                    for s in formats{ui.selectable_value(&mut d.format,s.clone(),s);}
                                });
                                ui.label(tr("长边 ≥","Long side ≥"));ui.add(DragValue::new(&mut d.long_edge).suffix(" px").range(0..=100000));
                                ui.add(DragValue::new(&mut d.min_mb).prefix("≥ ").suffix(" MB").range(0..=99999));
                            });ui.end_row();
                            ui.label(tr("照片日期","Date"));ui.horizontal(|ui|{
                                for field in [&mut d.from,&mut d.to]{ui.add(TextEdit::singleline(field).desired_width(140.).hint_text("YYYY-MM-DD"));}
                            });ui.end_row();
                            for (label,field) in [(tr("拍摄地点","Place"),&mut d.place),(tr("相机或镜头","Camera / lens"),&mut d.camera)]{
                                ui.label(label);ui.add(TextEdit::singleline(field).desired_width(320.));ui.end_row();
                            }
                            if self.opts.display.features.ratings {
                                ui.label(tr("文字标签","Tags"));ui.add(TextEdit::singleline(&mut d.tag).desired_width(320.));ui.end_row();
                            }
                        });
                    }
                    Cmd::Albums=>{
                        ui.horizontal(|ui|{
                            ui.add(TextEdit::singleline(&mut self.desk.album_name).desired_width(270.).char_limit(60).hint_text(tr("新相册名称","New album name")));
                            let s=self.desk.album_name.trim();
                            if ui.add_enabled(!s.is_empty()&&!self.library.book.albums.contains_key(s),Button::new(tr("新建相册","New album"))).clicked(){
                                album_action=Some((s.to_owned(),0));
                            }
                        });
                        ui.label(RichText::new(fmt_tr!("已选 {n} 张   ·   相册仅保存引用，移除不会删除原图","{n} selected   ·   Removing an album leaves originals in place")).size(13.).color(t.muted()));
                        let mut albums:Vec<_>=self.library.book.albums.keys().cloned().collect();albums.sort();
                        for key in albums{
                            let members=&self.library.book.albums[&key];
                            ui.separator();
                            ui.horizontal(|ui|{
                                let label=format!("{}  ·  {}",key,members.len());
                                if ui.add_sized([204.,29.],Button::new(RichText::new(label).font(ui::title_font(14.))).truncate()).on_hover_text(tr("打开相册","Open album")).clicked(){switch=Some(Some(key.clone()));}
                                if self.desk.remove.as_ref()==Some(&key){
                                    if ui.button(tr("确认删除相册","Delete album")).clicked(){album_action=Some((key.clone(),3));}
                                    if ui.button(tr("取消","Cancel")).clicked(){self.desk.remove=None;}
                                }else{
                                    if ui.add_enabled(n>0,Button::new(tr("添加所选","Add selected"))).clicked(){album_action=Some((key.clone(),1));}
                                    if ui.add_enabled(paths.iter().any(|p|members.contains(p)),Button::new(tr("移出所选","Remove selected"))).clicked(){album_action=Some((key.clone(),2));}
                                    if controls::icon(ui,controls::Icon::Trash,tr("删除相册","Delete album"),false).clicked(){self.desk.remove=Some(key.clone());}
                                }
                            });
                        }
                        if self.desk.album.is_some() && ui.link(tr("返回原文件夹","Return to folder")).clicked(){switch=Some(None);}
                    }
                    _=>{}
                }
            });
            ui.separator();
            ui.horizontal(|ui|{
                if c==Cmd::Filter{
                    if ui.button(tr("清空条件","Reset filters")).clicked(){self.desk.draft=Filter::default();}
                    if !self.desk.draft.valid(){ui.colored_label(t.accent(),tr("请检查日期范围","Check the date range"));}
                }else{ui.label(RichText::new(&self.desk.message).color(t.accent()));}
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if c==Cmd::Filter{
                        if ui.add_enabled_ui(self.desk.draft.valid(),|ui|ui::primary(ui,tr("应用筛选","Apply filters"))).inner.clicked(){
                            self.desk.filter=self.desk.draft.clone();
                            self.explorer=None;self.current=None;self.player=None;self.play=false;self.details=false;
                            self.anchor=None;self.selected.clear();self.library.restore=None;self.filter();
                            self.timeline.jump=Some(0);
                            close=true;
                        }
                    }else if ui::primary(ui,tr("完成","Done")).clicked(){close=true;}
                });
            });
        });
        if let Some(change) = edit {
            self.apply_change(change);
        }
        if let Some((key, op)) = album_action {
            let targets = self.targets();
            let result = self.library.change(|lib| {
                let albums = &mut lib.book.albums;
                match op {
                    0 => {
                        albums.entry(key.clone()).or_default();
                    }
                    1 => {
                        if let Some(a) = albums.get_mut(&key) {
                            a.extend(targets.iter().cloned());
                        }
                    }
                    2 => {
                        if let Some(a) = albums.get_mut(&key) {
                            for path in &targets {
                                a.remove(path);
                            }
                        }
                    }
                    _ => {
                        albums.remove(&key);
                    }
                }
            });
            match result {
                Err(e) => self.notify(e.to_string()),
                Ok(()) => {
                    self.desk.album_name.clear();
                    self.desk.message = tr("已保存", "Saved").to_owned();
                    if self.desk.album.as_ref() == Some(&key) && op >= 2 {
                        switch = Some(if op == 2 { Some(key) } else { None });
                    }
                }
            }
        }
        if let Some(album) = switch {
            self.dialog = None;
            self.open_source(ctx, self.opts.folder.clone(), false, album);
        } else if let Some(cmd) = next {
            self.desk_start(cmd);
        } else if close || modal.should_close() {
            self.dialog = None;
            if self.current.is_none() {
                self.refilter_after_edit();
            }
        }
    }
}
