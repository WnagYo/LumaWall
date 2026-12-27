//! Release checks only contact the project's GitHub release endpoint. No photo data is sent.
use super::*;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
const API: &str = "https://api.github.com/repos/WnagYo/LumaWall/releases/latest";
const RELEASES: &str = "https://github.com/WnagYo/LumaWall/releases/latest";
const MAX: u64 = 160 << 20;
#[derive(Deserialize, Clone)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
fn version(s: &str) -> Option<[u32; 3]> {
    let mut it = s.strip_prefix('v').unwrap_or(s).split('.');
    let out = [
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ];
    (it.next().is_none()
        && s.strip_prefix('v').unwrap_or(s) == format!("{}.{}.{}", out[0], out[1], out[2]))
    .then_some(out)
}
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(95)))
        .build()
        .into()
}
fn latest() -> Res<Release> {
    let res = agent()
        .get(API)
        .header("User-Agent", "LumaWall-Update")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?;
    let mut data = vec![];
    res.into_body()
        .into_reader()
        .take(1 << 20)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    let rel: Release = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    if !rel.tag_name.starts_with('v') || version(&rel.tag_name).is_none() {
        return Err("Unexpected version".into());
    }
    Ok(rel)
}
fn asset(rel: &Release, en: bool) -> Option<&Asset> {
    let v = rel.tag_name.strip_prefix('v')?;
    let name = if cfg!(all(windows, target_arch = "x86_64")) {
        format!(
            "LumaWall-{v}-windows-x64{}.msi",
            if en { "-en" } else { "" }
        )
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "LumaWall-macos-arm64.tar.gz".into()
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "LumaWall-linux-x64.tar.gz".into()
    } else {
        return None;
    };
    rel.assets.iter().find(|a| {
        a.name == name
            && a.size > 0
            && a.size <= MAX
            && a.digest
                .as_ref()
                .is_some_and(|s| s.len() == 71 && s.starts_with("sha256:"))
    })
}
fn verify(data: &[u8], a: &Asset) -> bool {
    data.len() as u64 == a.size
        && a.digest.as_deref() == Some(&format!("sha256:{:x}", Sha256::digest(data)))
}
fn download(tag: &str, a: &Asset) -> Res<PathBuf> {
    let url = format!(
        "https://github.com/WnagYo/LumaWall/releases/download/{tag}/{}",
        a.name
    );
    let mut data = Vec::new();
    agent()
        .get(&url)
        .header("User-Agent", "LumaWall-Update")
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .into_reader()
        .take(a.size + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if !verify(&data, a) {
        return Err(tr("更新包校验失败", "Update checksum mismatch").into());
    }
    let folder = home().join("updates").join(tag);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let file = folder.join(&a.name);
    let part = folder.join(format!("{}.part", std::process::id()));
    let mut out = fs::File::create_new(&part).map_err(|e| e.to_string())?;
    let saved = out.write_all(&data).and_then(|_| out.sync_all());
    drop(out);
    if let Err(e) = saved.and_then(|_| fs::rename(&part, &file)) {
        let _ = fs::remove_file(&part);
        return Err(e.to_string());
    }
    Ok(file)
}
enum Reply {
    Checked(Release),
    Downloaded(PathBuf),
}
#[derive(Default)]
pub struct Updates {
    request: Option<Receiver<Res<Reply>>>,
    result: Option<Release>,
    error: Option<String>,
    file: Option<PathBuf>,
    downloading: bool,
    startup: bool,
}
impl Updates {
    pub fn check(&mut self) {
        if self.file.is_none() {
            self.run(None)
        }
    }
    fn run(&mut self, download: Option<(String, Asset)>) {
        if self.request.is_some() {
            return;
        }
        let (tx, rx) = unbounded();
        self.request = Some(rx);
        self.error = None;
        self.file = None;
        self.downloading = download.is_some();
        if !self.downloading {
            self.result = None;
        }
        thread::spawn(move || {
            let result = if let Some((tag, a)) = download {
                self::download(&tag, &a).map(Reply::Downloaded)
            } else {
                latest().map(Reply::Checked)
            };
            let _ = tx.send(result);
        });
    }
    fn newer(&self) -> bool {
        self.result
            .as_ref()
            .is_some_and(|r| version(&r.tag_name) > version(env!("CARGO_PKG_VERSION")))
    }
}
impl Gallery {
    pub fn poll_updates(&mut self, ctx: &Context) {
        let state = &mut self.updates;
        if !state.startup {
            state.startup = true;
            if self.opts.auto_updates && !cfg!(test) {
                let now = chrono::Utc::now().timestamp();
                let last = fs::read_to_string(home().join("last-check"))
                    .ok()
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                if now.saturating_sub(last) >= 86400 {
                    state.run(None);
                }
            }
        }
        let Some(rx) = &state.request else { return };
        match rx.try_recv() {
            Err(crossbeam_channel::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(300));
                return;
            }
            Ok(Ok(Reply::Checked(rel))) => {
                state.result = Some(rel);
                if !cfg!(test) {
                    let _ = fs::write(
                        home().join("last-check"),
                        chrono::Utc::now().timestamp().to_string(),
                    );
                }
            }
            Ok(Ok(Reply::Downloaded(file))) => state.file = Some(file),
            Ok(Err(e)) => state.error = Some(e),
            Err(_) => state.error = Some(tr("连接中断", "Connection interrupted").into()),
        }
        state.request = None;
        if state.newer() && self.dialog != Some(Cmd::Updates) {
            self.notify(tr(
                "发现新版，请在「更多 → 检查更新」中查看",
                "Update available in More → Check for updates",
            ));
        }
    }
    pub fn update_dialog(&mut self, ctx: &Context) {
        let t = self.opts.theme;
        let state = &mut self.updates;
        let mut close = false;
        let modal = Modal::new(Id::new("updates"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(t.panel())
                    .inner_margin(24)
                    .corner_radius(16),
            )
            .show(ctx, |ui| {
                ui.set_width(445.);
                ui.spacing_mut().item_spacing.y = 13.;
                ui.label(
                    RichText::new(tr("软件更新", "Software updates")).font(ui::title_font(19.)),
                );
                ui.label(format!("LumaWall  {}", env!("CARGO_PKG_VERSION")));
                ui.checkbox(
                    &mut self.opts.auto_updates,
                    tr(
                        "启动时自动检查更新，每天最多一次",
                        "Check at startup, at most once a day",
                    ),
                );
                ui.label(
                    RichText::new(tr(
                        "仅向 GitHub 查询版本，下载和安装需手动确认。",
                        "Checks GitHub for releases. You choose when to download and install.",
                    ))
                    .color(t.muted())
                    .size(13.),
                );
                ui.separator();
                if state.request.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(if state.downloading {
                            tr("正在下载并校验…", "Downloading and verifying…")
                        } else {
                            tr("正在检查…", "Checking…")
                        });
                    });
                } else if let Some(err) = &state.error {
                    ui.label(tr(
                        "更新检查或下载失败",
                        "Could not check or download updates",
                    ))
                    .on_hover_text(err);
                } else if let Some(rel) = &state.result {
                    if state.newer() {
                        ui.colored_label(
                            t.accent(),
                            fmt_tr!("发现新版本  {}", "New version  {}", rel.tag_name),
                        );
                        if let Some(a) = asset(rel, i18n::english()).cloned() {
                            if let Some(path) = &state.file {
                                ui.label(tr("SHA-256 校验通过", "SHA-256 verified"));
                                let label = if cfg!(windows) {
                                    tr("退出映廊并安装", "Quit and install")
                                } else {
                                    tr("显示下载文件", "Show download")
                                };
                                if ui::primary(ui, label).clicked() {
                                    if !fs::read(path).is_ok_and(|bytes| verify(&bytes, &a)) {
                                        state.error = Some("SHA-256".into());
                                    } else if cfg!(windows) {
                                        match std::process::Command::new("msiexec.exe")
                                            .arg("/i")
                                            .arg(path)
                                            .spawn()
                                        {
                                            Ok(_) => ctx.send_viewport_cmd(ViewportCommand::Close),
                                            Err(e) => state.error = Some(e.to_string()),
                                        }
                                    } else if let Err(e) = system::reveal(path) {
                                        state.error = Some(e.to_string());
                                    }
                                }
                            } else if ui::primary(ui, tr("下载新版", "Download update")).clicked()
                            {
                                state.run(Some((rel.tag_name.clone(), a)));
                            }
                        }
                    } else {
                        ui.colored_label(t.accent(), tr("当前已是最新版本", "You are up to date"));
                    }
                }
                ui.horizontal(|ui| {
                    ui.hyperlink_to(tr("GitHub 发布页", "GitHub releases"), RELEASES);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(tr("关闭", "Close")).clicked() {
                            close = true;
                        }
                        if ui
                            .add_enabled(
                                state.request.is_none(),
                                Button::new(tr("检查更新", "Check now")),
                            )
                            .clicked()
                        {
                            state.run(None);
                        }
                    });
                });
            });
        if close || modal.should_close() {
            self.opts.save();
            self.dialog = None;
        }
    }
}
#[test]
fn release_versions_and_digests() {
    assert!(version("v1.10.0") > version("1.9.9"));
    for s in ["v1.0", "../bad", "1.2.3-beta", "v1.2.3/../file", "vv1.0.0"] {
        assert!(version(s).is_none());
    }
    let a = Asset {
        name: String::new(),
        size: 3,
        digest: Some(format!("sha256:{:x}", Sha256::digest(b"abc"))),
    };
    assert!(verify(b"abc", &a));
    assert!(!verify(b"abd", &a));
}
#[test]
#[ignore = "live GitHub release metadata, manual check only"]
fn read_published_version() {
    let rel = latest().unwrap();
    println!("GitHub {}", rel.tag_name);
    assert!(asset(&rel, false).is_some());
}
