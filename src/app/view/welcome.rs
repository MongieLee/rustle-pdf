//! 欢迎页与“最近打开”列表。

use iced::widget::scrollable::Direction;
use iced::widget::text::Shaping;
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, Column};
use iced::{alignment, Element, Length};

use crate::app::message::Message;
use crate::app::util::{clip_end, display_dir, file_label};
use crate::app::view::widgets::{hline, sidebar_scrollbar, tool_button};
use crate::app::App;
use crate::style;

impl App {
    pub(super) fn empty_view(&self) -> Element<'_, Message> {
        let mut card = column![
            text("Rustle").size(26).color(style::TEXT),
            text("打开一个文档开始阅读").size(14).color(style::MUTED),
            button(text("选择 PDF 文件").size(14))
                .padding([10, 24])
                .style(style::primary_button)
                .on_press(Message::OpenDialog),
            text("或将文件拖入窗口").size(12).color(style::FAINT),
        ]
        .spacing(14)
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Center);

        // 有历史记录时，在欢迎页直接列出最近文件
        if !self.history.entries().is_empty() {
            card = card.push(hline()).push(
                column![
                    text("最近打开").size(13).color(style::MUTED),
                    self.recent_list(6),
                ]
                .spacing(8)
                .width(Length::Fill),
            );
        }

        container(
            container(card)
                .width(520)
                .padding([36, 40])
                .style(style::empty_card),
        )
        .center(Length::Fill)
        .into()
    }

    /// 最近打开列表：每项显示文件名、所在目录和上次阅读页，右侧可单独删除
    pub(super) fn recent_list(&self, limit: usize) -> Element<'_, Message> {
        let entries = self.history.entries();
        if entries.is_empty() {
            return text("暂无最近打开的文件")
                .size(13)
                .color(style::FAINT)
                .into();
        }

        let rows = entries.iter().take(limit).map(|e| {
            let name = file_label(&e.path);
            let missing = self.missing.contains(&e.path);
            let dir = display_dir(&e.path);
            // 文件已丢失：名字标灰，第二行改成红色说明
            let (detail, detail_color) = if missing {
                ("文件已移动或删除".to_string(), style::DANGER)
            } else if e.page > 0 {
                (
                    format!("{dir}  ·  上次读到第 {} 页", e.page + 1),
                    style::MUTED,
                )
            } else {
                (dir, style::MUTED)
            };
            let name_color = if missing { style::FAINT } else { style::TEXT };

            let main = button(
                column![
                    text(clip_end(&name, 44))
                        .size(13)
                        .color(name_color)
                        .shaping(Shaping::Advanced),
                    text(detail)
                        .size(11)
                        .color(detail_color)
                        .shaping(Shaping::Advanced),
                ]
                .spacing(2),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(style::outline_button)
            .on_press(Message::Picked(Some(e.path.clone())));

            let remove = tool_button("×", Some(Message::RemoveRecent(e.path.clone())));
            row![main, remove]
                .spacing(2)
                .align_y(alignment::Vertical::Center)
                .into()
        });

        Column::with_children(rows)
            .spacing(2)
            .width(Length::Fill)
            .into()
    }

    /// 工具栏下拉出来的“最近打开”面板
    pub(super) fn recent_panel(&self) -> Element<'_, Message> {
        let header = row![
            text("最近打开").size(14),
            horizontal_space(),
            button(text("清空").size(12))
                .padding([4, 10])
                .style(style::ghost_button)
                .on_press_maybe(if self.history.entries().is_empty() {
                    None
                } else {
                    Some(Message::ClearRecent)
                }),
        ]
        .align_y(alignment::Vertical::Center);

        let list = scrollable(self.recent_list(20))
            .direction(Direction::Vertical(sidebar_scrollbar()))
            .style(style::scroll);

        container(column![header, hline(), list].spacing(8).padding(12))
            .width(420)
            .max_height(440)
            .style(style::empty_card)
            .into()
    }
}
