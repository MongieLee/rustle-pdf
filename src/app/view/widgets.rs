//! 视图里复用的小控件：分隔线、工具栏按钮、滚动条配置。

use iced::widget::scrollable::Scrollbar;
use iced::widget::{button, container, horizontal_space, text, vertical_space};
use iced::{alignment, Element, Length};

use crate::app::message::Message;
use crate::style;

/// 主视图滚动条：浮在内容之上
pub(super) fn scrollbar() -> Scrollbar {
    Scrollbar::new().width(10).scroller_width(8).margin(2)
}

/// 侧栏滚动条：嵌入式，和内容之间留出间距，避免文字叠在滚动条上
pub(super) fn sidebar_scrollbar() -> Scrollbar {
    Scrollbar::new()
        .width(8)
        .scroller_width(6)
        .margin(2)
        .spacing(6)
}

/// 1px 水平分隔线
pub(super) fn hline<'a>() -> Element<'a, Message> {
    container(horizontal_space())
        .width(Length::Fill)
        .height(1)
        .style(style::line)
        .into()
}

/// 1px 竖直分隔线
pub(super) fn vline<'a>() -> Element<'a, Message> {
    container(vertical_space())
        .width(1)
        .height(Length::Fill)
        .style(style::line)
        .into()
}

/// 工具栏里的小分组分隔符
pub(super) fn vdivider<'a>() -> Element<'a, Message> {
    container(horizontal_space())
        .width(1)
        .height(20)
        .style(style::line)
        .into()
}

/// 工具栏图标按钮（32x30，文字居中）
pub(super) fn tool_button<'a>(label: &'static str, msg: Option<Message>) -> Element<'a, Message> {
    button(
        text(label)
            .size(15)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center),
    )
    .width(32)
    .height(30)
    .padding(0)
    .style(style::ghost_button)
    .on_press_maybe(msg)
    .into()
}
