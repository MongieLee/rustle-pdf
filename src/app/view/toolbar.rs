//! 顶部工具栏与底部状态栏。

use iced::widget::{button, container, horizontal_space, row, text, text_input};
use iced::{alignment, Element, Length};

use crate::app::consts::{search_id, TOOLBAR_H};
use crate::app::message::Message;
use crate::app::view::widgets::{tool_button, vdivider};
use crate::app::App;
use crate::style;

impl App {
    pub(super) fn toolbar(&self) -> Element<'_, Message> {
        let has_doc = self.doc.is_some();
        let total = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        let on = |m: Message| if has_doc { Some(m) } else { None };
        let has_matches = !self.matches.is_empty() && !self.searching;
        let has_search =
            !self.query.is_empty() || !self.matches.is_empty() || self.searching || self.searched;

        let match_label = if self.searching {
            "搜索中...".to_string()
        } else {
            match (self.cur_match, self.matches.len()) {
                (_, 0) if self.searched => "无结果".to_string(),
                (_, 0) => String::new(),
                (Some(i), n) => format!("{}/{}", i + 1, n),
                (None, n) => format!("{n} 项"),
            }
        };

        let open = button(text("打开").size(13))
            .padding([6, 16])
            .style(style::primary_button)
            .on_press(Message::OpenDialog);

        let recent = button(text("最近").size(13))
            .padding([6, 12])
            .style(style::tab_button(self.show_recent))
            .on_press(Message::ToggleRecent);

        // 还没打开文档时，页码、缩放、搜索等控件都没有意义，只保留“打开”和“最近”
        if !has_doc {
            return container(
                row![open, recent]
                    .spacing(12)
                    .align_y(alignment::Vertical::Center),
            )
            .padding([0, 14])
            .height(TOOLBAR_H)
            .width(Length::Fill)
            .align_y(alignment::Vertical::Center)
            .style(style::bar)
            .into();
        }

        let close = button(text("关闭").size(13))
            .padding([6, 12])
            .style(style::ghost_button)
            .on_press_maybe(on(Message::CloseDoc));

        let sidebar_toggle = button(text("侧栏").size(13))
            .padding([6, 12])
            .style(style::tab_button(self.sidebar))
            .on_press_maybe(on(Message::ToggleSidebar));

        let page_nav = row![
            tool_button("‹", on(Message::PrevPage)),
            text_input("1", &self.page_input)
                .on_input(Message::PageInput)
                .on_submit(Message::PageSubmit)
                .width(48)
                .padding([5, 6])
                .size(13)
                .align_x(alignment::Horizontal::Center)
                .style(style::input),
            text(format!("/ {total}")).size(13).color(style::MUTED),
            tool_button("›", on(Message::NextPage)),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center);

        let zoom = container(
            row![
                tool_button("－", on(Message::ZoomOut)),
                text(format!("{:.0}%", self.zoom * 100.0))
                    .size(13)
                    .width(52)
                    .align_x(alignment::Horizontal::Center),
                tool_button("＋", on(Message::ZoomIn)),
            ]
            .align_y(alignment::Vertical::Center),
        )
        .padding(2)
        .style(style::pill);

        let fit = button(text("适应宽度").size(13))
            .padding([6, 12])
            .style(style::tab_button(self.auto_fit))
            .on_press_maybe(on(Message::FitWidth));

        let double = button(text("双页").size(13))
            .padding([6, 12])
            .style(style::tab_button(self.double))
            .on_press_maybe(on(Message::ToggleDouble));

        // 封面单页只在双页模式下有意义
        let cover: Element<Message> = if self.double {
            button(text("封面单页").size(13))
                .padding([6, 12])
                .style(style::tab_button(self.cover_alone))
                .on_press(Message::ToggleCover)
                .into()
        } else {
            horizontal_space().width(0).into()
        };

        let badge: Element<Message> = if match_label.is_empty() {
            horizontal_space().width(0).into()
        } else {
            let color = if self.searching || self.matches.is_empty() {
                style::MUTED
            } else {
                style::ACCENT_HOVER
            };
            container(text(match_label).size(12).color(color))
                .padding([3, 9])
                .style(style::badge)
                .into()
        };

        let clear_search: Element<Message> = if has_search {
            tool_button("×", Some(Message::ClearSearch))
        } else {
            horizontal_space().width(0).into()
        };

        let search = row![
            text_input("搜索文档 (⌘F)", &self.query)
                .id(search_id())
                .on_input(Message::QueryInput)
                .on_submit(Message::SearchSubmit)
                .width(200)
                .padding([6, 10])
                .size(13)
                .style(style::input),
            badge,
            tool_button(
                "↑",
                if has_matches {
                    Some(Message::PrevMatch)
                } else {
                    None
                }
            ),
            tool_button(
                "↓",
                if has_matches {
                    Some(Message::NextMatch)
                } else {
                    None
                }
            ),
            clear_search,
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center);

        container(
            row![
                open,
                recent,
                close,
                sidebar_toggle,
                vdivider(),
                page_nav,
                vdivider(),
                zoom,
                fit,
                vdivider(),
                double,
                cover,
                horizontal_space(),
                search,
            ]
            .spacing(12)
            .align_y(alignment::Vertical::Center),
        )
        .padding([0, 14])
        .height(TOOLBAR_H)
        .width(Length::Fill)
        .align_y(alignment::Vertical::Center)
        .style(style::bar)
        .into()
    }

    pub(super) fn status_bar(&self) -> Element<'_, Message> {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        container(
            row![
                text(name).size(12).color(style::MUTED),
                horizontal_space(),
                text(&self.status).size(12).color(style::MUTED),
            ]
            .spacing(12),
        )
        .padding([5, 14])
        .width(Length::Fill)
        .style(style::bar)
        .into()
    }
}
