<div align="center">

<img src="assets/icon.png" width="128" alt="Rustle 图标">

# Rustle

**用 Rust 编写的轻量 macOS PDF 阅读器。**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.82%2B-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-macOS-lightgrey.svg)](#环境要求)

[English](README.md) | **简体中文**

</div>

Rustle 是一个界面简洁的桌面阅读器。界面基于 [iced](https://iced.rs)，页面由 [PDFium](https://pdfium.googlesource.com/pdfium/) 通过 [pdfium-render](https://crates.io/crates/pdfium-render) 渲染。

<p align="center">
  <img src="assets/screenshots/reader.png" width="860" alt="Rustle 阅读界面：双页模式，侧边栏显示缩略图">
  <br>
  <sub>阅读界面：双页模式，侧边栏显示缩略图，工具栏里有搜索。</sub>
</p>

<p align="center">
  <img src="assets/screenshots/home.png" width="860" alt="Rustle 欢迎页与最近打开列表">
  <br>
  <sub>欢迎页：最近打开的文件会记住上次读到的页码。</sub>
</p>

## 功能

**阅读**
- 连续滚动。只渲染视口附近的页面，已经滚出范围的渲染请求会被丢弃，内存占用有上限。
- 单页 / 双页布局。双页模式可开启「封面单页」，按书籍跨页的方式排版。
- 缩放：快捷键或工具栏按钮。「适应宽度」会跟随窗口大小，直到你手动缩放为止。
- 侧边栏：文档目录（书签）和页面缩略图。

**文字处理**
- 全文搜索：命中处高亮，可在命中项之间前后跳转。
- 跨行、跨页选择文字：拖选、双击选词、三击选行，`⌘C` 复制。
- 复制代码时保留缩进。PDF 里的缩进不是空格字符，Rustle 会根据等宽文字的字符位置还原。

**文件**
- 通过文件对话框、命令行或拖入窗口打开文件。
- 最近打开列表，并记住上次阅读到的页码。
- 带密码的 PDF：会弹出密码框，输错可以重试。密码不会写入磁盘，也不会进入最近列表。
- 文件不存在或已损坏时给出明确提示，正在阅读的文档保持打开。

## 环境要求

- **macOS**（主要在 Apple Silicon 上测试，Intel 理论上可用）或 **Windows**（x64）。
- **Rust 1.82 或更新**（stable），用 [rustup](https://rustup.rs) 安装。
- **PDFium 动态库**（macOS 为 `libpdfium.dylib`，Windows 为 `pdfium.dll`）。下面的脚本会从 [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) 下载预编译版本。

> Linux 尚未测试，欢迎贡献。

## 快速开始

```bash
git clone https://github.com/MongieLee/rustle-pdf.git
cd rustle-pdf

# 下载 PDFium 动态库到 ./lib（只需要做一次）
./scripts/get-pdfium.sh          # macOS (libpdfium.dylib)
# .\scripts\get-pdfium.ps1       # Windows PowerShell (pdfium.dll)

# 运行
cargo run --release                      # 进入欢迎页
cargo run --release -- path/to/file.pdf  # 或直接打开文件
```

程序按以下顺序查找 `libpdfium.dylib`：可执行文件旁边、可执行文件旁的 `lib/` 和 `../Frameworks/`、当前目录、`./lib`，最后是系统库路径。

## 使用

| 操作 | 快捷键 |
| --- | --- |
| 打开文件 | `⌘O` |
| 关闭当前文件 | `⌘W` |
| 搜索 | `⌘F`，然后按 `Enter` |
| 下一个 / 上一个命中 | `⌘G` / `⇧⌘G` |
| 选择文字 | 拖选、双击（词）、三击（行） |
| 复制选中文字 | `⌘C` |
| 放大 / 缩小 | `⌘+` / `⌘-` |
| 适应宽度 | `⌘0` |
| 下一页 / 上一页（双页模式下按排） | `PageDown` / `PageUp` |
| 关闭密码框、最近列表、取消选择或关闭提示 | `Esc` |

也可以在工具栏输入页码跳转，或点击侧边栏的目录条目、缩略图。

### 最近打开记录

最近打开的文件和上次阅读的页码保存在一个小文本文件里，最多 20 条。删除这个文件即可清空历史。

- macOS：`~/Library/Application Support/rustle-pdf/recent.txt`
- Windows：`%APPDATA%\rustle-pdf\recent.txt`
- 其他系统：`$XDG_CONFIG_HOME/rustle-pdf/recent.txt`（或 `~/.config/rustle-pdf/recent.txt`）

## 打包应用

### macOS

```bash
./scripts/bundle-macos.sh          # 生成 dist/Rustle.app
./scripts/bundle-macos.sh --dmg    # 同时生成 dist/Rustle-<版本>.dmg
```

脚本会编译 release 版本，把 `libpdfium.dylib` 放进 `Contents/Frameworks`，生成图标和 `Info.plist`，并做 ad-hoc 签名。把生成的 `.app` 拖进「应用程序」即可使用，它也会出现在 PDF 文件的「打开方式」里。

> **关于签名。** 应用包是 ad-hoc 签名，没有公证。你在自己的 Mac 上构建的版本可以直接运行；如果把 `.app` 或 `.dmg` 发给别人，macOS 的 Gatekeeper 会在首次启动时拦截。对方可以右键点应用选「打开」，或到「系统设置 → 隐私与安全性」里放行。想无提示分发，需要用 Developer ID 证书签名并公证。

### Windows

```powershell
.\scripts\bundle-windows.ps1        # 生成便携版 dist\Rustle\
.\scripts\bundle-windows.ps1 -Zip   # 同时生成 dist\Rustle-<版本>-win-<架构>.zip
```

脚本会自动检查并下载 `pdfium.dll`，编译带图标且无控制台黑框的 release 版本，并将 `Rustle.exe`、`pdfium.dll` 与 `LICENSE` 组装到 `dist\Rustle\`。

## 项目结构

界面采用 iced 的 Elm 式架构：`App`（状态）、`Message`（事件）、`update`（处理）、`view`（渲染）。

```
src/
├── main.rs              入口
├── history.rs           最近打开记录，持久化到文本文件
├── style.rs             配色与控件样式
├── pdf/
│   ├── text.rs          页面文本模型：字符位置、命中测试、复制
│   └── worker.rs        独占 PDFium 的线程：打开 / 渲染 / 搜索 / 取文字
└── app/
    ├── mod.rs           App 状态与 run()
    ├── message.rs       Message 与 Tab
    ├── layout.rs        页面位置、双页分排、适应宽度
    ├── selection.rs     文本选择状态
    ├── tasks.rs         按需渲染、跳页、缩放、提示条
    ├── subscription.rs  键盘快捷键、窗口事件、文件拖入
    ├── update/          消息处理
    └── view/            工具栏、侧边栏、页面、欢迎页、浮层
```

设计要点：

- PDFium 对象不是 `Send`，所以都放在同一个后台线程里。界面通过 channel 发请求，通过 oneshot future 取结果。
- 渲染请求带有“代号”和“当前需要的页范围”。后台线程会跳过已经滚出视口或因缩放而过期的请求。
- 打开文件时，只有新文档加载成功后才会替换当前文档。

## 已知限制

- 拖选文字拖到窗口边缘不会自动滚动。拖选时可以配合滚轮，或者逐页选择。
- 双页模式下拖到相邻页面之间的空白边距里，选区不会更新。
- 不支持页面旋转。
- 在 Finder 里双击 PDF 会启动应用，但不会自动打开文件。请用 `⌘O`、把文件拖进窗口，或通过命令行传参。
- Linux 尚未测试（见[环境要求](#环境要求)）。

## 参与贡献

欢迎提交 Issue 和 Pull Request。提交前请运行：

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```

新增功能的常规路径：在 `app/message.rs` 里给 `Message` 加一个变体，在 `app/update/` 下写处理函数并在 `app/update/mod.rs` 里分发，再在 `app/view/` 里加界面。

## 许可证

基于 [MIT 许可证](LICENSE) 发布。

Rustle 使用了以下开源项目：

- [iced](https://github.com/iced-rs/iced)，MIT
- [pdfium-render](https://github.com/ajrcarey/pdfium-render)，MIT 或 Apache-2.0
- [rfd](https://github.com/PolyMeilex/rfd)，MIT
- [PDFium](https://pdfium.googlesource.com/pdfium/)，BSD-3-Clause / Apache-2.0。预编译二进制来自 [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)。如果你再分发带有 PDFium 的应用包，请附上 PDFium 的许可声明。
