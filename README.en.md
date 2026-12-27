# LumaWall

**English** · [简体中文](README.md) · [Download](https://github.com/WnagYo/LumaWall/releases/latest) · [Builds](https://github.com/WnagYo/LumaWall/actions)

LumaWall is a local photo viewer for Windows, macOS and Linux, built with Rust and egui. Browse a folder as a masonry gallery, see where and when each photo was taken, and play GIF, animated WebP and APNG files.

![LumaWall in English with sample illustrations and dates](docs/english.png)

On wider windows, use the sidebar for favorites, batch tools, slideshows and settings. Click the sidebar icon to collapse it. LumaWall remembers this choice. Narrow windows and Edge mode hide the sidebar automatically. Select **Appearance** or click the sun icon to change themes.

The [viewer](https://github.com/WnagYo/LumaWall/blob/main/docs/immersive.png) hides both toolbars by default, including in full screen. Move to the [top edge](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-top.png) to browse photos or the [bottom edge](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-bottom.png) to zoom, rotate or change wheel behavior. The image stays in place as the controls fade in and out. Turn off [Settings → Viewer → Auto-hide toolbars](https://github.com/WnagYo/LumaWall/blob/main/docs/viewer-settings-en.png) to keep both bars visible. The [context menu](https://github.com/WnagYo/LumaWall/blob/main/docs/menu.png) groups editing, printing and file actions.

## Timeline and favorites

![Gallery grouped by month with illustrative dates](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/timeline-en.png)

- Click **Timeline** to group by month or choose **By year** from the sort menu. Jump using the dates on the right. Missing capture dates use modification times. Toggle Timeline again for the continuous wall.
- **Favorites** gathers stars across folders. Missing or offline paths are skipped. Choose **Gallery** to return. In **Select** mode, drag a rectangle to select photos. Hold Ctrl to add to the selection.
- **Recent folders** stores up to 12 folders and their positions. Opening a file directly takes priority. Clear history in this menu or disable **Remember position** in Gallery settings. Favorites and history are stored locally in `library.json`.
- Gallery settings control automatic refresh. The app checks every four seconds, or every twelve seconds for recursive folders or over 5,000 images. Press F5 to rescan immediately.
- [Gallery style](https://github.com/WnagYo/LumaWall/blob/main/docs/cards-settings-en.png) adjusts gaps, corner radius and caption size. Disable customization to restore theme defaults.

## Display and performance

In [Settings → Display](https://github.com/WnagYo/LumaWall/blob/main/docs/display-settings-en.png), choose Fit window, Shrink only, Actual size or Fit width. Fit width starts tall images at the top. Double-click toggles full screen by default, or switch to 100% / fit. Smooth pointer-centered zoom and cursor hiding after two seconds of full-screen inactivity are optional.

Paging prioritizes nearby photos in the direction of travel and discards stale queued requests. LumaWall caches thumbnails locally under `thumbs-v1` in its app data directory, keyed by path, size and modification time. The cache is periodically trimmed to about 512 MB. Previews may outlive deleted originals. Disable caching and use **Clear cache** to remove them.

## Get started

- **Windows x64** — Download the MSI ending in `-en.msi` for an English setup wizard, or the other MSI for Simplified Chinese. Both install the same bilingual app for the current user. The ZIP is portable. The Windows packages are unsigned.
- **macOS on Apple silicon** — Extract the archive and open LumaWall.app, or run `./lumawall`. The app is not notarized.
- **Linux x64** — Extract the archive and run `./lumawall`. Install a desktop file chooser portal and a CJK font such as Noto Sans CJK for Chinese text.

Select **Settings → General → Language** to switch between System, 简体中文 and English [without restarting](https://github.com/WnagYo/LumaWall/blob/main/docs/settings-en.png). System uses Simplified Chinese for Chinese locales and English elsewhere. The viewer remembers your choice.

On Windows, the [file association dialog](https://github.com/WnagYo/LumaWall/blob/main/docs/formats-en.png) offers ten common extensions by default. Select individual types, all, or none. Check **Set as default photo viewer** to open Windows Settings and confirm your defaults. Clearing a checkbox leaves your existing Windows default unchanged. Revisit the choices under **Settings → File types**.

[General settings](https://github.com/WnagYo/LumaWall/blob/main/docs/settings-en.png) · [Gallery settings](https://github.com/WnagYo/LumaWall/blob/main/docs/wall-settings-en.png)

## Browse photos

Open or drop a photo or folder. The gallery respects each photo’s orientation and aspect ratio. Wide photos span two columns when space allows. Portrait and square photos use one. Click the sun icon for **Paper** (captions below), **Darkroom** (captions over the image) or **Edge** (captions on hover).

| Action | Control |
| --- | --- |
| Resize gallery thumbnails | Ctrl + wheel or the bottom slider |
| Open a photo and return to the gallery | Click a thumbnail, then press Esc to return |
| Browse the current folder | Left and right arrows or choose **Wheel → Previous / next photo** |
| Zoom and pan | Ctrl + wheel and drag. Click the percentage for actual size |
| Full screen | Double-click or F11 |
| Pause or resume an animation | Use **Pause** or **Resume** on the bottom toolbar |
| Start or stop a slideshow | Space |
| View information or rescan | I or F5 |
| Select multiple photos | Ctrl + click, Shift + click for a range, Ctrl + A for all |

Search by filename, date or place. Favorites include photos from all folders. LumaWall reads EXIF locally and estimates the nearest town or city within about 50 km using GeoNames. Outside that range it shows coordinates. Missing GPS is labeled **Unknown location**. Missing capture dates fall back to the modification time. Dates and locations in the sample gallery are illustrative.

## Image support

- **Animated** — GIF, animated WebP and APNG (`.png` or `.apng`) play automatically in the viewer. Toggle **Autoplay animations** under **Settings → Viewer**. The gallery uses still thumbnails. Playback streams frames in the background. Canvases above 16 megapixels and unsupported variants such as 16-bit APNG fall back to a still preview when possible.
- **Still** — JPG, JPEG, JFIF, PNG, GIF, WebP, BMP, TIF, TIFF, ICO, TGA, QOI, PNM, PPM, PBM, PGM and PAM. Multi-page TIFF files show the first page. Still images are limited to 120 megapixels and 100,000 pixels per side. The viewer scales large previews to the GPU limit or 8192 pixels, whichever is smaller.
- **Editing** — Right-click to crop, resize, adjust colors, rename, copy, print or move a file to the trash. Windows also supports setting wallpaper. Other platforms use CUPS for printing. Batch tools export copies for conversion, renaming, watermarking, text and EXIF rotation. Single-file rename changes the original filename.
- **Export** — Re-encoding creates a still image from the original file’s default image or first frame, without EXIF or animation. Export supports PNG, JPEG, WebP, BMP, TIFF and GIF. Batch renaming copies the original file intact.

Photos, locations, preferences and favorites stay on your device. Preferences are stored in the LumaWall directory under your local application data folder.

## Build

Install stable Rust and the platform linker. See the [build workflow](https://github.com/WnagYo/LumaWall/blob/main/.github/workflows/build.yml) for Linux packages. Windows requires MSVC and the Windows SDK.

```sh
cargo test --release --locked
cargo run --release --locked
cargo build --release --locked
```

The executable accepts a file or directory as its first argument. After building on Windows, run `./tools/installer.ps1 -WixBin <WiX-3.14.1-directory> -English` for the English MSI. Omit `-English` for the Chinese wizard. Installers are written to `dist`.

LumaWall is [MIT licensed](LICENSE). See [credits](NOTICE.md) for the sample artwork and GeoNames data, and [third-party notices](THIRD-PARTY.html) for dependencies.
