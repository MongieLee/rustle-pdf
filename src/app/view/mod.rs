//! 视图：把工具栏、侧栏、阅读区与各种浮层叠在一起。

mod overlays;
mod pages;
mod sidebar;
mod toolbar;
mod welcome;
mod widgets;

use iced::widget::{column, container, horizontal_space, mouse_area, row, Stack};
use iced::{Element, Length, Padding};

use crate::app::consts::TOOLBAR_H;
use crate::app::message::Message;
use crate::app::view::widgets::{hline, vline};
use crate::app::App;

impl App {
    pub(super) fn view(&self) -> Element<'_, Message> {
        let body: Element<Message> = if self.doc.is_some() {
            let mut r = row![];
            if self.sidebar {
                r = r.push(self.sidebar_view()).push(vline());
            }
            r.push(self.pages_view()).into()
        } else {
            self.empty_view()
        };

        let main_view = column![self.toolbar(), hline(), body, hline(), self.status_bar()];

        let mut layers: Vec<Element<Message>> = vec![main_view.into()];

        // “最近打开”浮层：点击浮层外任意位置关闭；点击面板空白处不关闭
        if self.show_recent {
            let dismiss = mouse_area(
                container(horizontal_space())
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .on_press(Message::CloseRecent);
            let panel = mouse_area(self.recent_panel()).on_press(Message::Noop);
            let positioned = container(panel).padding(Padding {
                top: TOOLBAR_H + 6.0,
                left: 12.0,
                right: 0.0,
                bottom: 0.0,
            });
            layers.push(dismiss.into());
            layers.push(positioned.into());
        }

        // 提示条：显示在窗口顶部居中，不遮挡其余区域的点击
        if let Some((_, message)) = &self.toast {
            layers.push(self.toast_view(message));
        }

        // 密码对话框：打开加密文件时出现，盖在阅读区之上
        if let Some(prompt) = &self.password_prompt {
            layers.push(self.password_view(prompt));
        }

        // 加载提示：盖住整个窗口，加载期间不响应其他点击
        if let Some(name) = &self.opening {
            layers.push(self.opening_view(name));
        }

        // 最外层始终是 Stack（哪怕只有一层）。如果有浮层时才换成 Stack，
        // iced 会因为根控件类型变化而重建整棵控件树，滚动位置就丢了。
        Stack::with_children(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
