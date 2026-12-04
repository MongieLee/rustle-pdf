//! PDF 后台工作线程。
//!
//! pdfium 的文档对象不是 `Send`，所以把它们全部放在一个专用线程里，
//! UI 线程通过 channel 发送请求，通过 oneshot 异步取回结果。

use iced::futures::channel::oneshot;
use pdfium_render::prelude::*;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

use super::text::{PageText, TextChar};
/// 不做过期检查的请求（例如缩略图）使用该值作为 gen。
pub const NO_GEN: u64 = u64::MAX;

/// 渲染请求类型：主视图页面或侧栏缩略图，各自维护一个“当前需要的页范围”。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Page,
    Thumb,
}

/// UI 线程与后台线程共享的状态，用来丢弃已经滚出视口的排队请求。
struct Shared {
    gen: AtomicU64,
    /// 高 32 位为 lo，低 32 位为 hi，范围为 [lo, hi)
    page_range: AtomicU64,
    thumb_range: AtomicU64,
}

fn pack(lo: usize, hi: usize) -> u64 {
    ((lo as u64) << 32) | (hi as u64 & 0xFFFF_FFFF)
}

fn in_range(packed: u64, page: usize) -> bool {
    let lo = (packed >> 32) as usize;
    let hi = (packed & 0xFFFF_FFFF) as usize;
    page >= lo && page < hi
}

#[derive(Debug, Clone)]
pub struct OutlineItem {
    pub title: String,
    pub depth: usize,
    pub page: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct DocInfo {
    /// 每页尺寸（PDF 点，1pt = 1/72 inch）
    pub sizes: Vec<(f32, f32)>,
    pub outline: Vec<OutlineItem>,
}

#[derive(Debug)]
pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// 一次搜索命中。`rects` 以页面左上角为原点，单位为 PDF 点：[x, y, w, h]。
#[derive(Debug, Clone)]
pub struct Match {
    pub page: usize,
    pub rects: Vec<[f32; 4]>,
}

/// 打开文档失败的原因。“需要密码”单独区分，界面据此弹出密码输入框。
#[derive(Debug, Clone)]
pub enum OpenError {
    /// 文件已加密：没有提供密码，或者提供的密码不对
    PasswordRequired,
    /// 其他原因，已经转成用户看得懂的文字
    Other(String),
}

enum Request {
    Open {
        path: PathBuf,
        password: Option<String>,
        reply: oneshot::Sender<Result<DocInfo, OpenError>>,
    },
    Render {
        page: usize,
        width: u32,
        gen: u64,
        kind: Kind,
        reply: oneshot::Sender<Result<RenderedPage, String>>,
    },
    Search {
        query: String,
        reply: oneshot::Sender<Result<Vec<Match>, String>>,
    },
    /// 取一页的全部字符及位置（用于选择与高亮）
    PageChars {
        page: usize,
        reply: oneshot::Sender<Result<PageText, String>>,
    },
    /// 取选区对应的文字，端点为（页码, 字符序号），闭区间，已按阅读顺序排好
    SelectionText {
        start: (usize, usize),
        end: (usize, usize),
        reply: oneshot::Sender<Result<String, String>>,
    },
    /// 释放当前文档
    Close,
}

#[derive(Clone)]
pub struct Worker {
    tx: mpsc::Sender<Request>,
    shared: Arc<Shared>,
}

impl Worker {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Shared {
            gen: AtomicU64::new(0),
            page_range: AtomicU64::new(pack(0, 0xFFFF_FFFF)),
            thumb_range: AtomicU64::new(pack(0, 0xFFFF_FFFF)),
        });
        let shared_for_thread = shared.clone();
        std::thread::Builder::new()
            .name("pdf-worker".into())
            .spawn(move || run(rx, shared_for_thread))
            .expect("failed to spawn pdf worker");
        Self { tx, shared }
    }

    /// 更新“当前有效”的渲染代号；代号不匹配的排队渲染请求会被丢弃。
    pub fn set_gen(&self, gen: u64) {
        self.shared.gen.store(gen, Ordering::SeqCst);
    }

    /// 更新当前需要的页范围 [lo, hi)；范围外的排队渲染请求会被丢弃。
    pub fn set_range(&self, kind: Kind, lo: usize, hi: usize) {
        let target = match kind {
            Kind::Page => &self.shared.page_range,
            Kind::Thumb => &self.shared.thumb_range,
        };
        target.store(pack(lo, hi), Ordering::SeqCst);
    }

    /// 打开文档。`password` 为 `None` 表示不带密码尝试；加密文件会返回
    /// `OpenError::PasswordRequired`，调用方可以让用户输入密码后重试。
    pub fn open(
        &self,
        path: PathBuf,
        password: Option<String>,
    ) -> impl Future<Output = Result<DocInfo, OpenError>> {
        let (reply, rx) = oneshot::channel();
        let _ = self.tx.send(Request::Open {
            path,
            password,
            reply,
        });
        async move {
            rx.await
                .unwrap_or_else(|_| Err(OpenError::Other("后台线程已退出".into())))
        }
    }

    pub fn render(
        &self,
        page: usize,
        width: u32,
        gen: u64,
        kind: Kind,
    ) -> impl Future<Output = Result<RenderedPage, String>> {
        let (reply, rx) = oneshot::channel();
        let _ = self.tx.send(Request::Render {
            page,
            width,
            gen,
            kind,
            reply,
        });
        async move { rx.await.unwrap_or_else(|_| Err("后台线程已退出".into())) }
    }

    /// 关闭当前文档并释放内存（发出即返回，不等待结果）
    pub fn close(&self) {
        let _ = self.tx.send(Request::Close);
    }

    /// 取一页的字符数据。排队期间页面滚出视口的请求会被丢弃（返回 `"stale"`）。
    pub fn page_text(&self, page: usize) -> impl Future<Output = Result<PageText, String>> {
        let (reply, rx) = oneshot::channel();
        let _ = self.tx.send(Request::PageChars { page, reply });
        async move { rx.await.unwrap_or_else(|_| Err("后台线程已退出".into())) }
    }

    /// 取选区对应的文字，可以跨很多页。
    pub fn selection_text(
        &self,
        start: (usize, usize),
        end: (usize, usize),
    ) -> impl Future<Output = Result<String, String>> {
        let (reply, rx) = oneshot::channel();
        let _ = self.tx.send(Request::SelectionText { start, end, reply });
        async move { rx.await.unwrap_or_else(|_| Err("后台线程已退出".into())) }
    }

    pub fn search(&self, query: String) -> impl Future<Output = Result<Vec<Match>, String>> {
        let (reply, rx) = oneshot::channel();
        let _ = self.tx.send(Request::Search { query, reply });
        async move { rx.await.unwrap_or_else(|_| Err("后台线程已退出".into())) }
    }
}

