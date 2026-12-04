//! 布局、渲染与窗口相关的常量，以及控件 ID。

use iced::widget::{scrollable, text_input};

/// 96dpi / 72pt：zoom = 1.0 时 1 个 PDF 点对应 4/3 个逻辑像素
pub(super) const BASE: f32 = 96.0 / 72.0;
/// 页面区域四周的内边距
pub(super) const PAD: f32 = 12.0;
/// 相邻页面（或相邻排）之间的间距
pub(super) const GAP: f32 = 12.0;
pub(super) const SIDEBAR_W: f32 = 200.0;
pub(super) const THUMB_W: f32 = 140.0;
pub(super) const THUMB_GAP: f32 = 8.0;
pub(super) const TOOLBAR_H: f32 = 52.0;

/// 按 2 倍像素渲染，适配 Retina
pub(super) const RENDER_DPR: f32 = 2.0;
/// 单页渲染宽度上限（像素），避免高倍缩放时单页占用上百 MB
pub(super) const MAX_RENDER_PX: u32 = 2400;

/// 窗口默认尺寸与最小尺寸（逻辑像素）。
/// 最小宽度需要能放下整条工具栏（含双页模式下的“封面单页”按钮），
/// 调小之前请确认工具栏不会被挤出窗口。
pub(super) const DEFAULT_W: f32 = 1280.0;
pub(super) const DEFAULT_H: f32 = 820.0;
pub(super) const MIN_W: f32 = 1260.0;
pub(super) const MIN_H: f32 = 640.0;

/// 主阅读区滚动容器的 ID，用于程序化滚动
pub(super) fn scroll_id() -> scrollable::Id {
    scrollable::Id::new("pages")
}

/// 搜索框的 ID，用于 ⌘F 聚焦
pub(super) fn search_id() -> text_input::Id {
    text_input::Id::new("search")
}

/// 密码输入框的 ID，弹出对话框后用来自动聚焦
pub(super) fn password_id() -> text_input::Id {
    text_input::Id::new("password")
}
