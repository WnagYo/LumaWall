use crate::photo::{self, Res};
use std::{path::Path, process::Command};
pub fn reveal(p: &Path) -> Res<()> {
    #[cfg(windows)]
    let result = Command::new("explorer.exe")
        .arg(format!("/select,{}", p.display()))
        .spawn()
        .map(|_| ());
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg("-R").arg(p).spawn().map(|_| ());
    #[cfg(not(any(windows, target_os = "macos")))]
    let result = open::that_detached(p.parent().unwrap_or(p));
    result.map_err(|e| e.to_string())
}
pub fn other(p: &Path) -> Res<()> {
    #[cfg(windows)]
    let result = Command::new("rundll32.exe")
        .args(["shell32.dll,OpenAs_RunDLL"])
        .arg(p)
        .spawn()
        .map(|_| ());
    #[cfg(target_os = "macos")]
    let result = Command::new("open")
        .args(["-a", "Preview"])
        .arg(p)
        .spawn()
        .map(|_| ());
    #[cfg(not(any(windows, target_os = "macos")))]
    let result = Command::new("gio")
        .args(["open"])
        .arg(p)
        .spawn()
        .map(|_| ());
    result.map_err(|e| e.to_string())
}
#[cfg(windows)]
pub fn register() -> Res<()> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    fn write() -> std::io::Result<()> {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let exe = std::env::current_exe()?;
        let (cmd, _) = root.create_subkey(r"Software\Classes\LumaWall.Image\shell\open\command")?;
        cmd.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;
        let (caps, _) = root.create_subkey(r"Software\LumaWall\Capabilities")?;
        caps.set_value("ApplicationName", &"映廊 LumaWall")?;
        caps.set_value("ApplicationDescription", &"图片浏览与照片墙")?;
        let (formats, _) = caps.create_subkey("FileAssociations")?;
        for ext in crate::catalog::FORMATS {
            formats.set_value(format!(".{ext}"), &"LumaWall.Image")?;
        }
        root.create_subkey(r"Software\RegisteredApplications")?
            .0
            .set_value("LumaWall", &r"Software\LumaWall\Capabilities")?;
        open::that_detached("ms-settings:defaultapps?registeredAppUser=LumaWall")
    }
    write().map_err(|e| e.to_string())
}
#[cfg(windows)]
pub fn wallpaper(p: &Path) -> Res<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let dest = crate::catalog::home().join("wallpaper.bmp");
    photo::read(p)?.save(&dest).map_err(|e| e.to_string())?;
    let mut wide: Vec<_> = dest.as_os_str().encode_wide().chain([0]).collect();
    // The system reads the nul-terminated filename synchronously.
    if unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_mut_ptr().cast(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

#[cfg(windows)]
pub fn print(path: &Path, scale: f32, turn: usize) -> Res<()> {
    use windows_sys::Win32::{
        Foundation::GlobalFree, Graphics::Gdi::*, Storage::Xps::*, UI::Controls::Dialogs::*,
    };
    let mut im = photo::read(path)?;
    if turn % 2 == 1 {
        im = im.rotate90();
    }
    let mut data = im.to_rgba8();
    for p in data.pixels_mut() {
        p.0.swap(0, 2);
        let alpha = p[3] as u16;
        for c in &mut p.0[0..3] {
            *c = ((*c as u16 * alpha + 255 * (255 - alpha)) / 255) as u8;
        }
    }
    let (w, h) = (data.width() as i32, data.height() as i32);
    // PrintDlg allocates the handles. Release each once after drawing one top-down BGRA page.
    unsafe {
        let mut dialog: PRINTDLGW = std::mem::zeroed();
        dialog.lStructSize = std::mem::size_of_val(&dialog) as _;
        dialog.Flags = PD_RETURNDC
            | PD_NOPAGENUMS
            | PD_NOSELECTION
            | PD_USEDEVMODECOPIESANDCOLLATE
            | PD_HIDEPRINTTOFILE;
        dialog.nCopies = 1;
        let ok = PrintDlgW(&mut dialog);
        if !dialog.hDevNames.is_null() {
            GlobalFree(dialog.hDevNames);
        }
        if !dialog.hDevMode.is_null() {
            GlobalFree(dialog.hDevMode);
        }
        if ok == 0 {
            return if CommDlgExtendedError() == 0 {
                Ok(())
            } else {
                Err("无法打开打印机".into())
            };
        }
        let dc = dialog.hDC;
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as _;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut doc: DOCINFOW = std::mem::zeroed();
        doc.cbSize = std::mem::size_of_val(&doc) as _;
        doc.lpszDocName = windows_sys::w!("LumaWall");
        let (pw, ph) = (
            GetDeviceCaps(dc, HORZRES as i32),
            GetDeviceCaps(dc, VERTRES as i32),
        );
        let ratio = (pw as f32 / w as f32).min(ph as f32 / h as f32) * scale;
        let (dw, dh) = ((w as f32 * ratio) as i32, (h as f32 * ratio) as i32);
        let started = StartDocW(dc, &doc) > 0;
        let success = started
            && StartPage(dc) > 0
            && SetStretchBltMode(dc, HALFTONE as i32) > 0
            && StretchDIBits(
                dc,
                (pw - dw) / 2,
                (ph - dh) / 2,
                dw,
                dh,
                0,
                0,
                w,
                h,
                data.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            ) > 0
            && EndPage(dc) > 0
            && EndDoc(dc) > 0;
        if started && !success {
            AbortDoc(dc);
        }
        DeleteDC(dc);
        if !success {
            return Err("打印已取消或打印机不可用".into());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn print(path: &Path, scale: f32, turn: usize) -> Res<()> {
    let status = Command::new("lp")
        .args([
            "-o",
            &format!("scaling={}", (scale * 100.) as u32),
            "-o",
            if turn == 0 {
                "orientation-requested=3"
            } else {
                "orientation-requested=4"
            },
        ])
        .arg(path)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("打印失败，请检查 CUPS 默认打印机".into())
    }
}
