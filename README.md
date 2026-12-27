# 映廊 LumaWall

**简体中文** · [English](README.en.md)

用 Rust 和 egui 构建的本地图片浏览器。打开文件夹，照片按各自的宽高比排列，显示地点和拍摄时间。默认双击大图进入全屏。

[下载桌面版](https://github.com/WnagYo/LumaWall/releases/latest) · [查看构建](https://github.com/WnagYo/LumaWall/actions)

![映廊照片墙，使用示例插画和演示时间](gallery.png)

宽窗口下，侧栏提供照片墙、双图对比、批量处理和设置等入口。点击左上角的侧栏按钮可[收起侧栏](https://github.com/WnagYo/LumaWall/blob/main/docs/compact.png)，映廊会记住你的选择。窄窗口和「无界」主题自动隐藏侧栏。在侧栏选择「外观」或点击工具栏的太阳图标切换主题。

[深色单图浏览](https://github.com/WnagYo/LumaWall/blob/main/docs/viewer-dark.png) · [右键菜单](https://github.com/WnagYo/LumaWall/blob/main/docs/menu.png) · [文件关联](https://github.com/WnagYo/LumaWall/blob/main/docs/formats-dark.png)

| 照片墙 | 地点和时间 |
| --- | --- |
| [留白](https://github.com/WnagYo/LumaWall/blob/main/docs/paper.png)（默认） | 暖白背景，文字排在照片下方，保留完整画面。 |
| [暗房](https://github.com/WnagYo/LumaWall/blob/main/docs/dark.png) | 深灰背景，文字叠在照片底部的渐变上。 |
| [无界](https://github.com/WnagYo/LumaWall/blob/main/docs/edge.png) | 照片间距缩至 3 像素，悬停时显示文字。 |

单图浏览和全屏默认[隐藏工具栏](https://github.com/WnagYo/LumaWall/blob/main/docs/immersive.png)。移到[顶部](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-top.png)可返回照片墙、翻页和打开设置，移到[底部](https://github.com/WnagYo/LumaWall/blob/main/docs/toolbar-bottom.png)可缩放、旋转或设置滚轮操作。工具栏浮在图片上方，移开后淡出。关闭「设置 → 看图与播放 → 自动隐藏工具栏」即可让两栏常驻。

下载源码后，可在浏览器中打开 `docs/preview.html`，用左右方向键对比三种外观、单图窗口和格式关联界面。

## 1.10.0 · 探索照片

在[设置 → 功能开关 → 探索照片](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-settings.png)中选择需要的视图。**四项均默认关闭**，升级会保留原有的照片管理设置。开启任意一项后，可从侧栏、「更多 → 探索」或 **Ctrl+J** 进入。仅显示已开启的视图，全部关闭时隐藏入口并停用快捷键。

四个视图都使用当前照片列表，先搜索或筛选就能缩小范围。点开一组照片后，按 **Esc** 返回刚才的视图。

| 视图 | 可以做什么 |
| --- | --- |
| [地图相册](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-map.png) | 滚轮缩放、拖动地图，点照片标记或地点列表看原图。没有 GPS 的照片单独列出。 |
| [日历视图](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-cal.png) | 选择年份与月份，从日期缩略图查看当天照片，或按时间播放整月。 |
| [年度回忆](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-year.png) | 从每个有照片的月份选一张代表作，按月播放。开启收藏或评分后，选图会考虑这些偏好。也可查看某个月或全年全部照片。 |
| [摄影统计](https://github.com/WnagYo/LumaWall/blob/main/docs/explore-stats.png) | 按相机、镜头、焦距、光圈、快门、ISO、时段、月份、地点、格式和分辨率查看分布。点统计条查看对应照片。百分比只计算有该项数据的照片。 |

时间优先取自 EXIF，缺失时使用文件修改时间并标注数量。没有可用日期的照片不参与按年、月、日分组。地图使用 [Natural Earth 离线世界轮廓](https://www.naturalearthdata.com/downloads/110m-physical-vectors/110m-land/)，不提供街道详情，不上传照片或坐标。示例画廊的日期和位置仅供演示。

## 1.9.0 功能开关与大图翻页

在[设置 → 功能开关 → 照片管理](https://github.com/WnagYo/LumaWall/blob/main/docs/features-settings.png)中，可分别开启「我的收藏」「我的相册」「相似图片」「评分与标记」。**四项默认关闭**，从 1.8 升级时也一样。[全部开启后的照片墙](https://github.com/WnagYo/LumaWall/blob/main/docs/enabled.png)会显示相应入口。

关闭某项会隐藏对应的侧栏、工具栏和菜单入口，停用相关快捷键及鼠标中键操作。已有收藏、相册、评分与标签保留在本机，重新开启即可查看。相似图片工具仍会保护之前的收藏、精选及四至五星照片。旋转、常规筛选和查找完全重复的图片可独立使用。

- 从文件管理器直接打开照片时，映廊会优先读取前后相邻的文件。目录尚未读完时，翻页操作会暂存，等目标可用后执行。按时间或地点排序时，需要读完目录才能确定顺序。
- 在「设置 → 看图与播放」选择「切换图片」。单图浏览可响应短滚轮信号，连续半格信号会合并。按住 Ctrl 滚动可缩放。鼠标在胶片栏上时，滚轮只滚动胶片栏。
- 可在「看图与播放」或单图底部的滚轮菜单启用「翻页保留缩放和位置」。手动缩放后翻页，尽量保持倍率和画面中心的相对位置。默认关闭，返回照片墙后重置。
- 用 `cargo build --release --locked --features preview` 构建独立预览版。预览版在 `LumaWall-Preview-1.10` 中保存自己的偏好、缓存和资料库，首次启动默认滚轮翻页。预览版仍可操作原始文件。

## 1.8.0 照片整理与智能筛选

开启相应功能后，在照片墙多选，或打开一张照片，按 `L` 进入[评分与标记](https://github.com/WnagYo/LumaWall/blob/main/docs/rate.png)。可以先挑出想保留的照片，再按 `S` 筛选并加入相册。

| 默认按键 | 操作 |
| --- | --- |
| `1`–`5` / `0` | 评星 / 清除评分。收藏与评分相互独立。 |
| `6`–`9` | 红、黄、绿、蓝标签。紫色、清除颜色和文字标签可在评分面板设置。 |
| `P` / `X` / `U` | 精选 / 标记待删除 / 清除标记。按 X 后文件仍在原处。 |
| `S` | [智能筛选](https://github.com/WnagYo/LumaWall/blob/main/docs/filters.png)可组合评分、标记、颜色、文字标签、日期、地点、相机或镜头、方向、长边像素、文件大小与格式。搜索框也支持文字标签。 |
| `A` | [我的相册](https://github.com/WnagYo/LumaWall/blob/main/docs/albums.png)支持跨文件夹收录，同一张照片可加入多个相册。移出相册或删除相册会保留原文件。 |
| `R` | 顺时针旋转 90°。在本机记住方向，原图保持不变。 |
| `M` | 在当前列表中[查找相似图片](https://github.com/WnagYo/LumaWall/blob/main/docs/similar.png)。 |

- **相似图片** 在本机比较画面结构、颜色和宽高比，结合清晰度和分辨率建议保留项。相似度阈值可调，结果可能误判或漏掉照片。可与组内首张并排对比。默认不勾选，收藏、精选和四至五星的图片在此工具中受保护。核对路径并确认后，才会把所选文件移到回收站。每组至少保留一张。查找完全相同的文件请用 `Ctrl+D`。
- **本机资料库** 将评分、标签、旋转方向和相册按文件路径记录在 `library.json`。清理缓存不影响这些记录。在外部移动或改名后，原路径的记录可能失效。
- **自定义操作** 在「设置 → 快捷键」[调整字母快捷键与鼠标中键](https://github.com/WnagYo/LumaWall/blob/main/docs/bindings.png)。已占用的按键会互换。
- **检查更新** 在「设置 → 通用设置 → 检查更新」手动查询 GitHub，也可开启启动时自动检查，默认关闭。距上次成功检查满 24 小时后才会自动查询。检查时不上传照片或资料库。下载后核对 GitHub 提供的 SHA-256，Windows 可确认退出并启动安装向导，macOS 和 Linux 可打开下载位置。

## 1.7.0 胶片栏与大图导航

![胶片栏中当前图片居中高亮](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/filmstrip.png)

- 在单图窗口移到屏幕底部，滚轮或两侧箭头横向浏览缩略图，单击即可跳转。按 `F` 在自动隐藏与[常驻](https://github.com/WnagYo/LumaWall/blob/main/docs/pinned-strip.png)之间切换。可在[设置 → 单图工具](https://github.com/WnagYo/LumaWall/blob/main/docs/tools-settings.png)关闭胶片栏。
- 放大至图片超出窗口时，右下角的[大图导航器](https://github.com/WnagYo/LumaWall/blob/main/docs/navigator.png)用白框标出可见范围。点击或拖动小图可快速定位。
- 背景默认跟随主题。可选从照片取色、棋盘格、白色、黑色或自定义颜色。棋盘格便于检查透明区域，背景设置仅影响显示。
- 智能预加载根据翻页方向、速度和纹理预算调整预读数量。连续快速翻页时优先展示预览，停下后加载清晰图。RAW 缩略图可使用内嵌 JPEG，完整查看和导出沿用原有解码流程。

## 1.6.0 双图对比与照片整理

![双图对比，选择一侧后可以切换图片](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/compare.png)

- **双图对比**　在照片墙按住 Ctrl 选择两张图片，按 `C`。单图浏览时按 `C` 可与相邻图片对比。默认按适应窗口的比例同步缩放和拖动，取消勾选后可分别调整。单击一侧或按 Tab 选择，方向键换图，双击或按 0 复位，Esc 返回。动图在对比时显示静帧。
- **[图片信息侧栏](https://github.com/WnagYo/LumaWall/blob/main/docs/details.png)**　按 `I` 展开或收起。翻页时侧栏同步更新，按照片记录显示相机、镜头、焦距、光圈、快门、ISO、曝光补偿和位置。
- **[查找重复图片](https://github.com/WnagYo/LumaWall/blob/main/docs/duplicates.png)**　按 `Ctrl+D` 扫描当前列表，包含当前筛选条件。按大小和文件内容分组，再逐字节核对。默认不勾选文件，可手动选择或每组保留首张。检查路径并确认后，映廊重新核对文件，再将选中项移到回收站。每组至少留一份，跳过已更改、无法读取的文件及符号链接。
- 小窗口下可在「更多」中打开双图对比和查重。macOS 使用 Command 代替 Ctrl。

## 设置预览

[通用设置（浅色）](https://github.com/WnagYo/LumaWall/blob/main/docs/settings.png) · [通用设置（深色）](https://github.com/WnagYo/LumaWall/blob/main/docs/settings-dark.png) · [照片墙](https://github.com/WnagYo/LumaWall/blob/main/docs/wall-settings.png) · [看图与播放](https://github.com/WnagYo/LumaWall/blob/main/docs/viewer-settings.png) · [文件关联](https://github.com/WnagYo/LumaWall/blob/main/docs/formats.png)

## 时间轴与收藏

![按月分组的照片墙，示例日期用于展示](https://raw.githubusercontent.com/WnagYo/LumaWall/main/docs/timeline.png)

- 点击底部「时间轴」按月查看，或在排序菜单里选择「按年分组」。点击右侧日期即可跳转，缺少拍摄时间时采用修改时间。再次点击「时间轴」返回连续照片墙。
- 「我的收藏」汇总各文件夹的星标，离线或移动的文件暂不显示。点击「照片墙」回到原文件夹。进入「多选」可拖框选择，按 Ctrl 可追加。
- 「最近打开」记录最多 12 个文件夹及其浏览位置，直接打开文件时优先显示指定图片。可以从最近打开菜单清空记录，在「设置 → 照片墙」关闭位置记录。收藏和历史保存在应用数据目录的 `library.json`。
- 「设置 → 照片墙」可关闭自动刷新。默认约每 4 秒检查变化，包含子目录或超过 5000 张时约每 12 秒检查。F5 可主动重新扫描。
- 在[照片墙样式](https://github.com/WnagYo/LumaWall/blob/main/docs/cards-settings.png)中调整间距、圆角和地点字号，关闭自定义即可使用主题样式。

## 显示与性能

[设置 → 显示与性能](https://github.com/WnagYo/LumaWall/blob/main/docs/display-settings.png) 可选适应窗口、小图不放大、原始大小、适应宽度。长图选择适应宽度时从顶部开始看。默认双击切换全屏，也可改为 100% 与适应窗口切换。支持以鼠标为中心平滑缩放，全屏静止两秒后隐藏鼠标。

[设置 → 缓存管理](https://github.com/WnagYo/LumaWall/blob/main/docs/storage-settings.png)可查看占用、调整容量，分别清理缩略图和照片索引。

- 纹理缓存预算默认 256 MB。正在展示的图片可临时超出预算，解码缓冲和其他进程内存单独计算。缩略图保存在 `thumbs-v1`，定期按所选容量清理，默认 512 MB。
- 本地 SQLite 索引默认开启。`catalog-v1.sqlite` 保存文件路径、大小、修改时间、分辨率及可用的 EXIF 信息，包括拍摄地点。再次打开文件夹时检查文件状态，复用未变化的元数据。F5 强制重新读取。索引不可用时仍可浏览。
- 删除原图或清空最近记录后，缓存仍可能存在。如需停止保存，请在「显示与性能」关闭缩略图缓存，在「缓存管理」关闭本地照片索引，随后分别清理。清理不会删除原图、收藏或设置。

## 快速上手

- 在「设置 → 通用设置 → 语言 / Language」选择跟随系统、简体中文或 English，即时生效并自动保存。跟随系统时，中文系统显示简体中文，其他系统显示英文。[英文界面预览](docs/english.png)
- GIF、动态 WebP 和 APNG（.png 或 .apng）在单图和全屏中自动播放，可在「设置 → 看图与播放」关闭自动播放。底部「暂停动图 / 继续动图」控制当前动图，空格键控制相册幻灯片。照片墙使用静态缩略图。

- Windows x64 可运行中文 MSI 安装向导或以 `-en.msi` 结尾的英文安装向导，两者都提供双语应用。安装包未签名。安装后从开始菜单启动「映廊 LumaWall」。仅为当前用户安装，在系统「已安装的应用」中卸载。便携版解压后运行 LumaWall.exe。macOS（Apple 芯片）和 Linux x64 解压后运行 `./lumawall`。macOS 也可打开 LumaWall.app，应用尚未公证。Linux 建议安装 Noto Sans CJK 和桌面文件选择门户。首次打开时展示 12 张示例插画。
- Windows 安装完成后会弹出[图片格式关联](https://github.com/WnagYo/LumaWall/blob/main/docs/formats.png)。首次预选 10 种常用扩展名，可逐项取消、全选或清空。勾选「设为默认图片浏览器」后，在 Windows 设置中确认默认应用。取消勾选只撤回映廊的格式注册，已有的系统默认选择需在 Windows 中更改。稍后可从「设置 → 文件关联」重新选择。
- 单击「打开文件夹」或拖入图片和文件夹。可在设置中包含子目录。照片墙依据转正后的分辨率自动排版，横图占相邻两列，竖图和方图占一列，仅有一列时均按单列显示。保留完整宽高比。用 **Ctrl + 滚轮** 或底部滑块调整列宽，普通滚轮上下浏览。开启「我的收藏」后，点击心形收藏，打开「我的收藏」可跨文件夹浏览。
- [单图窗口](https://github.com/WnagYo/LumaWall/blob/main/docs/viewer.png)底部工具栏右侧的「滚轮」按钮可选缩放（初始值）或翻页，也可以在「设置 → 看图与播放 → 鼠标滚轮」中修改。翻页模式下，向下滚动看下一张，向上滚动看上一张。**Ctrl + 滚轮** 始终缩放。双击文件打开时会加载同文件夹中的其他图片。
- 如果双击图片仍然打开旧的便携版，请检查窗口标题中的版本号。安装 1.2.0 或更新版本会将映廊自己的打开命令指向安装版。如果曾在 Windows 中直接指定过旧版 EXE，请在「打开方式」中重新选择安装版。
- 照片墙读取 EXIF DateTimeOriginal 和 GPS。离线匹配约 50 公里内最近的 GeoNames 城市或城镇，超出范围显示坐标。附近地名是估计值。无 GPS 显示「地点未知」，无拍摄时间使用标有「修改」的文件时间。内置画廊中的地点与日期仅作示例。
- 单击照片查看大图，拖动平移。左右键翻页，空格播放，F11 全屏，Esc 返回。点击百分比查看原始比例。超大图按显卡纹理上限和 8192 像素长边限制显示，导出从原图重新解码。单图上限为 1.2 亿像素。
- 右键可查看图片信息、裁剪、调整尺寸、亮度、对比度、饱和度、复制、重命名、移到回收站或打印。Windows 可注册默认看图工具、设置桌面背景。默认关联需本人在 Windows 设置中选择。其他平台打印调用 CUPS 的 lp。
- Ctrl 单击多选，Shift 连选，Ctrl+A 全选。批量转换、重命名、图片水印、文字和 EXIF 转正均导出副本。批量重命名只复制文件并更新副本名称。单张重命名会改动原文件名。F5 重新扫描，F1 查看帮助。

## 图片格式与限制

- 识别 30 种扩展名，包括 HEIC、HEIF、AVIF、SVG、下列 8 种 RAW 以及  JPG、JPEG、JFIF、PNG、APNG、GIF、WebP、BMP、TIF、TIFF、ICO、TGA、QOI、PNM、PPM、PBM、PGM 和 PAM。
- 动图按帧读取，画布超过 1600 万像素或解码器不支持的变体（如 16 位 APNG）会尽可能显示静态预览。多页 TIFF 只显示第一页。
- HEIC、HEIF 和 AVIF 读取静态图像。SVG 按文档大小栅格化，限 16 MiB，不加载外部文件。HEIF 系列及 RAW 限 512 MiB。
- RAW 支持 DNG、ARW、NEF、CR2、CR3、RAF、ORF、RW2，具体可用性取决于相机和压缩方式。原始解码上限 8000 万像素，无法解码时尝试内嵌 JPEG。使用预览时侧栏会标明，编辑导出也使用该预览的分辨率和画质。
- 静态导出支持 PNG、JPEG、WebP、BMP、TIFF 和 GIF。重新编码使用默认图像或首帧，不保留动画和 EXIF。批量重命名直接复制原始文件。

原始文件、定位、收藏和配置留在本地，配置保存在系统本地应用数据目录的 LumaWall 文件夹。

## 开发

安装 Rust stable、平台链接器及桌面开发依赖，Linux 所需的系统包见 .github/workflows/build.yml。

```sh
cargo test --release --locked
cargo run --release --locked
cargo build --release --locked
```

程序接受图片或文件夹路径作为第一个参数。产物位于 target/release。Windows 编译使用 MSVC 与 Windows SDK。要生成安装包，构建后运行 `./tools/installer.ps1 -WixBin <WiX 3.14.1 工具目录>`，添加 `-English` 生成英文向导。MSI 文件位于 dist。使用 MIT 协议，城市数据、示例与依赖说明见 [NOTICE](NOTICE.md)。
