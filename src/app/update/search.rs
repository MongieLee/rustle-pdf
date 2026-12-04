//! 全文搜索：提交查询、接收结果、在命中项之间跳转。

use iced::Task;

use crate::app::message::Message;
use crate::app::App;
use crate::pdf::Match;

impl App {
    /// 提交搜索：交给后台线程扫描整份文档
    pub(super) fn on_search_submit(&mut self) -> Task<Message> {
        let q = self.query.trim().to_string();
        if q.is_empty() || self.doc.is_none() {
            return self.clear_search();
        }
        self.search_seq += 1;
        let seq = self.search_seq;
        self.searching = true;
        self.searched = false;
        self.matches.clear();
        self.cur_match = None;
        self.status = format!("正在搜索“{q}”...");
        let doc_id = self.doc_id;
        let fut = self.worker.search(q);
        Task::perform(fut, move |r| Message::SearchDone(doc_id, seq, r))
    }

    /// 搜索完成：保存结果并跳到第一处命中
    pub(super) fn on_search_done(
        &mut self,
        doc_id: u64,
        seq: u64,
        result: Result<Vec<Match>, String>,
    ) -> Task<Message> {
        if doc_id != self.doc_id || seq != self.search_seq {
            return Task::none();
        }
        self.searching = false;
        match result {
            Ok(matches) => {
                self.matches = matches;
                self.cur_match = None;
                self.searched = true;
                if self.matches.is_empty() {
                    self.status = "未找到匹配项".into();
                    Task::none()
                } else {
                    self.goto_match(0)
                }
            }
            Err(e) => {
                self.searched = false;
                self.status = e;
                Task::none()
            }
        }
    }

    /// 取消或清除当前搜索
    pub(super) fn clear_search(&mut self) -> Task<Message> {
        self.search_seq += 1;
        self.query.clear();
        self.matches.clear();
        self.cur_match = None;
        self.searching = false;
        self.searched = false;
        self.restore_status();
        Task::none()
    }

    pub(super) fn next_match(&mut self) -> Task<Message> {
        if self.matches.is_empty() {
            return Task::none();
        }
        let next = self.cur_match.map_or(0, |i| (i + 1) % self.matches.len());
        self.goto_match(next)
    }

    pub(super) fn prev_match(&mut self) -> Task<Message> {
        if self.matches.is_empty() {
            return Task::none();
        }
        let n = self.matches.len();
        let prev = self.cur_match.map_or(0, |i| (i + n - 1) % n);
        self.goto_match(prev)
    }
}
