//! 消息分发：把每条 Message 交给对应领域的处理函数。
//!
//! - `document`：打开 / 关闭文档，接收后台渲染结果
//! - `navigation`：滚动、缩放、翻页、版面切换
//! - `search`：全文搜索
//! - `recent`：最近打开浮层
//! - `selection`：文本选择与复制

mod document;
mod navigation;
mod recent;
mod search;
mod selection;

use iced::widget::text_input;
use iced::Task;

use crate::app::consts::search_id;
use crate::app::message::Message;
use crate::app::App;

impl App {
    pub(super) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // ---- 文档：打开 / 关闭 / 后台结果 ----
            Message::OpenDialog => Self::open_dialog(),
            Message::Picked(path) => self.on_picked(path),
            Message::OpeningTick(seq) => self.on_opening_tick(seq),
            Message::Opened(seq, path, result) => self.on_opened(seq, path, result),
            Message::PasswordInput(s) => {
                if let Some(prompt) = &mut self.password_prompt {
                    prompt.input = s;
                    prompt.wrong = false;
                }
                Task::none()
            }
            Message::PasswordSubmit => self.on_password_submit(),
            Message::PasswordCancel => self.on_password_cancel(),
            Message::Escape => self.on_escape(),
            Message::CloseDoc => self.on_close_doc(),
            Message::Rendered { page, gen, result } => self.on_rendered(page, gen, result),
            Message::ThumbRendered {
                page,
                doc_id,
                result,
            } => self.on_thumb_rendered(page, doc_id, result),

            // ---- 导航：滚动 / 缩放 / 翻页 / 版面 ----
            Message::Scrolled(vp) => self.on_scrolled(vp),
            Message::ThumbScrolled(vp) => self.on_thumb_scrolled(vp),
            Message::Resized(size) => self.on_resized(size),
            Message::ZoomIn => self.zoom_in(),
            Message::ZoomOut => self.zoom_out(),
            Message::FitWidth => self.fit_width(),
            Message::PrevPage => self.prev_page(),
            Message::NextPage => self.next_page(),
            Message::GoTo(page) => self.goto_page(page),
            Message::PageInput(s) => {
                self.page_input = s;
                Task::none()
            }
            Message::PageSubmit => self.on_page_submit(),
            Message::ToggleDouble => self.toggle_double(),
            Message::ToggleCover => self.toggle_cover(),
            Message::ToggleSidebar => self.toggle_sidebar(),
            Message::SetTab(tab) => {
                self.tab = tab;
                self.ensure_thumbs()
            }

            // ---- 文本选择与复制 ----
            Message::SelStart { page, x, y } => self.on_sel_start(page, x, y),
            Message::SelMove { page, x, y } => self.on_sel_move(page, x, y),
            Message::SelEnd => self.on_sel_end(),
            Message::Copy => self.on_copy(),
            Message::CopyReady(result) => self.on_copy_ready(result),
            Message::TextLoaded {
                page,
                doc_id,
                result,
            } => self.on_text_loaded(page, doc_id, result),

            // ---- 搜索 ----
            Message::QueryInput(s) => {
                self.query = s;
                self.searched = false;
                Task::none()
            }
            Message::SearchSubmit => self.on_search_submit(),
            Message::SearchDone(doc_id, seq, result) => self.on_search_done(doc_id, seq, result),
            Message::ClearSearch => self.clear_search(),
            Message::NextMatch => self.next_match(),
            Message::PrevMatch => self.prev_match(),
            Message::FocusSearch => text_input::focus(search_id()),

            // ---- 最近打开 / 提示条 ----
            Message::Noop => Task::none(),
            Message::ToggleRecent => self.toggle_recent(),
            Message::CloseRecent => {
                self.show_recent = false;
                Task::none()
            }
            Message::RemoveRecent(path) => {
                self.history.remove(&path);
                Task::none()
            }
            Message::ClearRecent => {
                self.history.clear();
                Task::none()
            }
            Message::ToastExpired(seq) => {
                if self.toast.as_ref().is_some_and(|(s, _)| *s == seq) {
                    self.toast = None;
                }
                Task::none()
            }
            Message::DismissToast => {
                self.toast = None;
                Task::none()
            }
        }
    }
}
