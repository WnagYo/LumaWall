# 映廊 LumaWall

用 Rust 和 egui 构建的本地图片浏览器。打开文件夹，照片按各自的宽高比排列，显示地点和拍摄时间。双击大图进入全屏。

[下载桌面版](https://github.com/WnagYo/LumaWall/releases/latest) · [查看构建](https://github.com/WnagYo/LumaWall/actions)

![映廊照片墙，使用示例插画和演示时间](gallery.png)

## 快速上手

- Windows x64 可运行 MSI 安装向导，从开始菜单启动「映廊 LumaWall」。仅为当前用户安装，在系统「已安装的应用」中卸载。便携版解压后运行 LumaWall.exe。macOS 和 Linux 解压后运行 ./lumawall。Linux 建议安装 Noto Sans CJK 和桌面文件选择门户。首次打开时展示 12 张示例插画。
- 单击「打开文件夹」或拖入图片和文件夹。可在设置中包含子目录。照片墙依据转正后的分辨率自动排版，横图占相邻两列，竖图和方图占一列，仅有一列时均按单列显示。保留完整宽高比。用 **Ctrl + 滚轮** 或顶部滑块调整列宽，普通滚轮上下浏览。点击心形收藏，收藏视图限当前目录。
- 单图浏览时，点右上角「••• → 设置 → 看图时滚轮」选择「缩放图片」（默认）或「切换上 / 下一张」。翻页模式下向下滚动看下一张，向上滚动看上一张。Ctrl + 滚轮仍可缩放。
- 照片墙读取 EXIF DateTimeOriginal 和 GPS。离线匹配约 50 公里内最近的 GeoNames 城市或城镇，超出范围显示坐标。附近地名是估计值。无 GPS 显示「地点未知」，无拍摄时间使用标有「修改」的文件时间。内置画廊中的地点与日期仅作示例。
- 单击照片查看大图，拖动平移。左右键翻页，空格播放，F11 全屏，Esc 返回。点击百分比查看原始比例。超大图按显卡纹理上限和 8192 像素长边限制显示，导出从原图重新解码。单图上限为 1.2 亿像素。
- 右键可查看图片信息、裁剪、调整尺寸、亮度、对比度、饱和度、复制、重命名、移到回收站或打印。Windows 可注册默认看图工具、设置桌面背景。默认关联需本人在 Windows 设置中选择。其他平台打印调用 CUPS 的 lp。
- Ctrl 单击多选，Shift 连选，Ctrl+A 全选。批量转换、重命名、图片水印、文字和 EXIF 转正均导出副本。批量重命名只复制文件并更新副本名称。单张重命名会改动原文件名。F5 重新扫描，F1 查看帮助。

支持 JPEG、PNG、WebP、GIF、BMP、TIFF、ICO、TGA、PNM 和 QOI 等格式。动画和多页图片仅显示首帧。重新编码的导出文件不保留 EXIF。原始文件、定位、收藏和配置留在本地，配置保存在系统本地应用数据目录的 LumaWall 文件夹。

## 开发

安装 Rust stable、平台链接器及桌面开发依赖，Linux 所需的系统包见 .github/workflows/build.yml。

```sh
cargo test --release --locked
cargo run --release --locked
cargo build --release --locked
```

程序接受图片或文件夹路径作为第一个参数。产物位于 target/release。Windows 编译使用 MSVC 与 Windows SDK。要生成安装包，构建后运行 `./tools/installer.ps1 -WixBin <WiX 3.14.1 工具目录>`，MSI 文件位于 dist。使用 MIT 协议，城市数据、示例与依赖说明见 [NOTICE](NOTICE.md)。
