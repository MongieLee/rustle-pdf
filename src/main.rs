//! PDF 查看器入口。
//!
//! 模块划分：
//! - `app`：界面状态、消息处理、视图（iced 的 Elm 式架构）
//! - `pdf`：pdfium 后台线程（打开 / 渲染 / 搜索）
//! - `history`：最近打开记录的持久化
//! - `style`：配色与控件样式

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod app;
mod history;
mod pdf;
mod style;

fn main() -> iced::Result {
    app::run()
}
