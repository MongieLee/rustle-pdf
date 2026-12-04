<div align="center">

<img src="assets/icon.png" width="128" alt="Rustle icon">

# Rustle

**A fast, minimal PDF viewer for macOS, written in Rust.**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.82%2B-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-macOS-lightgrey.svg)](#requirements)

**English** | [简体中文](README.zh-CN.md)

</div>

Rustle is a light desktop reader with a clean interface. The UI is built with [iced](https://iced.rs), and pages are rendered by [PDFium](https://pdfium.googlesource.com/pdfium/) through [pdfium-render](https://crates.io/crates/pdfium-render).

<p align="center">
  <img src="assets/screenshots/reader.png" width="860" alt="Rustle reading a PDF in double-page mode, with the thumbnail sidebar open">
  <br>
  <sub>Reading in double-page mode, with page thumbnails in the sidebar and search in the toolbar.</sub>
</p>

<p align="center">
  <img src="assets/screenshots/home.png" width="860" alt="Rustle welcome screen with the recent files list">
  <br>
  <sub>The welcome screen. Recent files remember the page where you stopped.</sub>
</p>

> The interface is currently in Chinese only.

## Features

**Reading**
- Continuous scrolling. Only pages near the viewport are rendered, and requests for pages that have scrolled away are dropped, so memory stays bounded.
- Single-page and double-page layouts. Double-page mode has an optional "cover alone" setting that lays pages out like a book spread.
- Zoom from the keyboard or the toolbar. *Fit width* follows the window size until you zoom manually.
- Sidebar with the document outline (bookmarks) and page thumbnails.

**Working with text**
- Full-text search with highlighted matches and next/previous navigation.
- Text selection across lines and pages: drag, double-click for a word, triple-click for a line, `⌘C` to copy.
- Code listings keep their indentation when copied. PDFs do not store indentation as space characters, so Rustle restores it from character positions in monospaced text.

**Files**
- Open from the file dialog, the command line, or by dragging a file onto the window.
- Recent files list that remembers the page where you stopped.
- Password-protected PDFs: a prompt appears, and a wrong password can be retried. The password is never written to disk or to the recent list.
- Missing or corrupt files show a clear message, and the document you were reading stays open.

## Requirements

- **macOS** (primarily tested on Apple Silicon; Intel should work) or **Windows** (x64).
- **Rust 1.82 or newer** (stable), installed with [rustup](https://rustup.rs).
- A **PDFium dynamic library** (`libpdfium.dylib` on macOS, `pdfium.dll` on Windows). The helper scripts below download a prebuilt one from [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries).

> Linux is not tested yet. Contributions are welcome.

## Getting started

```bash
git clone https://github.com/MongieLee/rustle-pdf.git
cd rustle-pdf

# Download PDFium into ./lib (only needed once)
./scripts/get-pdfium.sh          # macOS (libpdfium.dylib)
# .\scripts\get-pdfium.ps1       # Windows PowerShell (pdfium.dll)

# Run
cargo run --release                      # start on the welcome screen
cargo run --release -- path/to/file.pdf  # or open a file directly
```

The app looks for `libpdfium.dylib` in this order: next to the executable, the executable's `lib/` and `../Frameworks/` folders, the current directory, `./lib`, and finally the system library path.

## Usage

| Action | Shortcut |
| --- | --- |
| Open a file | `⌘O` |
| Close the current file | `⌘W` |
| Search | `⌘F`, then `Enter` |
| Next / previous match | `⌘G` / `⇧⌘G` |
| Select text | Drag, double-click (word), triple-click (line) |
| Copy selected text | `⌘C` |
| Zoom in / out | `⌘+` / `⌘-` |
| Fit width | `⌘0` |
| Next / previous page (row in double-page mode) | `PageDown` / `PageUp` |
| Close the password prompt, recent list, selection or a message | `Esc` |

You can also jump to a page by typing its number in the toolbar, or click an outline entry or thumbnail in the sidebar.

### Recent files

Recent files and the last page read are stored in a small text file, up to 20 entries. Delete the file to clear the history.

- macOS: `~/Library/Application Support/rustle-pdf/recent.txt`
- Windows: `%APPDATA%\rustle-pdf\recent.txt`
- Other systems: `$XDG_CONFIG_HOME/rustle-pdf/recent.txt` (or `~/.config/rustle-pdf/recent.txt`)

## Packaging

### macOS

```bash
./scripts/bundle-macos.sh          # creates dist/Rustle.app
./scripts/bundle-macos.sh --dmg    # also creates dist/Rustle-<version>.dmg
```

The script builds a release binary, puts `libpdfium.dylib` into `Contents/Frameworks`, generates the icon and `Info.plist`, and ad-hoc signs the bundle. Drag the resulting `.app` into `/Applications`. It also appears under **Open With** for PDF files.

> **Signing.** The bundle is ad-hoc signed and not notarized. A build you made on your own Mac runs without a prompt. If you give the `.app` or `.dmg` to someone else, macOS Gatekeeper blocks it on first launch. They can right-click the app and choose **Open**, or allow it in **System Settings → Privacy & Security**. To distribute without warnings, sign with a Developer ID certificate and notarize the build.

### Windows

```powershell
.\scripts\bundle-windows.ps1        # creates portable dist\Rustle\
.\scripts\bundle-windows.ps1 -Zip   # also creates dist\Rustle-<version>-win-<arch>.zip
```

The script downloads `pdfium.dll` if missing, builds a release binary with the embedded icon and no console window, and copies `Rustle.exe`, `pdfium.dll`, and `LICENSE` into `dist\Rustle\`.

## Project layout

The UI follows iced's Elm-style architecture: `App` (state), `Message` (events), `update` (handlers) and `view` (rendering).

```
src/
├── main.rs              entry point
├── history.rs           recent files, persisted to a text file
├── style.rs             colours and widget styles
├── pdf/
│   ├── text.rs          page text model: character boxes, hit-testing, copy
│   └── worker.rs        thread that owns PDFium: open / render / search / text
└── app/
    ├── mod.rs           App state and run()
    ├── message.rs       Message and Tab
    ├── layout.rs        page positions, double-page rows, fit-width
    ├── selection.rs     text selection state
    ├── tasks.rs         lazy rendering, navigation, zoom, toasts
    ├── subscription.rs  keyboard shortcuts, window events, file drops
    ├── update/          message handlers
    └── view/            toolbar, sidebar, pages, welcome screen, overlays
```

Design notes:

- PDFium objects are not `Send`, so they live on a single worker thread. The UI talks to it through channels and receives results through oneshot futures.
- Render requests carry a generation number and the page range currently wanted. The worker skips anything that has scrolled out of view or was made obsolete by a zoom change.
- Opening a file replaces the current document only after the new one has loaded successfully.

## Known limitations

- Dragging a selection past the window edge does not auto-scroll. Scroll with the wheel while dragging, or select page by page.
- In double-page mode, dragging into the margin between pages does not update the selection.
- No page rotation.
- Double-clicking a PDF in Finder launches the app but does not open the file. Use `⌘O`, drag the file onto the window, or pass it on the command line.
- Linux is not tested yet (see [Requirements](#requirements)).

## Contributing

Issues and pull requests are welcome. Before submitting a change, please run:

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```

To add a feature, add a variant to `Message` in `app/message.rs`, handle it under `app/update/` and dispatch it in `app/update/mod.rs`, then add the UI under `app/view/`.

## License

Released under the [MIT License](LICENSE).

Rustle builds on these open-source projects:

- [iced](https://github.com/iced-rs/iced), MIT
- [pdfium-render](https://github.com/ajrcarey/pdfium-render), MIT or Apache-2.0
- [rfd](https://github.com/PolyMeilex/rfd), MIT
- [PDFium](https://pdfium.googlesource.com/pdfium/), BSD-3-Clause / Apache-2.0. Prebuilt binaries come from [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries). If you redistribute a bundled app, include PDFium's license notice.
