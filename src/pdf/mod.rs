//! PDF 后端：pdfium 的封装。所有 pdfium 调用都在 `worker` 的专用线程里完成。

mod text;
mod worker;

pub use text::PageText;
pub use worker::{DocInfo, Kind, Match, OpenError, Worker, NO_GEN};
