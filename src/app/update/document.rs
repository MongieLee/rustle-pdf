//! 文档生命周期：打开、关闭，以及后台渲染结果的接收。

use std::path::PathBuf;

use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::{image, scrollable, text_input};
use iced::Task;

use crate::app::consts::{password_id, scroll_id};
use crate::app::message::{Message, Tab};
use crate::app::util::{file_label, sleep_future, strip_verbatim_path};
use crate::app::{App, PasswordPrompt};
use crate::pdf::{DocInfo, OpenError};

impl App {
    /// 弹出系统文件选择对话框
    pub(super) fn open_dialog() -> Task<Message> {
        Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .add_filter("PDF", &["pdf"])
                    .pick_file()
                    .await
                    .map(|h| h.path().to_path_buf())
            },
            Message::Picked,
        )
    }

    /// 用户选定（或拖入、从历史点选）了一个文件
    pub(super) fn on_picked(&mut self, path: Option<PathBuf>) -> Task<Message> {
        let Some(path) = path else {
            return Task::none();
        };
        self.show_recent = false;
        let name = file_label(&path);

        // 文件已不存在：不动当前文档，只提示，并把它从历史里清掉
        if !path.is_file() {
            self.history.remove(&path);
            self.refresh_missing();
            return self.show_toast(format!("文件不存在：{name}"));
        }

        // 统一成绝对路径，避免同一文件因相对路径不同在历史里重复
        let path = strip_verbatim_path(std::fs::canonicalize(&path).unwrap_or(path));
        self.password_prompt = None;
        self.start_open(path, None)
    }

    /// 向后台发出一次打开请求（可带密码），并显示加载提示。
    /// 只记录“请求”，等后台成功打开后才真正切换，失败时保留当前文档。
    fn start_open(&mut self, path: PathBuf, password: Option<String>) -> Task<Message> {
        self.open_seq += 1;
        let seq = self.open_seq;
        let name = file_label(&path);
        self.status = format!("正在打开 {name} ...");
        self.opening = Some(name);
        self.opening_dots = 0;
        let fut = self.worker.open(path.clone(), password);
        Task::batch([
            Task::perform(fut, move |r| Message::Opened(seq, path.clone(), r)),
            Task::perform(sleep_future(400), move |_| Message::OpeningTick(seq)),
        ])
    }

    /// 密码对话框提交：带着输入的密码重新打开
    pub(super) fn on_password_submit(&mut self) -> Task<Message> {
        let Some(prompt) = self.password_prompt.as_ref() else {
            return Task::none();
        };
        if prompt.input.is_empty() {
            return Task::none();
        }
        let (path, password) = (prompt.path.clone(), prompt.input.clone());
        // 对话框先保留着：如果密码不对，要靠它判断并显示“密码错误”。
        // 加载期间有遮罩挡在它上面，不会被重复点击。
        self.start_open(path, Some(password))
    }

    /// 取消输入密码，保持原来的界面不变
    pub(super) fn on_password_cancel(&mut self) -> Task<Message> {
        self.password_prompt = None;
        self.restore_status();
        Task::none()
    }

    /// Esc：依次关闭密码对话框、最近打开浮层、选区、搜索、提示条（加载中不响应）
    pub(super) fn on_escape(&mut self) -> Task<Message> {
        if self.opening.is_some() {
            return Task::none();
        }
        if self.password_prompt.is_some() {
            return self.on_password_cancel();
        }
        if self.show_recent {
            self.show_recent = false;
        } else if self.selection.is_some() {
            self.clear_selection();
        } else if !self.query.is_empty()
            || !self.matches.is_empty()
            || self.searching
            || self.searched
        {
            return self.clear_search();
        } else {
            self.toast = None;
        }
        Task::none()
    }

    /// 加载动画的节拍：仍在打开同一个文件时才继续转动
    pub(super) fn on_opening_tick(&mut self, seq: u64) -> Task<Message> {
        if self.opening.is_some() && seq == self.open_seq {
            self.opening_dots = (self.opening_dots + 1) % 4;
            Task::perform(sleep_future(400), move |_| Message::OpeningTick(seq))
        } else {
            Task::none()
        }
    }

    /// 后台打开完成：成功则切换文档；需要密码则弹出输入框；其他失败保留当前文档并提示
    pub(super) fn on_opened(
        &mut self,
        seq: u64,
        path: PathBuf,
        result: Result<DocInfo, OpenError>,
    ) -> Task<Message> {
        if seq != self.open_seq {
            return Task::none();
        }
        self.opening = None;
        match result {
            Ok(info) => {
                self.password_prompt = None;
                // 新文档：旧文档的选区和字符数据都作废
                self.clear_selection();
                self.texts.clear();
                self.text_pending.clear();
                // 切换前先保存旧文档的阅读位置
                self.remember_page();
                self.doc_id += 1;
                self.bump_gen();
                self.pages.clear();
                self.auto_fit = true;
                self.thumbs.clear();
                self.thumb_pending.clear();
                self.matches.clear();
                self.cur_match = None;
                self.searching = false;
                self.searched = false;
                self.search_seq += 1;
                self.scroll_y = 0.0;
                self.thumb_scroll_y = 0.0;
                self.current = 0;
                self.page_input = "1".into();
                self.restore_page = self.history.page_of(&path);
                self.path = Some(path.clone());

                let pages = info.sizes.len();
                self.doc = Some(info);
                self.zoom = self.fit_zoom();
                self.status = format!("共 {pages} 页");
                // 没有目录时默认显示缩略图
                if self.doc.as_ref().is_some_and(|d| d.outline.is_empty()) {
                    self.tab = Tab::Thumbnails;
                }
                // 打开成功才记入历史；并回到上次阅读的页
                self.history.touch(&path);
                self.refresh_missing();
                let first = match self.restore_page.take() {
                    Some(p) if p > 0 => self.goto_page(p),
                    _ => scrollable::scroll_to(scroll_id(), AbsoluteOffset { x: 0.0, y: 0.0 }),
                };
                Task::batch([first, self.ensure_pages(), self.ensure_thumbs()])
            }
            Err(OpenError::PasswordRequired) => {
                // 文件已加密。如果对话框已经在为这个文件显示，说明刚才的密码不对
                self.restore_status();
                let wrong = self
                    .password_prompt
                    .as_ref()
                    .is_some_and(|p| p.path == path);
                self.password_prompt = Some(PasswordPrompt {
                    path,
                    input: String::new(),
                    wrong,
                });
                text_input::focus(password_id())
            }
            Err(OpenError::Other(e)) => {
                // 打开失败：保留当前文档，只弹出提示
                self.password_prompt = None;
                self.restore_status();
                let name = file_label(&path);
                if !path.exists() {
                    self.history.remove(&path);
                    self.refresh_missing();
                    return self.show_toast(format!("文件不存在：{name}"));
                }
                self.show_toast(format!("无法打开 {name}：{e}"))
            }
        }
    }

    /// 关闭当前文档，回到欢迎页
    pub(super) fn on_close_doc(&mut self) -> Task<Message> {
        if self.doc.is_none() {
            return Task::none();
        }
        // 先保存阅读位置，再清理所有与当前文档相关的状态
        self.remember_page();
        self.open_seq += 1; // 让还在途中的“打开”结果失效
        self.opening = None;
        self.doc_id += 1;
        self.bump_gen();
        self.worker.close();
        self.clear_selection();
        self.texts.clear();
        self.text_pending.clear();
        self.doc = None;
        self.path = None;
        self.pages.clear();
        self.thumbs.clear();
        self.thumb_pending.clear();
        self.matches.clear();
        self.cur_match = None;
        self.query.clear();
        self.searching = false;
        self.searched = false;
        self.search_seq += 1;
        self.scroll_y = 0.0;
        self.thumb_scroll_y = 0.0;
        self.current = 0;
        self.page_input = "1".into();
        self.show_recent = false;
        self.status = String::new();
        self.refresh_missing();
        Task::none()
    }

    /// 接收主视图某一页的渲染结果
    pub(super) fn on_rendered(
        &mut self,
        page: usize,
        gen: u64,
        result: Result<image::Handle, String>,
    ) -> Task<Message> {
        if gen != self.gen {
            return Task::none();
        }
        self.pending.remove(&page);
        match result {
            Ok(handle) => {
                self.pages.insert(page, (handle, self.zoom));
            }
            Err(e) if e == "stale" => {}
            Err(e) => self.status = e,
        }
        Task::none()
    }

    /// 接收侧栏缩略图的渲染结果
    pub(super) fn on_thumb_rendered(
        &mut self,
        page: usize,
        doc_id: u64,
        result: Result<image::Handle, String>,
    ) -> Task<Message> {
        if doc_id != self.doc_id {
            return Task::none();
        }
        self.thumb_pending.remove(&page);
        if let Ok(handle) = result {
            self.thumbs.insert(page, handle);
        }
        Task::none()
    }
}
