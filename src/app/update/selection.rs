//! 文本选择与复制：拖选、双击选词、三击选行、⌘C 复制。

use std::time::{Duration, Instant};

use iced::{Point, Task};

use crate::app::message::Message;
use crate::app::selection::Selection;
use crate::app::App;
use crate::pdf::PageText;
use std::sync::Arc;

/// 按下位置离最近的字符超过这个距离（的平方，纵向加权）就当作点在空白处
const MAX_HIT_DIST_SQ: f32 = 1600.0;
/// 两次按下间隔小于它，且位置接近，才算连击
const MULTI_CLICK: Duration = Duration::from_millis(400);

impl App {
    /// 在页面上按下鼠标：开始选择。单击从该字符开始，双击选词，三击选整行。
    pub(super) fn on_sel_start(&mut self, page: usize, x: f32, y: f32) -> Task<Message> {
        // 判断是第几击：同一页、位置接近、间隔够短就累加，三击之后回到单击
        let now = Instant::now();
        self.click_count = match self.last_click {
            Some((t, p, last))
                if p == page
                    && now.duration_since(t) < MULTI_CLICK
                    && (last.x - x).abs() < 6.0
                    && (last.y - y).abs() < 6.0 =>
            {
                self.click_count % 3 + 1
            }
            _ => 1,
        };
        self.last_click = Some((now, page, Point::new(x, y)));

        // 字符数据还没加载好（刚滚动到这一页）：忽略这次按下
        let Some(text) = self.texts.get(&page).cloned() else {
            return Task::none();
        };

        match text.hit_test(x, y) {
            Some((idx, dist)) if dist <= MAX_HIT_DIST_SQ => {
                let (from, to) = match self.click_count {
                    2 => text.word_range(idx),
                    3 => text.line_range(idx),
                    _ => (idx, idx),
                };
                self.selection = Some(Selection {
                    anchor: (page, from),
                    focus: (page, to),
                });
                self.sel_origin = Some(((page, from), (page, to)));
                self.selecting = true;
            }
            // 点在空白处：取消选择
            _ => self.clear_selection(),
        }
        Task::none()
    }

    /// 拖选时鼠标移动：以起点范围为基准，向鼠标所在的位置延伸。
    /// 单击按字符，双击按词，三击按行；鼠标还在起点范围内时选区保持不变。
    pub(super) fn on_sel_move(&mut self, page: usize, x: f32, y: f32) -> Task<Message> {
        if !self.selecting {
            return Task::none();
        }
        let Some(origin) = self.sel_origin else {
            return Task::none();
        };
        let Some(text) = self.texts.get(&page) else {
            return Task::none();
        };
        let Some((idx, _)) = text.hit_test(x, y) else {
            return Task::none();
        };
        // 鼠标下的那个字符 / 词 / 行
        let (lo, hi) = match self.click_count {
            2 => text.word_range(idx),
            3 => text.line_range(idx),
            _ => (idx, idx),
        };
        self.selection = Some(Selection::extended(
            origin,
            (page, idx),
            ((page, lo), (page, hi)),
        ));
        Task::none()
    }

    /// 松开鼠标：结束拖选。只是单击（没拖动）的话不留下选区。
    pub(super) fn on_sel_end(&mut self) -> Task<Message> {
        if !self.selecting {
            return Task::none();
        }
        self.selecting = false;
        if self.click_count <= 1 && self.selection.is_some_and(|s| s.is_collapsed()) {
            self.selection = None;
        }
        Task::none()
    }

    /// 取消选择
    pub(super) fn clear_selection(&mut self) {
        self.selection = None;
        self.selecting = false;
        self.sel_origin = None;
        self.last_click = None;
        self.click_count = 0;
    }

    /// 后台返回了一页的字符数据
    pub(super) fn on_text_loaded(
        &mut self,
        page: usize,
        doc_id: u64,
        result: Result<Arc<PageText>, String>,
    ) -> Task<Message> {
        if doc_id != self.doc_id {
            return Task::none();
        }
        self.text_pending.remove(&page);
        if let Ok(text) = result {
            self.texts.insert(page, text);
        }
        Task::none()
    }

    /// ⌘C：让后台线程取出选区的文字（选区可能跨很多页，不在界面缓存里）
    pub(super) fn on_copy(&mut self) -> Task<Message> {
        let Some(sel) = self.selection else {
            return Task::none();
        };
        let (start, end) = sel.ordered();
        let fut = self.worker.selection_text(start, end);
        Task::perform(fut, Message::CopyReady)
    }

    /// 文字取回来了：写入剪贴板
    pub(super) fn on_copy_ready(&mut self, result: Result<String, String>) -> Task<Message> {
        match result {
            Ok(text) if !text.is_empty() => {
                self.status = format!("已复制 {} 个字符", text.chars().count());
                iced::clipboard::write(text)
            }
            Ok(_) => {
                self.status = "选中的区域没有可复制的文字".into();
                Task::none()
            }
            Err(e) => self.show_toast(format!("复制失败：{e}")),
        }
    }
}
