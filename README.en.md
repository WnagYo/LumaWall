# LumaWall

**English** · [简体中文](README.md) · [Download](https://github.com/WnagYo/LumaWall/releases/latest) · [Builds](https://github.com/WnagYo/LumaWall/actions)

LumaWall is a local photo viewer for Windows, macOS and Linux, built with Rust and egui. Browse a folder as a masonry gallery, see where and when each photo was taken, and play GIF, animated WebP and APNG files.

![LumaWall in English with sample illustrations and dates](docs/english.png)

On wider windows, use the sidebar for comparison, batch tools, slideshows and settings. Click the sidebar icon to collapse it. LumaWall remembers this choice. Narrow windows and Edge mode hide the sidebar automatically. Select **Appearance** or click the sun icon to change themes.

The [viewer](https://github.com/WnagYo/LumaWall/blob/main/docs/immersive.png) hides both toolbars by default, including in full screen. Move to the [top edge](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-top.png) to browse photos or the [bottom edge](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-bottom.png) to zoom, rotate or change wheel behavior. The image stays in place as the controls fade in and out. Turn off [Settings → Viewer → Auto-hide toolbars](https://github.com/WnagYo/LumaWall/blob/main/docs/viewer-settings-en.png) to keep both bars visible. The [context menu](https://github.com/WnagYo/LumaWall/blob/main/docs/menu.png) groups editing, printing and file actions.

## Explore photos in 1.10.0

Choose views under [Settings → Features → Explore](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-settings-en.png). **All four are off by default** on both new installs and upgrades. Existing Organize preferences stay in place. Enable any view to open **Explore** from the sidebar, the More menu or **Ctrl+J**. Only enabled views appear. Turning them all off hides Explore and disables the shortcut.

All four views follow the current list. Search or filter first to narrow the results. Open a group of photos and press **Esc** to return to the same view.

| View | What you can do |
| --- | --- |
| [Map](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-map.png) | Scroll to zoom, drag to pan, then open a marker or place. Photos without GPS appear in a separate group. |
| [Calendar](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-cal.png) | Pick a year and month, open a day from its thumbnail or play the month in order. |
| [Yearbook](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-year.png) | Play one highlight per month in chronological order. Favorites and ratings influence the selection when enabled. You can also browse every photo in a month or year. |
| [Statistics](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-stats.png) | Explore camera, lens, focal length, aperture, shutter speed, ISO, time of day, month, place, format and resolution. Click a bar to view the photos. Percentages use only photos with data for that field. |

Dates use EXIF capture time when available. The footer counts photos dated by file modification time. Undated photos are excluded from year, month and day groups. The offline [Natural Earth map](https://www.naturalearthdata.com/downloads/110m-physical-vectors/110m-land/) shows land outlines without street detail. Photos and coordinates stay on your device. Sample dates and locations are illustrative.

## Feature switches and browsing large images in 1.9.0

Open [Settings → Features → Organize](https://github.com/WnagYo/LumaWall/blob/main/docs/features-settings-en.png) to enable Favorites, Albums, Similar photos, or Ratings and labels independently. **All four are off by default**, including on upgrades from 1.8.

Turning a feature off hides its controls and disables its shortcuts and middle-button actions. Existing favorites, albums, ratings and tags remain in the local library. Turn the feature back on to see them. Similar photos still protects favorites, picks and four- or five-star photos. Rotation, basic filters and exact duplicate detection remain available.

- When you open a file directly, LumaWall reads its immediate neighbors first. Early page turns wait for the target to become available. Sorting by date or location requires the folder scan to finish.
- Choose **Settings → Viewer → Mouse wheel → Browse**. Short wheel inputs can start a turn, and closely spaced half ticks combine into one step. Ctrl + wheel zooms. Over the filmstrip, the wheel scrolls thumbnails.
- Enable **Keep zoom and position** in Viewer settings or the bottom wheel menu to carry manual magnification and relative focus across photos where possible. This is off by default. Returning to the gallery resets the view.
- Build with `cargo build --release --locked --features preview`. The preview keeps preferences, caches and library data in a separate `LumaWall-Preview-1.10` folder and defaults to wheel browsing on first launch. File operations still affect the original files.

## Organizing and filtering photos in 1.8.0

Enable the relevant features first, then select photos in the gallery or open one in the viewer. Press `L` to [rate and label](https://github.com/WnagYo/LumaWall/blob/main/docs/rate-en.png), then `S` to narrow down your selection and `A` to add it to an album.

| Default keys | Action |
| --- | --- |
| `1`–`5` / `0` | Set or clear a rating. Favorites are independent of ratings. |
| `6`–`9` | Apply red, yellow, green or blue. Open the rating panel to choose purple, clear a color or save text tags. |
| `P` / `X` / `U` | Pick, reject or clear a flag. Rejecting leaves the file in place. |
| `S` | [Filter](https://github.com/WnagYo/LumaWall/blob/main/docs/filters-en.png) by rating, flag, color, tag, date, place, camera or lens, orientation, long edge, size and format. Search also matches text tags. |
| `A` | [Create albums](https://github.com/WnagYo/LumaWall/blob/main/docs/albums-en.png) across folders. A photo can belong to several albums. Removing an entry or deleting an album leaves the files intact. |
| `R` | Rotate clockwise 90°. LumaWall remembers the orientation locally and leaves the original intact. |
| `M` | [Find similar photos](https://github.com/WnagYo/LumaWall/blob/main/docs/similar-en.png) in the current list. |

- **Similar photos** compares structure, color and aspect ratio locally and suggests a keeper based on resolution and sharpness. Adjust the threshold and compare candidates side by side. Matches can be wrong or incomplete. Nothing is selected by default. This tool protects favorites, picks and photos rated four or five stars. Review paths and confirm before moving selected files to the trash. Each group keeps at least one photo. Use `Ctrl+D` for exact duplicates.
- **Local library** stores ratings, tags, rotation and album membership by path in `library.json`. Clearing caches preserves these records. Moving or renaming files externally can break references.
- **Settings → Shortcuts** lets you customize letter keys and the middle mouse button. Choosing a key already in use swaps the actions.
- **Settings → General → Updates** checks GitHub for releases. Automatic checks at startup are off by default and run at least 24 hours after the previous successful check. Photos and library data stay local. Downloads are checked against the SHA-256 digest provided by GitHub. Confirm to quit and start Windows Installer, or reveal the downloaded archive on macOS and Linux.

## Filmstrip and navigation in 1.7.0

![Viewer with a centered filmstrip](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/filmstrip-en.png)

- Move to the bottom of the viewer. Scroll over thumbnails or use the side arrows, then click a photo to jump to it. Press `F` to pin or auto-hide the strip. Turn it off in [Settings → Viewer tools](https://github.com/WnagYo/LumaWall/blob/main/docs/tools-settings-en.png).
- When a zoomed photo exceeds the window, the [navigator](https://github.com/WnagYo/LumaWall/blob/main/docs/navigator.png) outlines the visible region. Click or drag the miniature to pan.
- Choose a themed, adaptive, checkerboard, white, black or custom background. This affects display only.
- Smart preloading adapts to direction, paging speed and the texture budget. Rapid paging prioritizes previews. RAW thumbnails can use an embedded JPEG without changing full-view or export decoding.

## Compare and organize in 1.6.0

![Compare two photos side by side](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/compare-en.png)

- **Compare** — Ctrl-click two photos and press `C`, or press `C` in the viewer to compare with a neighbor. Zoom and pan are linked relative to each fitted image. Uncheck sync to adjust either side independently. Click a side or press Tab to select it, use the arrow keys to change its photo, double-click or press 0 to reset, and press Esc to return. Animations appear as stills during comparison.
- **[Photo information](https://github.com/WnagYo/LumaWall/blob/main/docs/details-en.png)** — Press `I` to toggle the sidebar. As you browse, it shows the available camera, lens, focal length, aperture, shutter speed, ISO, exposure compensation and location.
- **Find duplicates** — Press `Ctrl+D` to scan the current filtered list. Files are grouped by size and content, then compared byte for byte. Nothing is selected by default. Select copies manually or keep the first in each group. Review paths and confirm to move copies to the trash. The app rechecks the files, skips changes, unreadable files and symlinks, and keeps at least one copy per group.
- In narrow windows find both tools under **More**. Use Command instead of Ctrl on macOS.

## Timeline and favorites

![Gallery grouped by month with illustrative dates](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/timeline-en.png)

- Click **Timeline** to group by month or choose **By year** from the sort menu. Jump using the dates on the right. Missing capture dates use modification times. Toggle Timeline again for the continuous wall.
- **Favorites** gathers stars across folders. Missing or offline paths are skipped. Choose **Gallery** to return. In **Select** mode, drag a rectangle to select photos. Hold Ctrl to add to the selection.
- **Recent folders** stores up to 12 folders and their positions. Opening a file directly takes priority. Clear history in this menu or disable **Remember position** in Gallery settings. Favorites and history are stored locally in `library.json`.
- Gallery settings control automatic refresh. The app checks every four seconds, or every twelve seconds for recursive folders or over 5,000 images. Press F5 to rescan immediately.
- [Gallery style](https://github.com/WnagYo/LumaWall/blob/main/docs/cards-settings-en.png) adjusts gaps, corner radius and caption size. Disable customization to restore theme defaults.

## Display and performance

In [Settings → Display](https://github.com/WnagYo/LumaWall/blob/main/docs/display-settings-en.png), choose Fit window, Shrink only, Actual size or Fit width. Fit width starts tall images at the top. Double-click toggles full screen by default, or switch to 100% / fit. Smooth pointer-centered zoom and cursor hiding after two seconds of full-screen inactivity are optional.

[Settings → Storage](https://github.com/WnagYo/LumaWall/blob/main/docs/storage-settings-en.png) shows usage and lets you change budgets and clear each cache independently.

- The texture budget defaults to 256 MB. Active photos can temporarily exceed it. Decode buffers and other process memory are separate. The thumbnail directory `thumbs-v1` is trimmed periodically, with a default limit of 512 MB.
- The local SQLite index is enabled by default. `catalog-v1.sqlite` stores paths, sizes, modification times, dimensions and available EXIF data including locations. On reopening a folder, unchanged metadata is reused. F5 forces a rescan. Browsing still works if the database is unavailable.
- Caches can outlive deleted originals and cleared recent history. To stop caching, disable thumbnails in Display and the local index in Storage, then clear both in Storage. Originals, favorites and preferences are preserved.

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
- **New still formats** — HEIC, HEIF and AVIF display a still image. SVG files up to 16 MiB render at document size without external file access. HEIF-family and RAW files are limited to 512 MiB.
- **Camera RAW** — DNG, ARW, NEF, CR2, CR3, RAF, ORF and RW2 support depends on the camera and compression. Sensor decoding is limited to 80 megapixels. When it fails, LumaWall tries the embedded JPEG. The information sidebar identifies this fallback. Edits and exports then use the preview’s resolution and quality.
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
