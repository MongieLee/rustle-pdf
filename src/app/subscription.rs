//! 键盘快捷键、窗口事件与文件拖入。

use iced::keyboard::key::Named;
use iced::keyboard::Key;
use iced::{event, keyboard, mouse, window, Event, Subscription};

use crate::app::message::Message;
use crate::app::App;

impl App {
    pub(super) fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            keyboard::on_key_press(|key, modifiers| match key.as_ref() {
                Key::Character("o") if modifiers.command() => Some(Message::OpenDialog),
                Key::Character("w") if modifiers.command() => Some(Message::CloseDoc),
                Key::Character("f") if modifiers.command() => Some(Message::FocusSearch),
                Key::Character("c") if modifiers.command() => Some(Message::Copy),
                Key::Character("=") | Key::Character("+") if modifiers.command() => {
                    Some(Message::ZoomIn)
                }
                Key::Character("-") if modifiers.command() => Some(Message::ZoomOut),
                Key::Character("0") if modifiers.command() => Some(Message::FitWidth),
                Key::Character("g") if modifiers.command() && modifiers.shift() => {
                    Some(Message::PrevMatch)
                }
                Key::Character("g") if modifiers.command() => Some(Message::NextMatch),
                Key::Named(Named::PageDown) => Some(Message::NextPage),
                Key::Named(Named::PageUp) => Some(Message::PrevPage),
                Key::Named(Named::Escape) => Some(Message::Escape),
                _ => None,
            }),
            event::listen_with(|event, _status, _id| match event {
                Event::Window(window::Event::Resized(size)) => Some(Message::Resized(size)),
                Event::Window(window::Event::FileDropped(path)) => {
                    Some(Message::Picked(Some(path)))
                }
                // 在哪里松开鼠标都要结束拖选（可能已经拖出了页面范围）
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    Some(Message::SelEnd)
                }
                _ => None,
            }),
        ])
    }
}
