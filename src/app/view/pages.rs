//! 阅读区：连续滚动的页面（单页 / 双页），以及每页的覆盖层（文字选择、搜索高亮）。

use iced::widget::scrollable::Direction;
use iced::widget::{
    canvas, column, container, horizontal_space, image, scrollable, stack, text, vertical_space,
    Column, Row,
};
use iced::{
    alignment, event, mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme,
};

use crate::app::consts::{scroll_id, BASE, GAP, PAD, SIDEBAR_W};
use crate::app::message::Message;
use crate::app::view::widgets::scrollbar;
use crate::app::App;
use crate::style;

impl App {
    pub(super) fn pages_view(&self) -> Element<'_, Message> {
        let Some(doc) = &self.doc else {
            return column![].into();
        };
        let n = doc.sizes.len();
        let rows = self.row_ranges();
        let sidebar = if self.sidebar { SIDEBAR_W } else { 0.0 };

        // 一排的宽度：双页模式下单独成排的页用等宽空白补位，保持左右对齐
        let row_width = |&(s, e): &(usize, usize)| -> f32 {
            let w0 = self.page_size(s).0;
            if e - s == 2 {
                w0 + GAP + self.page_size(s + 1).0
            } else if self.double {
                2.0 * w0 + GAP
            } else {
                w0
            }
        };
        let max_w = rows.iter().map(row_width).fold(0.0_f32, f32::max);
        let content_w = (max_w + 2.0 * PAD).max(self.win.width - sidebar - 16.0);

        // 只为视口附近的排构建控件，其余用固定高度的空白占位，
        // 这样 700+ 页的文档每次刷新界面也只处理十来个控件
        let (tops, hs, total) = self.layout();
        let (first, last) = Self::visible_range(&tops, &hs, self.scroll_y, self.view_h);
        let row_of = |p: usize| rows.iter().position(|&(s, e)| p >= s && p < e).unwrap_or(0);
        let lo_row = row_of(first).saturating_sub(3);
        let hi_row = (row_of(last.max(1) - 1) + 1 + 3)
            .min(rows.len())
            .max(lo_row);

        let mut children: Vec<Element<Message>> = Vec::with_capacity(hi_row - lo_row + 2);

        // 顶部占位：Column 的 padding 和 spacing 已经提供 PAD 与 GAP
        if lo_row > 0 {
            let h = (tops[rows[lo_row].0] - PAD - GAP).max(0.0);
            children.push(vertical_space().height(h).into());
        }

        for &(start, end) in &rows[lo_row..hi_row] {
            let mut cards: Vec<Element<Message>> = Vec::with_capacity(2);
            for i in start..end {
                cards.push(self.page_card(i));
            }

            let row_el: Element<Message> = if end - start == 1 && self.double {
                // 单独成排的页：用等宽空白补位。封面放右侧（书籍跨页），末页放左侧
                let blank: Element<Message> =
                    horizontal_space().width(self.page_size(start).0).into();
                let card = cards.pop().expect("one card");
                let items = if start == 0 && self.cover_alone {
                    vec![blank, card]
                } else {
                    vec![card, blank]
                };
                Row::with_children(items)
                    .spacing(GAP)
                    .align_y(alignment::Vertical::Top)
                    .into()
            } else {
                Row::with_children(cards)
                    .spacing(GAP)
                    .align_y(alignment::Vertical::Top)
                    .into()
            };
            children.push(row_el);
        }

        // 底部占位：从第 hi_row 排顶部到最后一排底部
        if hi_row < rows.len() {
            let h = (total - PAD - tops[rows[hi_row].0]).max(0.0);
            children.push(vertical_space().height(h).into());
        }
        let _ = n;

