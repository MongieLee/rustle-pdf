//! 文本选择的状态：锚点与焦点（页码, 字符序号），以及每页上被选中的范围。

/// 选区。`anchor` 是按下鼠标的位置，`focus` 是当前拖到的位置，
/// 两者都是（页码, 字符序号）。拖选时 `focus` 可能在 `anchor` 之前，所以用到时要先 `ordered()`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) anchor: (usize, usize),
    pub(super) focus: (usize, usize),
}

impl Selection {
    /// 按阅读顺序排好的（起点, 终点）。元组比较先比页码再比字符序号。
    pub(super) fn ordered(&self) -> ((usize, usize), (usize, usize)) {
        if self.anchor <= self.focus {
            (self.anchor, self.focus)
        } else {
            (self.focus, self.anchor)
        }
    }

    /// 起点和终点是不是同一个字符
    pub(super) fn is_collapsed(&self) -> bool {
        self.anchor == self.focus
    }

    /// 拖选时以起点范围 `origin`（起, 止）为基准，向鼠标所在位置延伸。
    ///
    /// - `hit`：鼠标下的字符（页码, 字符序号）
    /// - `unit`：鼠标下的那个“单元”（起, 止）：单击是该字符本身，双击是它所在的词，三击是所在的行
    ///
    /// 鼠标还在起点范围内时选区保持为起点范围，所以双击选中的词不会因为手稍微一动就缩回去。
    pub(super) fn extended(
        origin: ((usize, usize), (usize, usize)),
        hit: (usize, usize),
        unit: ((usize, usize), (usize, usize)),
    ) -> Selection {
        let (start, end) = origin;
        if hit < start {
            Selection {
                anchor: end,
                focus: unit.0,
            }
        } else if hit > end {
            Selection {
                anchor: start,
                focus: unit.1,
            }
        } else {
            Selection {
                anchor: start,
                focus: end,
            }
        }
    }

    /// 这一页上被选中的字符范围 [from, to]（闭区间）；`len` 是该页的字符数。
    pub(super) fn range_on_page(&self, page: usize, len: usize) -> Option<(usize, usize)> {
        if len == 0 {
            return None;
        }
        let (start, end) = self.ordered();
        if page < start.0 || page > end.0 {
            return None;
        }
        let from = if page == start.0 { start.1 } else { 0 };
        let to = if page == end.0 { end.1 } else { len - 1 };
        let to = to.min(len - 1);
        (from <= to).then_some((from, to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 回归测试：双击选中 "Running"（第 0..=6 个字符）后，手稍微一动，
    /// 鼠标落在词中间的某个字符上，选区必须仍然是整个词，而不是缩成 "Run"。
    #[test]
    fn small_mouse_movement_keeps_the_double_clicked_word() {
        let origin = ((0, 0), (0, 6));
        // 鼠标在第 2 个字符上，它所在的“词”也是 0..=6
        let sel = Selection::extended(origin, (0, 2), ((0, 0), (0, 6)));
        assert_eq!(sel.ordered(), ((0, 0), (0, 6)));
    }

    #[test]
    fn dragging_forward_extends_to_the_end_of_the_hovered_word() {
        let origin = ((0, 0), (0, 6));
        // 往后拖到另一个词（8..=12）里
        let sel = Selection::extended(origin, (0, 10), ((0, 8), (0, 12)));
        assert_eq!(sel.ordered(), ((0, 0), (0, 12)));
    }

    #[test]
    fn dragging_backward_extends_to_the_start_of_the_hovered_word() {
        let origin = ((0, 8), (0, 12));
        // 往前拖到前一个词（0..=6）里：保留原来的词，并向前延伸
        let sel = Selection::extended(origin, (0, 3), ((0, 0), (0, 6)));
        assert_eq!(sel.ordered(), ((0, 0), (0, 12)));
    }

    #[test]
    fn single_click_without_moving_stays_collapsed() {
        let origin = ((0, 5), (0, 5));
        let sel = Selection::extended(origin, (0, 5), ((0, 5), (0, 5)));
        assert!(sel.is_collapsed());
    }

    #[test]
    fn extending_works_across_pages() {
        let origin = ((1, 4), (1, 4));
        let sel = Selection::extended(origin, (2, 9), ((2, 9), (2, 9)));
        assert_eq!(sel.ordered(), ((1, 4), (2, 9)));
    }

    #[test]
    fn ordered_puts_the_earlier_position_first() {
        let sel = Selection {
            anchor: (3, 10),
            focus: (2, 40),
        };
        assert_eq!(sel.ordered(), ((2, 40), (3, 10)));
    }

    #[test]
    fn range_on_page_covers_whole_pages_in_between() {
        let sel = Selection {
            anchor: (1, 5),
            focus: (3, 7),
        };
        assert_eq!(sel.range_on_page(0, 100), None);
        assert_eq!(sel.range_on_page(1, 100), Some((5, 99)));
        assert_eq!(sel.range_on_page(2, 100), Some((0, 99)));
        assert_eq!(sel.range_on_page(3, 100), Some((0, 7)));
        assert_eq!(sel.range_on_page(4, 100), None);
    }

    #[test]
    fn range_on_page_within_a_single_page() {
        let sel = Selection {
            anchor: (0, 8),
            focus: (0, 2),
        };
        assert_eq!(sel.range_on_page(0, 50), Some((2, 8)));
        assert_eq!(sel.range_on_page(0, 0), None);
    }
}
