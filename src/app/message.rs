//! 界面消息与标签页类型。

use std::path::PathBuf;
use std::sync::Arc;

use iced::widget::image;
use iced::widget::scrollable::Viewport;
use iced::Size;

use crate::pdf::{DocInfo, Match, OpenError, PageText};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Outline,
    Thumbnails,
}

#[derive(Debug, Clone)]
pub(super) enum Message {
    OpenDialog,
    Picked(Option<PathBuf>),
    Opened(u64, PathBuf, Result<DocInfo, OpenError>),
    /// 密码对话框：输入框内容变化
    PasswordInput(String),
    /// 密码对话框：提交（回车或点“打开”）
    PasswordSubmit,
    /// 密码对话框：取消
    PasswordCancel,
    /// Esc：依次关闭密码对话框、最近打开浮层、提示条
    Escape,
    ToastExpired(u64),
    /// 加载动画的节拍（带上打开序号，过期的节拍会被忽略）
    OpeningTick(u64),
    DismissToast,
    /// 关闭当前文档，回到欢迎页
    CloseDoc,
    Rendered {
        page: usize,
        gen: u64,
        result: Result<image::Handle, String>,
    },
    ThumbRendered {
        page: usize,
        doc_id: u64,
        result: Result<image::Handle, String>,
    },
    Scrolled(Viewport),
    ThumbScrolled(Viewport),
    Resized(Size),
    ZoomIn,
    ZoomOut,
    FitWidth,
    PrevPage,
    NextPage,
    GoTo(usize),
    PageInput(String),
    PageSubmit,
    ToggleSidebar,
    ToggleDouble,
    ToggleCover,
    SetTab(Tab),
    QueryInput(String),
    SearchSubmit,
    SearchDone(u64, u64, Result<Vec<Match>, String>),
    ClearSearch,
    NextMatch,
    PrevMatch,
    FocusSearch,
    ToggleRecent,
    CloseRecent,
    /// 什么都不做，仅用于让面板吞掉点击事件
    Noop,
    RemoveRecent(PathBuf),
    ClearRecent,

    /// 在页面上按下鼠标：页码与位置（PDF 点，页面左上角为原点）
    SelStart {
        page: usize,
        x: f32,
        y: f32,
    },
    /// 拖选时鼠标在某一页上移动
    SelMove {
        page: usize,
        x: f32,
        y: f32,
    },
    /// 松开鼠标，结束拖选
    SelEnd,
    /// ⌘C：复制选中的文字
    Copy,
    /// 后台取回了选区的文字
    CopyReady(Result<String, String>),
    /// 后台取回了一页的字符数据
    TextLoaded {
        page: usize,
        doc_id: u64,
        result: Result<Arc<PageText>, String>,
    },
}
