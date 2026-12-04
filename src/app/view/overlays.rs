//! 浮层：加载提示、密码对话框与错误提示条。

use iced::widget::text::Shaping;
use iced::widget::{
    button, column, container, horizontal_space, mouse_area, row, text, text_input,
};
use iced::{alignment, Color, Element, Length, Padding};

use crate::app::consts::{password_id, TOOLBAR_H};
use crate::app::message::Message;
use crate::app::util::{clip_end, file_label};
use crate::app::{App, PasswordPrompt};
use crate::style;

impl App {
    /// 打开加密文件时的密码对话框：模态，Esc 或“取消”关闭，回车或“打开”提交
    pub(super) fn password_view<'a>(&'a self, prompt: &'a PasswordPrompt) -> Element<'a, Message> {
        let name = file_label(&prompt.path);
        let can_submit = !prompt.input.is_empty();

        let mut body = column![
            text("此文档需要密码").size(16),
            text(clip_end(&name, 44))
                .size(12)
                .color(style::MUTED)
                .shaping(Shaping::Advanced),
            text_input("输入密码", &prompt.input)
                .id(password_id())
                .secure(true)
                .on_input(Message::PasswordInput)
                .on_submit(Message::PasswordSubmit)
                .padding([8, 10])
                .size(14)
                .width(Length::Fill)
                .style(style::input),
        ]
        .spacing(10);

        if prompt.wrong {
            body = body.push(text("密码不正确，请重试").size(12).color(style::DANGER));
        }

        let buttons = row![
            horizontal_space(),
            button(text("取消").size(13))
                .padding([7, 16])
                .style(style::ghost_button)
                .on_press(Message::PasswordCancel),
            button(text("打开").size(13))
                .padding([7, 20])
                .style(style::primary_button)
                .on_press_maybe(can_submit.then_some(Message::PasswordSubmit)),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center);

        let card = container(body.push(buttons).spacing(14))
            .width(380)
            .padding(24)
            .style(style::empty_card);

        // 遮罩吞掉点击，对话框期间不能操作下面的界面
        mouse_area(container(card).center(Length::Fill).style(style::scrim))
            .on_press(Message::Noop)
            .into()
    }

    pub(super) fn opening_view<'a>(&'a self, name: &'a str) -> Element<'a, Message> {
        let dots = ".".repeat(self.opening_dots);
        let card = container(
            column![
                row![
                    text("正在打开").size(15),
                    // 固定宽度，避免点数变化时卡片宽度抖动
                    text(dots).size(15).width(24),
                ]
                .align_y(alignment::Vertical::Center),
                text(clip_end(name, 40))
                    .size(12)
                    .color(style::MUTED)
                    .shaping(Shaping::Advanced),
            ]
            .spacing(6)
            .align_x(alignment::Horizontal::Center),
        )
        .padding([20, 36])
        .style(style::empty_card);

        mouse_area(container(card).center(Length::Fill).style(style::scrim))
            .on_press(Message::Noop)
            .into()
    }

    pub(super) fn toast_view<'a>(&'a self, message: &'a str) -> Element<'a, Message> {
        let bubble = container(
            row![
                container(horizontal_space())
                    .width(8)
                    .height(8)
                    .style(style::danger_dot),
                text(message)
                    .size(13)
                    .color(Color::WHITE)
                    .shaping(Shaping::Advanced),
                button(text("×").size(15).color(Color::from_rgb(0.78, 0.82, 0.88)))
                    .padding([0, 6])
                    .style(style::toast_close)
                    .on_press(Message::DismissToast),
            ]
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        )
        .padding([10, 14])
        .max_width(560)
        .style(style::toast);

        container(bubble)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .padding(Padding {
                top: TOOLBAR_H + 14.0,
                left: 12.0,
                right: 12.0,
                bottom: 0.0,
            })
            .into()
    }
}