        scrollable(
            Column::with_children(children)
                .spacing(GAP)
                .padding(PAD)
                .align_x(alignment::Horizontal::Center)
                .width(content_w),
        )
        .id(scroll_id())
        .direction(Direction::Both {
            vertical: scrollbar(),
            horizontal: scrollbar(),
        })
        .style(style::scroll)
        .on_scroll(Message::Scrolled)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    /// 单个页面卡片：白底 + 细边框 + 柔和投影，已渲染则显示图片，否则显示占位
    pub(super) fn page_card(&self, i: usize) -> Element<'_, Message> {
        let (w, h) = self.page_size(i);
        let inner: Element<Message> = match self.pages.get(&i) {
            Some((handle, _)) => image(handle.clone()).width(w).height(h).into(),
            None => container(text("加载中…").size(13).color(style::FAINT))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center)
                .into(),
        };

        let rects: Vec<(Rectangle, bool)> = self
            .matches
            .iter()
            .enumerate()
            .filter(|(_, m)| m.page == i)
            .flat_map(|(idx, m)| {
                let cur = self.cur_match == Some(idx);
                m.rects.iter().map(move |r| {
                    (
                        Rectangle::new(Point::new(r[0], r[1]), Size::new(r[2], r[3])),
                        cur,
                    )
                })
            })
            .collect();

        // 覆盖层始终存在：接收鼠标（选择文字），并绘制搜索高亮和选区
        let overlay = canvas(PageOverlay {
            page: i,
            scale: self.zoom * BASE,
            matches: rects,
            selection: self.selection_rects(i),
            selecting: self.selecting,
        })
        .width(Length::Fill)
        .height(Length::Fill);
        let content: Element<Message> = stack![inner, overlay].width(w).height(h).into();

        container(content)
            .width(w)
            .height(h)
            .style(style::page_card)
            .into()
    }

    /// 这一页上被选中的区域（PDF 点，页面左上角为原点）
    fn selection_rects(&self, page: usize) -> Vec<Rectangle> {
        let (Some(sel), Some(text)) = (&self.selection, self.texts.get(&page)) else {
            return Vec::new();
        };
        let Some((from, to)) = sel.range_on_page(page, text.chars.len()) else {
            return Vec::new();
        };
        text.rects(from, to)
            .into_iter()
            .map(|r| Rectangle::new(Point::new(r[0], r[1]), Size::new(r[2], r[3])))
            .collect()
    }
}

/// 页面覆盖层：接收鼠标事件来选择文字，并绘制搜索高亮与选区。
/// 矩形的单位是 PDF 点，`scale` 把点换算成逻辑像素。
struct PageOverlay {
    page: usize,
    scale: f32,
    /// 搜索命中（矩形, 是否当前命中）
    matches: Vec<(Rectangle, bool)>,
    /// 选中文字的矩形
    selection: Vec<Rectangle>,
    /// 是否正在拖选：只有这时才上报鼠标移动，平时不产生多余消息
    selecting: bool,
}

impl canvas::Program<Message> for PageOverlay {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(p) = cursor.position_in(bounds) {
                    return (
                        event::Status::Captured,
                        Some(Message::SelStart {
                            page: self.page,
                            x: p.x / self.scale,
                            y: p.y / self.scale,
                        }),
                    );
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) if self.selecting => {
                if let Some(p) = cursor.position_in(bounds) {
                    return (
                        event::Status::Captured,
                        Some(Message::SelMove {
                            page: self.page,
                            x: p.x / self.scale,
                            y: p.y / self.scale,
                        }),
                    );
                }
            }
            _ => {}
        }
        (event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        // 鼠标在页面上时显示文本光标，提示可以选择文字
        if cursor.is_over(bounds) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // 选区在下层，搜索高亮在上层
        let selection_color = Color::from_rgba(0.20, 0.45, 0.95, 0.30);
        for r in &self.selection {
            frame.fill_rectangle(
                Point::new(r.x * self.scale, r.y * self.scale),
                Size::new(r.width * self.scale, r.height * self.scale),
                selection_color,
            );
        }

        for (r, current) in &self.matches {
            let color = if *current {
                Color::from_rgba(1.0, 0.55, 0.0, 0.5)
            } else {
                Color::from_rgba(1.0, 0.9, 0.0, 0.4)
            };
            frame.fill_rectangle(
                Point::new(r.x * self.scale, r.y * self.scale),
                Size::new(r.width * self.scale, r.height * self.scale),
                color,
            );
        }
        vec![frame.into_geometry()]
    }
}
