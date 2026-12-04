//! “最近打开”浮层的消息处理。

use iced::Task;

use crate::app::message::Message;
use crate::app::App;

impl App {
    /// 展开 / 收起浮层；展开前重新检查一遍历史里的文件是否还在
    pub(super) fn toggle_recent(&mut self) -> Task<Message> {
        if !self.show_recent {
            self.refresh_missing();
        }
        self.show_recent = !self.show_recent;
        Task::none()
    }
}
