//! 导航相关的消息处理：滚动、窗口缩放、缩放比例、翻页、版面切换。

use iced::widget::scrollable::Viewport;
use iced::{Size, Task};

use crate::app::consts::TOOLBAR_H;
use crate::app::message::Message;
use crate::app::App;

impl App {
    /// 主视图滚动：更新当前页，并按需加载附近的页面
    pub(super) fn on_scrolled(&mut self, vp: Viewport) -> Task<Message> {
        self.scroll_y = vp.absolute_offset().y;
        self.view_h = vp.bounds().height;
        let (tops, hs, _) = self.layout();
        if let Some(i) = (0..tops.len()).find(|&i| tops[i] + hs[i] > self.scroll_y + 40.0) {
            if i != self.current {
                self.current = i;
                self.page_input = (i + 1).to_string();
                self.remember_page();
            }
        }
        self.ensure_pages()
    }

    /// 侧栏缩略图滚动
    pub(super) fn on_thumb_scrolled(&mut self, vp: Viewport) -> Task<Message> {
        self.thumb_scroll_y = vp.absolute_offset().y;
        self.thumb_view_h = vp.bounds().height;
        self.ensure_thumbs()
    }

    /// 窗口大小变化
    pub(super) fn on_resized(&mut self, size: Size) -> Task<Message> {
        self.win = size;
        self.view_h = (size.height - TOOLBAR_H - 30.0).max(100.0);
        self.thumb_view_h = self.view_h;

        let mut tasks = Vec::new();
        // 自动适应宽度：窗口变化时跟着重算缩放（变化很小时忽略，避免频繁重渲）
        if self.auto_fit && self.doc.is_some() {
            let z = self.fit_zoom();
            if (z - self.zoom).abs() > 0.002 {
                tasks.push(self.set_zoom(z));
            }
        }
        tasks.push(self.ensure_pages());
        tasks.push(self.ensure_thumbs());
        Task::batch(tasks)
    }

    pub(super) fn zoom_in(&mut self) -> Task<Message> {
        self.auto_fit = false;
        self.set_zoom(self.zoom * 1.2)
    }

    pub(super) fn zoom_out(&mut self) -> Task<Message> {
        self.auto_fit = false;
        self.set_zoom(self.zoom / 1.2)
    }

    pub(super) fn fit_width(&mut self) -> Task<Message> {
        self.auto_fit = true;
        let z = self.fit_zoom();
        self.set_zoom(z)
    }

    /// 上一页；双页模式按“排”翻页，跳到上一排的第一页
    pub(super) fn prev_page(&mut self) -> Task<Message> {
        let rows = self.row_ranges();
        let target = rows
            .iter()
            .position(|&(s, e)| self.current >= s && self.current < e)
            .and_then(|r| r.checked_sub(1))
            .map_or(self.current, |r| rows[r].0);
        self.goto_page(target)
    }

    /// 下一页；双页模式按“排”翻页
    pub(super) fn next_page(&mut self) -> Task<Message> {
        let rows = self.row_ranges();
        let target = rows
            .iter()
            .position(|&(s, e)| self.current >= s && self.current < e)
            .and_then(|r| rows.get(r + 1))
            .map_or(self.current, |&(s, _)| s);
        self.goto_page(target)
    }

    /// 页码输入框回车
    pub(super) fn on_page_submit(&mut self) -> Task<Message> {
        match self.page_input.trim().parse::<usize>() {
            Ok(n) if n >= 1 => self.goto_page(n - 1),
            _ => {
                self.page_input = (self.current + 1).to_string();
                Task::none()
            }
        }
    }

    /// 单页 / 双页切换
    pub(super) fn toggle_double(&mut self) -> Task<Message> {
        if self.doc.is_none() {
            return Task::none();
        }
        self.double = !self.double;
        self.auto_fit = true;
        // 切换后按新模式重新适应宽度，并保持在当前页
        self.zoom = self.fit_zoom();
        self.bump_gen();
        let page = self.current;
        Task::batch([self.goto_page(page), self.ensure_pages()])
    }

    /// 双页模式下封面是否单独成排
    pub(super) fn toggle_cover(&mut self) -> Task<Message> {
        self.cover_alone = !self.cover_alone;
        let page = self.current;
        self.goto_page(page)
    }

    /// 开合侧栏
    pub(super) fn toggle_sidebar(&mut self) -> Task<Message> {
        self.sidebar = !self.sidebar;
        // 侧栏开合会改变可用宽度，自动适应时同步调整缩放
        let fit = if self.auto_fit && self.doc.is_some() {
            self.set_zoom(self.fit_zoom())
        } else {
            Task::none()
        };
        Task::batch([fit, self.ensure_thumbs()])
    }
}
