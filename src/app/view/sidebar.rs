//! 左侧栏：目录与缩略图。

use iced::widget::scrollable::Direction;
use iced::widget::text::Shaping;
use iced::widget::{button, column, container, image, row, scrollable, text, Column};
use iced::{alignment, Element, Length, Padding};

use crate::app::consts::{SIDEBAR_W, THUMB_GAP, THUMB_W};
use crate::app::message::{Message, Tab};
use crate::app::view::widgets::sidebar_scrollbar;
use crate::app::App;
use crate::style;

impl App {
    pub(super) fn sidebar_view(&self) -> Element<'_, Message> {
        let tab_btn = |label: &'static str, tab: Tab| {
            button(
                text(label)
                    .size(13)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding([6, 0])
            .style(style::tab_button(self.tab == tab))
            .on_press(Message::SetTab(tab))
        };
        let tabs = row![
            tab_btn("目录", Tab::Outline),
            tab_btn("缩略图", Tab::Thumbnails)
        ]
        .spacing(4);

        let content: Element<Message> = match self.tab {
            Tab::Outline => self.outline_view(),
            Tab::Thumbnails => self.thumbs_view(),
        };

        container(column![tabs, content].spacing(8).padding(8))
            .width(SIDEBAR_W)
            .height(Length::Fill)
            .style(style::sidebar)
            .into()
    }

    pub(super) fn outline_view(&self) -> Element<'_, Message> {
        let Some(doc) = &self.doc else {
            return column![].into();
        };
        if doc.outline.is_empty() {
            return container(text("此文档没有目录").size(13).color(style::FAINT))
                .padding(10)
                .into();
        }
        let items = doc.outline.iter().map(|item| {
            let title = if item.title.is_empty() {
                "(无标题)"
            } else {
                item.title.as_str()
            };
            button(text(title).size(13).shaping(Shaping::Advanced))
                .width(Length::Fill)
                .padding(Padding {
                    top: 6.0,
                    bottom: 6.0,
                    right: 8.0,
                    left: 8.0 + item.depth as f32 * 14.0,
                })
                .style(style::outline_button)
                .on_press_maybe(item.page.map(Message::GoTo))
                .into()
        });
        scrollable(Column::with_children(items).spacing(1).width(Length::Fill))
            .direction(Direction::Vertical(sidebar_scrollbar()))
            .style(style::scroll)
            .height(Length::Fill)
            .into()
    }

    pub(super) fn thumbs_view(&self) -> Element<'_, Message> {
        let Some(doc) = &self.doc else {
            return column![].into();
        };
        let cells = (0..doc.sizes.len()).map(|i| {
            let h = self.thumb_height(i);
            let img: Element<Message> = match self.thumbs.get(&i) {
                Some(handle) => image(handle.clone()).width(THUMB_W).height(h).into(),
                None => container(text(""))
                    .width(THUMB_W)
                    .height(h)
                    .style(style::thumb_placeholder)
                    .into(),
            };
            let cell = column![img, text(format!("{}", i + 1)).size(12)]
                .spacing(4)
                .align_x(alignment::Horizontal::Center);
            let btn: Element<Message> = button(cell)
                .padding(4)
                .style(style::thumb_button(i == self.current))
                .on_press(Message::GoTo(i))
                .into();
            // 每个单元格用固定高度容器包裹，保证与 thumb_tops() 的计算一致
            let wrapped: Element<Message> = container(btn)
                .height(self.thumb_cell_height(i))
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .into();
            wrapped
        });

        scrollable(
            Column::with_children(cells)
                .spacing(THUMB_GAP)
                .padding(Padding {
                    top: THUMB_GAP,
                    bottom: THUMB_GAP,
                    left: 0.0,
                    right: 0.0,
                })
                .width(Length::Fill),
        )
        .on_scroll(Message::ThumbScrolled)
        .direction(Direction::Vertical(sidebar_scrollbar()))
        .style(style::scroll)
        .height(Length::Fill)
        .into()
    }
}
