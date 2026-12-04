//! 状态变更与后台任务调度：按需渲染、滚动 / 跳页 / 缩放、提示条、阅读位置记忆。

use std::sync::Arc;

use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::{image, scrollable};
use iced::Task;

use crate::app::consts::{scroll_id, BASE, MAX_RENDER_PX, PAD, RENDER_DPR, THUMB_W};
use crate::app::message::{Message, Tab};
use crate::app::util::sleep_future;
use crate::app::App;
use crate::pdf::{Kind, NO_GEN};

impl App {
    /// 缩放变化时调用：旧图保留（拉伸显示），等新图渲染好后再替换，避免闪烁
    pub(super) fn bump_gen(&mut self) {
        self.gen += 1;
        self.worker.set_gen(self.gen);
        self.pending.clear();
    }

    /// 为可见页（以及前后各一页）发起渲染，并清理远离视口的缓存
    pub(super) fn ensure_pages(&mut self) -> Task<Message> {
        let (tops, hs, _) = self.layout();
        let n = tops.len();
        if n == 0 {
            return Task::none();
        }
        let (first, last) = Self::visible_range(&tops, &hs, self.scroll_y, self.view_h);
        // 双页模式一排有两页，预加载的余量也相应加大
        let margin = if self.double { 2 } else { 1 };
        let lo = first.saturating_sub(margin);
        let hi = (last + margin).min(n);

        let keep_lo = lo.saturating_sub(3);
        let keep_hi = (hi + 3).min(n);
        self.pages.retain(|&i, _| i >= keep_lo && i < keep_hi);
        self.texts.retain(|&i, _| i >= keep_lo && i < keep_hi);
        // 告诉后台线程：范围外的排队请求不用再渲染了
        self.worker.set_range(Kind::Page, lo, hi);

        let mut tasks = Vec::new();
        for i in lo..hi {
            // 字符数据（选择与高亮用）和渲染分开请求，每页只取一次
            if !self.texts.contains_key(&i) && self.text_pending.insert(i) {
                let doc_id = self.doc_id;
                let fut = self.worker.page_text(i);
                tasks.push(Task::perform(
                    async move { fut.await.map(Arc::new) },
                    move |result| Message::TextLoaded {
                        page: i,
                        doc_id,
                        result,
                    },
                ));
            }

            // 已有的图如果是按当前缩放渲染的就不用重渲；否则（缩放过）重新渲染
            let up_to_date = self
                .pages
                .get(&i)
                .is_some_and(|(_, z)| (z - self.zoom).abs() < 1e-4);
            if up_to_date || !self.pending.insert(i) {
                continue;
            }
            let (w, _) = self.page_size(i);
            let px = ((w * RENDER_DPR) as u32).clamp(64, MAX_RENDER_PX);
            let gen = self.gen;
            let fut = self.worker.render(i, px, gen, Kind::Page);
            tasks.push(Task::perform(
                async move {
                    fut.await
                        .map(|p| image::Handle::from_rgba(p.width, p.height, p.pixels))
                },
                move |result| Message::Rendered {
                    page: i,
                    gen,
                    result,
                },
            ));
        }
        Task::batch(tasks)
    }

    pub(super) fn ensure_thumbs(&mut self) -> Task<Message> {
        if !self.sidebar || self.tab != Tab::Thumbnails {
            return Task::none();
        }
        let tops = self.thumb_tops();
        let hs: Vec<f32> = (0..tops.len()).map(|i| self.thumb_cell_height(i)).collect();
        let (first, last) = Self::visible_range(&tops, &hs, self.thumb_scroll_y, self.thumb_view_h);
        let lo = first.saturating_sub(2);
        let hi = (last + 2).min(tops.len());

        self.thumbs.retain(|&i, _| i + 8 >= lo && i < hi + 8);
        self.worker.set_range(Kind::Thumb, lo, hi);

        let mut tasks = Vec::new();
        for i in lo..hi {
            if self.thumbs.contains_key(&i) || !self.thumb_pending.insert(i) {
                continue;
            }
            let doc_id = self.doc_id;
            let fut = self
                .worker
                .render(i, (THUMB_W * RENDER_DPR) as u32, NO_GEN, Kind::Thumb);
            tasks.push(Task::perform(
                async move {
                    fut.await
                        .map(|p| image::Handle::from_rgba(p.width, p.height, p.pixels))
                },
                move |result| Message::ThumbRendered {
                    page: i,
                    doc_id,
                    result,
                },
            ));
        }
        Task::batch(tasks)
    }

    pub(super) fn scroll_to_y(&mut self, y: f32) -> Task<Message> {
        let y = y.max(0.0);
        self.scroll_y = y;
        Task::batch([
            scrollable::scroll_to(scroll_id(), AbsoluteOffset { x: 0.0, y }),
            self.ensure_pages(),
        ])
    }

    /// 重新检查历史里的文件是否还在（打开列表、历史变化时调用，避免每帧做磁盘访问）
    pub(super) fn refresh_missing(&mut self) {
        self.missing = self
            .history
            .entries()
            .iter()
            .filter(|e| !e.path.exists())
            .map(|e| e.path.clone())
            .collect();
    }

    /// 状态栏恢复成当前文档的信息
    pub(super) fn restore_status(&mut self) {
        self.status = self
            .doc
            .as_ref()
            .map_or(String::new(), |d| format!("共 {} 页", d.sizes.len()));
    }

    /// 弹出提示条，几秒后自动消失；点击 × 也可以立刻关掉
    pub(super) fn show_toast(&mut self, text: impl Into<String>) -> Task<Message> {
        self.toast_seq += 1;
        let seq = self.toast_seq;
        self.toast = Some((seq, text.into()));

        // 没有异步运行时可用的定时器，这里用一个休眠线程 + oneshot 实现
        Task::perform(sleep_future(5000), move |_| Message::ToastExpired(seq))
    }

    /// 把当前阅读页记入历史，下次打开同一文件时恢复
    pub(super) fn remember_page(&mut self) {
        if self.doc.is_none() {
            return;
        }
        if let Some(path) = self.path.clone() {
            self.history.set_page(&path, self.current);
        }
    }

    pub(super) fn goto_page(&mut self, page: usize) -> Task<Message> {
        let (tops, _, _) = self.layout();
        if tops.is_empty() {
            return Task::none();
        }
        let page = page.min(tops.len() - 1);
        self.current = page;
        self.page_input = (page + 1).to_string();
        self.remember_page();
        self.scroll_to_y(tops[page] - PAD)
    }

    pub(super) fn goto_match(&mut self, idx: usize) -> Task<Message> {
        let Some(m) = self.matches.get(idx) else {
            return Task::none();
        };
        self.cur_match = Some(idx);
        let (tops, _, _) = self.layout();
        let page = m.page;
        let y_in_page = m.rects.first().map_or(0.0, |r| r[1]) * self.zoom * BASE;
        self.current = page;
        self.page_input = (page + 1).to_string();
        self.remember_page();
        self.status = format!("匹配 {}/{}", idx + 1, self.matches.len());
        self.scroll_to_y(tops[page] + y_in_page - self.view_h / 3.0)
    }

    pub(super) fn set_zoom(&mut self, zoom: f32) -> Task<Message> {
        if self.doc.is_none() {
            return Task::none();
        }
        let zoom = zoom.clamp(0.25, 6.0);
        if (zoom - self.zoom).abs() < f32::EPSILON {
            return Task::none();
        }
        let ratio = zoom / self.zoom;
        self.zoom = zoom;
        self.bump_gen();
        let y = self.scroll_y * ratio;
        self.scroll_to_y(y)
    }
}
