use crate::catalog;
use crate::i18n::tr;
use std::{io, path::PathBuf};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE},
};

const APP: &str = r"Software\LumaWall";
const CAPS: &str = r"Software\LumaWall\Capabilities";
const OPEN: &str = r"Software\Classes\LumaWall.Image\shell\open\command";
const PROGID: &str = "LumaWall.Image";
const COMMON: &[&str] = &[
    "jpg", "jpeg", "jfif", "png", "gif", "webp", "bmp", "tif", "tiff", "ico",
];

#[derive(Default)]
pub struct Selection {
    pub extensions: std::collections::HashSet<String>,
    pub defaults: bool,
}
impl Selection {
    pub fn read() -> Self {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let reviewed = root
            .open_subkey(APP)
            .and_then(|k| k.get_value::<u32, _>("Reviewed"))
            .is_ok();
        let formats = root
            .open_subkey(CAPS)
            .and_then(|k| k.open_subkey("FileAssociations"))
            .ok();
        let extensions = catalog::FORMATS
            .iter()
            .filter(|&&e| {
                if !reviewed {
                    return COMMON.contains(&e);
                }
                formats
                    .as_ref()
                    .and_then(|k| k.get_value::<String, _>(format!(".{e}")).ok())
                    .as_deref()
                    == Some(PROGID)
            })
            .map(|e| e.to_string())
            .collect();
        Self {
            extensions,
            defaults: false,
        }
    }
    pub fn apply(&self) -> io::Result<()> {
        if self.extensions.is_empty() && self.defaults {
            return Err(io::Error::other(tr(
                "请先勾选至少一种图片格式。",
                "Select at least one file type.",
            )));
        }
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let exe = installed(&root).unwrap_or(std::env::current_exe()?);
        register(&root, &exe, self)?;
        notify_shell();
        if self.defaults {
            open::that_detached("ms-settings:defaultapps?registeredAppUser=LumaWall")?;
        }
        Ok(())
    }
}
fn installed(root: &RegKey) -> Option<PathBuf> {
    let dir = root
        .open_subkey(APP)
        .ok()?
        .get_value::<String, _>("InstallPath")
        .ok()?;
    let file = PathBuf::from(dir).join("LumaWall.exe");
    file.is_file().then_some(file)
}

pub fn pending() -> bool {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let Some(file) = installed(&root) else {
        return false;
    };
    if file.canonicalize().ok() != std::env::current_exe().and_then(|p| p.canonicalize()).ok() {
        return false;
    }
    let Ok(key) = root.open_subkey(APP) else {
        return false;
    };
    key.get_value::<u32, _>("PromptOnLaunch").unwrap_or(0) == 1
        && key.get_value::<u32, _>("Reviewed").is_err()
}

pub fn skip() {
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(APP, KEY_WRITE) {
        let _ = key.delete_value("PromptOnLaunch");
    }
}
fn notify_shell() {
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    // An association notification takes no pointers.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

fn open_with(ext: &str) -> String {
    format!(r"Software\Classes\.{ext}\OpenWithProgids")
}
fn remove_value(key: &RegKey, name: &str) -> io::Result<()> {
    match key.delete_value(name) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
fn unlist(root: &RegKey, ext: &str) -> io::Result<()> {
    match root.open_subkey_with_flags(open_with(ext), KEY_READ | KEY_WRITE) {
        Ok(k) => remove_value(&k, PROGID),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn register(root: &RegKey, exe: &std::path::Path, choices: &Selection) -> io::Result<()> {
    // Never write a file type's default value or Windows' UserChoice.
    let (cmd, _) = root.create_subkey(OPEN)?;
    cmd.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;
    let (caps, _) = root.create_subkey(CAPS)?;
    caps.set_value("ApplicationName", &tr("映廊 LumaWall", "LumaWall"))?;
    caps.set_value(
        "ApplicationDescription",
        &tr("图片浏览与照片墙", "Photo viewer and gallery"),
    )?;
    caps.set_value("ApplicationIcon", &format!("{},0", exe.display()))?;
    let (formats, _) = caps.create_subkey("FileAssociations")?;
    for &ext in catalog::FORMATS {
        let name = format!(".{ext}");
        if choices.extensions.contains(ext) {
            formats.set_value(&name, &PROGID)?;
            root.create_subkey(open_with(ext))?
                .0
                .set_value(PROGID, &"")?;
        } else {
            remove_value(&formats, &name)?;
            unlist(root, ext)?;
        }
    }
    let (apps, _) = root.create_subkey(r"Software\RegisteredApplications")?;
    if choices.extensions.is_empty() {
        remove_value(&apps, "LumaWall")?;
    } else {
        apps.set_value("LumaWall", &CAPS)?;
    }
    root.create_subkey(APP)?.0.set_value("Reviewed", &1u32)?;
    Ok(())
}

pub fn uninstall() {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    if installed(&root).and_then(|p| p.canonicalize().ok())
        != std::env::current_exe().and_then(|p| p.canonicalize()).ok()
    {
        return;
    }
    for &ext in catalog::FORMATS {
        let _ = unlist(&root, ext);
    }
    if let Ok(k) =
        root.open_subkey_with_flags(r"Software\RegisteredApplications", KEY_READ | KEY_WRITE)
    {
        if k.get_value::<String, _>("LumaWall").ok().as_deref() == Some(CAPS) {
            let _ = remove_value(&k, "LumaWall");
        }
    }
    let _ = root.delete_subkey_all(CAPS);
    if let Ok(k) = root.open_subkey_with_flags(APP, KEY_WRITE) {
        let _ = k.delete_value("Reviewed");
    }
    notify_shell();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_types_only() {
        let current = RegKey::predef(HKEY_CURRENT_USER);
        let test = format!(r"Software\LumaWallTests-{}", std::process::id());
        let (root, _) = current.create_subkey(&test).unwrap();
        let exe = PathBuf::from(r"C:\Program Files\映廊\LumaWall.exe");
        let mut selections = Selection {
            extensions: ["jpg".into(), "png".into()].into(),
            defaults: false,
        };
        let original = root.create_subkey(open_with("jpg")).unwrap().0;
        original.set_value("Another.Image", &"").unwrap();
        register(&root, &exe, &selections).unwrap();
        assert_eq!(
            root.open_subkey(OPEN)
                .unwrap()
                .get_value::<String, _>("")
                .unwrap(),
            r#""C:\Program Files\映廊\LumaWall.exe" "%1""#
        );
        let formats = root
            .open_subkey(CAPS)
            .unwrap()
            .open_subkey("FileAssociations")
            .unwrap();
        assert_eq!(formats.enum_values().count(), 2);
        selections.extensions.remove("jpg");
        register(&root, &exe, &selections).unwrap();
        assert!(original.get_value::<String, _>(PROGID).is_err());
        assert!(original.get_value::<String, _>("Another.Image").is_ok());
        assert_eq!(formats.enum_values().count(), 1);
        selections.extensions.clear();
        register(&root, &exe, &selections).unwrap();
        assert_eq!(formats.enum_values().count(), 0);
        current.delete_subkey_all(test).unwrap();
    }
}