fn bind_pdfium() -> Result<Pdfium, String> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.to_path_buf());
            dirs.push(dir.join("lib"));
            // macOS .app 包：可执行文件在 Contents/MacOS，动态库在 Contents/Frameworks
            dirs.push(dir.join("../Frameworks"));
        }
    }
    dirs.push(PathBuf::from("./"));
    dirs.push(PathBuf::from("./lib"));

    for dir in &dirs {
        let name = Pdfium::pdfium_platform_library_name_at_path(dir);
        if let Ok(bindings) = Pdfium::bind_to_library(name) {
            return Ok(Pdfium::new(bindings));
        }
    }

    Pdfium::bind_to_system_library()
        .map(Pdfium::new)
        .map_err(|e| {
            if cfg!(target_os = "windows") {
                format!("无法加载 pdfium 动态库（{e}）。请下载 pdfium.dll 并放到 lib/ 目录或程序同级目录。")
            } else {
                format!(
                    "无法加载 pdfium 动态库（{e}）。请运行 scripts/get-pdfium.sh 下载 libpdfium.dylib 到 lib/ 目录。"
                )
            }
        })
}

fn run(rx: mpsc::Receiver<Request>, shared: Arc<Shared>) {
    let pdfium = bind_pdfium();
    let mut doc: Option<PdfDocument> = None;

    while let Ok(req) = rx.recv() {
        let pdfium = match &pdfium {
            Ok(p) => p,
            Err(e) => {
                match req {
                    Request::Open { reply, .. } => {
                        let _ = reply.send(Err(OpenError::Other(e.clone())));
                    }
                    Request::Render { reply, .. } => {
                        let _ = reply.send(Err(e.clone()));
                    }
                    Request::Search { reply, .. } => {
                        let _ = reply.send(Err(e.clone()));
                    }
                    Request::PageChars { reply, .. } => {
                        let _ = reply.send(Err(e.clone()));
                    }
                    Request::SelectionText { reply, .. } => {
                        let _ = reply.send(Err(e.clone()));
                    }
                    Request::Close => {}
                }
                continue;
            }
        };

        match req {
            Request::Open {
                path,
                password,
                reply,
            } => {
                // 先打开新文档，成功后才替换旧文档；失败时旧文档保持可用
                let result = open_document(pdfium, &path, password.as_deref());
                match result {
                    Ok((d, info)) => {
                        doc = Some(d);
                        let _ = reply.send(Ok(info));
                    }
                    Err(e) => {
                        let _ = reply.send(Err(e));
                    }
                }
            }
            Request::Render {
                page,
                width,
                gen,
                kind,
                reply,
            } => {
                let stale_gen = gen != NO_GEN && gen != shared.gen.load(Ordering::SeqCst);
                let range = match kind {
                    Kind::Page => shared.page_range.load(Ordering::SeqCst),
                    Kind::Thumb => shared.thumb_range.load(Ordering::SeqCst),
                };
                if stale_gen || !in_range(range, page) {
                    let _ = reply.send(Err("stale".into()));
                    continue;
                }
                let result = match &doc {
                    Some(d) => render_page(d, page, width),
                    None => Err("未打开文档".into()),
                };
                let _ = reply.send(result);
            }
            Request::Search { query, reply } => {
                let result = match &doc {
                    Some(d) => search_document(d, &query),
                    None => Err("未打开文档".into()),
                };
                let _ = reply.send(result);
            }
            Request::PageChars { page, reply } => {
                // 页面已经滚出视口的排队请求直接丢弃
                if !in_range(shared.page_range.load(Ordering::SeqCst), page) {
                    let _ = reply.send(Err("stale".into()));
                    continue;
                }
                let result = match &doc {
                    Some(d) => extract_page_text(d, page),
                    None => Err("未打开文档".into()),
                };
                let _ = reply.send(result);
            }
            Request::SelectionText { start, end, reply } => {
                let result = match &doc {
                    Some(d) => selection_text(d, start, end),
                    None => Err("未打开文档".into()),
                };
                let _ = reply.send(result);
            }
            Request::Close => {
                doc = None;
            }
        }
    }
}

/// 取出一页的全部字符及其位置。
/// 坐标从 pdfium 的“左下角为原点”转换成“左上角为原点”，单位 PDF 点。
fn extract_page_text(doc: &PdfDocument, index: usize) -> Result<PageText, String> {
    let page = doc
        .pages()
        .get(index as u16)
        .map_err(|e| format!("读取第 {} 页失败: {e}", index + 1))?;
    let page_h = page.height().value;
    let text = page
        .text()
        .map_err(|e| format!("读取第 {} 页文字失败: {e}", index + 1))?;

    let mut chars = Vec::new();
    for c in text.chars().iter() {
        let ch = c.unicode_char().unwrap_or('\0');
        let rect = match c.loose_bounds() {
            Ok(b) => {
                let left = b.left().value;
                let right = b.right().value;
                let top = b.top().value;
                let bottom = b.bottom().value;
                [left, page_h - top, right - left, top - bottom]
            }
            // 没有位置的字符（pdfium 生成的换行等）：宽高为 0，只参与复制，不参与命中和高亮
            Err(_) => [0.0; 4],
        };
        chars.push(TextChar { ch, rect });
    }
    Ok(PageText { chars })
}

/// 选区对应的文字。端点是（页码, 字符序号），闭区间，已按阅读顺序排好；
/// 跨页时页与页之间用换行分隔。
fn selection_text(
    doc: &PdfDocument,
    start: (usize, usize),
    end: (usize, usize),
) -> Result<String, String> {
    let mut out = String::new();
    for page in start.0..=end.0 {
        let text = extract_page_text(doc, page)?;
        if text.chars.is_empty() {
            continue;
        }
        let last = text.chars.len() - 1;
        let from = if page == start.0 { start.1 } else { 0 };
        let to = if page == end.0 { end.1.min(last) } else { last };
        if from > to {
            continue;
        }
        let piece = text.text_in(from, to);
        if piece.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&piece);
    }
    Ok(out)
}

/// 把 pdfium 的错误转成用户看得懂的原因。
/// 这里按错误名的文字匹配，避免依赖具体的枚举路径。
fn friendly_open_error(debug: &str, display: &str) -> String {
    if debug.contains("FormatError") {
        "文件格式错误或已损坏".into()
    } else if debug.contains("SecurityError") {
        "文件受安全策略保护，无法打开".into()
    } else if debug.contains("FileError") {
        "无法读取文件（可能没有访问权限）".into()
    } else {
        display.to_string()
    }
}

fn open_document<'a>(
    pdfium: &'a Pdfium,
    path: &Path,
    password: Option<&str>,
) -> Result<(PdfDocument<'a>, DocInfo), OpenError> {
    // pdfium-render 要求密码的生命周期不短于返回的文档（文档借用了它），
    // 而文档会一直留在后台线程里，直到被替换或关闭。这里把密码转成 'static：
    // 每次输入密码只会多占几个字节，而且只发生在用户主动输入密码时。
    // 密码只存在于进程内存里，不会写入磁盘。
    let password: Option<&'static str> =
        password.map(|p| &*Box::leak(p.to_owned().into_boxed_str()));

    let document = pdfium.load_pdf_from_file(path, password).map_err(|e| {
        let debug = format!("{e:?}");
        if debug.contains("PasswordError") {
            OpenError::PasswordRequired
        } else {
            OpenError::Other(friendly_open_error(&debug, &format!("{e}")))
        }
    })?;

    let sizes: Vec<(f32, f32)> = document
        .pages()
        .iter()
        .map(|p| (p.width().value, p.height().value))
        .collect();

    if sizes.is_empty() {
        return Err(OpenError::Other("该 PDF 没有页面".into()));
    }

    let mut outline = Vec::new();
    let mut cur = document.bookmarks().root();
    while let Some(b) = cur {
        collect_outline(&b, 0, &mut outline);
        cur = b.next_sibling();
    }

    Ok((document, DocInfo { sizes, outline }))
}

fn collect_outline(bookmark: &PdfBookmark, depth: usize, out: &mut Vec<OutlineItem>) {
    const MAX_DEPTH: usize = 8;
    const MAX_ITEMS: usize = 5000;
    if depth > MAX_DEPTH || out.len() >= MAX_ITEMS {
        return;
    }

    let title = bookmark.title().unwrap_or_default();
    let page = bookmark
        .destination()
        .and_then(|d| d.page_index().ok())
        .map(|i| i as usize);
    out.push(OutlineItem { title, depth, page });

    let mut child = bookmark.first_child();
    while let Some(c) = child {
        collect_outline(&c, depth + 1, out);
        child = c.next_sibling();
    }
}

fn render_page(doc: &PdfDocument, index: usize, width: u32) -> Result<RenderedPage, String> {
    let page = doc
        .pages()
        .get(index as u16)
        .map_err(|e| format!("读取第 {} 页失败: {e}", index + 1))?;

    let bitmap = page
        .render_with_config(&PdfRenderConfig::new().set_target_width(width as i32))
        .map_err(|e| format!("渲染第 {} 页失败: {e}", index + 1))?;

    Ok(RenderedPage {
        width: bitmap.width() as u32,
        height: bitmap.height() as u32,
        pixels: bitmap.as_rgba_bytes(),
    })
}

fn search_document(doc: &PdfDocument, query: &str) -> Result<Vec<Match>, String> {
    const MAX_MATCHES: usize = 2000;
    let mut matches = Vec::new();
    let options = PdfSearchOptions::new();

    for (page_index, page) in doc.pages().iter().enumerate() {
        let page_h = page.height().value;
        let Ok(text) = page.text() else { continue };
        let Ok(search) = text.search(query, &options) else {
            continue;
        };

        for segments in search.iter(PdfSearchDirection::SearchForward) {
            let rects: Vec<[f32; 4]> = segments
                .iter()
                .map(|seg| {
                    let b = seg.bounds();
                    let left = b.left().value;
                    let right = b.right().value;
                    let top = b.top().value;
                    let bottom = b.bottom().value;
                    // PDF 坐标原点在左下角，转换为左上角原点
                    [left, page_h - top, right - left, top - bottom]
                })
                .collect();

            if !rects.is_empty() {
                matches.push(Match {
                    page: page_index,
                    rects,
                });
            }
            if matches.len() >= MAX_MATCHES {
                return Ok(matches);
            }
        }
    }

    Ok(matches)
}
