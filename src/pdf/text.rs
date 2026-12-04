//! 页面文本模型：每个字符的内容与位置，以及选择文本所需的命中测试。
//!
//! 这里不依赖 pdfium，只有纯数据和几何计算，方便单元测试。
//! 坐标统一为“页面左上角为原点，单位 PDF 点”：`[x, y, w, h]`。

use std::collections::HashMap;

/// 一个字符及其所在的矩形。
#[derive(Debug, Clone, PartialEq)]
pub struct TextChar {
    pub ch: char,
    pub rect: [f32; 4],
}

impl TextChar {
    /// 是否有可见区域。pdfium 生成的换行、部分空格没有位置，宽高为 0。
    fn has_area(&self) -> bool {
        self.rect[2] > 0.0 && self.rect[3] > 0.0
    }
}

/// 一页上的全部字符，顺序与 pdfium 的阅读顺序一致。
#[derive(Debug, Default, Clone)]
pub struct PageText {
    pub chars: Vec<TextChar>,
}

impl PageText {
    /// 找离 (x, y) 最近的字符，返回（序号, 距离的平方）。
    /// 距离里纵向权重更大，这样点在两行之间时会优先落在同一行的字符上。
    pub fn hit_test(&self, x: f32, y: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, c) in self.chars.iter().enumerate() {
            if !c.has_area() {
                continue;
            }
            let [rx, ry, rw, rh] = c.rect;
            let dx = (rx - x).max(0.0).max(x - (rx + rw));
            let dy = (ry - y).max(0.0).max(y - (ry + rh));
            let d = dx * dx + dy * dy * 4.0;
            if best.is_none_or(|(_, b)| d < b) {
                best = Some((i, d));
            }
        }
        best
    }

    /// 包含第 `idx` 个字符的“词”：连续的字母 / 数字 / 汉字等。
    /// 如果该字符本身不是词的一部分（标点、空格），只选它自己。
    pub fn word_range(&self, idx: usize) -> (usize, usize) {
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let Some(c) = self.chars.get(idx) else {
            return (idx, idx);
        };
        if !is_word(c.ch) {
            return (idx, idx);
        }
        let mut start = idx;
        while start > 0 && is_word(self.chars[start - 1].ch) {
            start -= 1;
        }
        let mut end = idx;
        while end + 1 < self.chars.len() && is_word(self.chars[end + 1].ch) {
            end += 1;
        }
        (start, end)
    }

    /// 包含第 `idx` 个字符的整行。
    pub fn line_range(&self, idx: usize) -> (usize, usize) {
        let Some(c) = self.chars.get(idx) else {
            return (idx, idx);
        };
        let cy = c.rect[1] + c.rect[3] / 2.0;
        // 有位置的字符要垂直方向包含这条线；没位置的只接受空格（换行就是行的边界）
        let belongs = |c: &TextChar| {
            if c.has_area() {
                c.rect[1] <= cy && cy <= c.rect[1] + c.rect[3]
            } else {
                c.ch == ' '
            }
        };
        let mut start = idx;
        while start > 0 && belongs(&self.chars[start - 1]) {
            start -= 1;
        }
        let mut end = idx;
        while end + 1 < self.chars.len() && belongs(&self.chars[end + 1]) {
            end += 1;
        }
        (start, end)
    }

    /// 序号区间 [from, to]（闭区间）对应的高亮矩形。同一行相邻的字符会合并成一个矩形。
    pub fn rects(&self, from: usize, to: usize) -> Vec<[f32; 4]> {
        let mut out: Vec<[f32; 4]> = Vec::new();
        if self.chars.is_empty() {
            return out;
        }
        let end = to.min(self.chars.len() - 1);
        if from > end {
            return out;
        }

        let mut cur: Option<[f32; 4]> = None;
        for c in &self.chars[from..=end] {
            if !c.has_area() {
                continue;
            }
            let r = c.rect;
            if let Some(b) = cur.as_mut() {
                if same_line(b, &r) {
                    let x0 = b[0].min(r[0]);
                    let y0 = b[1].min(r[1]);
                    let x1 = (b[0] + b[2]).max(r[0] + r[2]);
                    let y1 = (b[1] + b[3]).max(r[1] + r[3]);
                    *b = [x0, y0, x1 - x0, y1 - y0];
                    continue;
                }
            }
            if let Some(b) = cur.take() {
                out.push(b);
            }
            cur = Some(r);
        }
        if let Some(b) = cur {
            out.push(b);
        }
        out
    }

    /// 序号区间 [from, to]（闭区间）对应的文字，用于复制。
    ///
    /// 普通文字：去掉 pdfium 的 `\r` 和无效字符，保留换行。
    ///
    /// 等宽字体（代码）：PDF 里的缩进不是空格字符，而是排版时把文字放在更靠右的位置，
    /// pdfium 取文字时不会补出来。这里按每个字符的位置还原出缩进和对齐用的空格。
    pub fn text_in(&self, from: usize, to: usize) -> String {
        if self.chars.is_empty() {
            return String::new();
        }
        let end = to.min(self.chars.len() - 1);
        if from > end {
            return String::new();
        }
        match monospace_width(&self.chars[from..=end]) {
            Some(w) => self.text_in_columns(from, end, w),
            None => plain_text(&self.chars[from..=end]),
        }
    }

    /// 按列还原等宽文字：每个字符放在 `(x - 行首) / 字宽` 对应的列上，缺的列补空格。
    /// `w` 是单个字符的宽度。
    fn text_in_columns(&self, from: usize, end: usize, w: f32) -> String {
        // 按换行拆成行，保留空行
        let mut lines: Vec<Vec<&TextChar>> = vec![Vec::new()];
        for c in &self.chars[from..=end] {
            match c.ch {
                '\r' | '\0' => {}
                '\n' => lines.push(Vec::new()),
                _ => lines.last_mut().expect("at least one line").push(c),
            }
        }

        // 选区是不是从某一行的中间开始：是的话第一行不补前导空格
        let starts_mid = from > 0 && !matches!(self.chars[from - 1].ch, '\n' | '\r');

        // 缩进的基准：参与比较的各行里最靠左的行首
        let base = lines
            .iter()
            .enumerate()
            .filter(|(i, _)| !(*i == 0 && starts_mid))
            .filter_map(|(_, l)| left_of(l))
            .fold(None, |acc: Option<f32>, x| {
                Some(acc.map_or(x, |a| a.min(x)))
            })
            .or_else(|| lines.first().and_then(|l| left_of(l)));

        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let Some(left) = left_of(line) else {
                continue; // 空行
            };
            let lead = if i == 0 && starts_mid {
                0
            } else {
                to_cols((left - base.unwrap_or(left)) / w)
            };

            let mut col = 0usize;
            for c in visible_chars(line) {
                let target = lead + to_cols((c.rect[0] - left) / w);
                while col < target {
                    out.push(' ');
                    col += 1;
                }
                out.push(c.ch);
                // 宽字符（如汉字）占两列，不能再多补空格
                col += to_cols(c.rect[2] / w).max(1);
            }
        }
        out
    }
}

/// 一行里真正有位置的字符。空格靠位置还原，所以不在其中。
fn visible_chars<'a>(line: &[&'a TextChar]) -> Vec<&'a TextChar> {
    line.iter()
        .copied()
        .filter(|c| c.has_area() && !c.ch.is_whitespace())
        .collect()
}

/// 一行最靠左的字符的 x；空行返回 `None`
fn left_of(line: &[&TextChar]) -> Option<f32> {
    visible_chars(line)
        .iter()
        .map(|c| c.rect[0])
        .fold(None, |acc: Option<f32>, x| {
            Some(acc.map_or(x, |a| a.min(x)))
        })
}

/// 把“多少个字宽”四舍五入成列数，负数当作 0
fn to_cols(x: f32) -> usize {
    x.round().max(0.0) as usize
}

/// 普通文字：去掉 `\r` 和无效字符，其余原样拼起来。
fn plain_text(chars: &[TextChar]) -> String {
    chars
        .iter()
        .filter(|c| !matches!(c.ch, '\0' | '\r'))
        .map(|c| c.ch)
        .collect()
}

/// 这段文字是不是等宽字体：返回单个字符的宽度。
///
/// 判断依据：至少两行，有足够多的可见字符，并且绝大多数字符的宽度相同。
/// 按比例排版的正文里 `i` 和 `m` 宽度差很多，通常过不了这一关。
fn monospace_width(chars: &[TextChar]) -> Option<f32> {
    // 单行没有缩进可言，不必走按列还原的路径
    if !chars.iter().any(|c| c.ch == '\n') {
        return None;
    }
    // 宽度按 0.05 点分桶，统计各桶的字符数
    let mut buckets: HashMap<i32, usize> = HashMap::new();
    let mut total = 0usize;
    for c in chars {
        if c.has_area() && !c.ch.is_whitespace() {
            *buckets
                .entry((c.rect[2] * 20.0).round() as i32)
                .or_default() += 1;
            total += 1;
        }
    }
    if total < 6 {
        return None;
    }
    let (&bucket, &count) = buckets.iter().max_by_key(|(_, &n)| n)?;
    if (count as f32) < total as f32 * 0.9 {
        return None;
    }
    Some(bucket as f32 / 20.0)
}

/// 两个矩形是否在同一行：垂直方向重叠超过一半，且水平方向相距不远。
fn same_line(a: &[f32; 4], b: &[f32; 4]) -> bool {
    let overlap = (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]);
    overlap > 0.5 * a[3].min(b[3]) && (b[0] - (a[0] + a[2])).abs() < a[3].max(b[3]) * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ch(c: char, x: f32, y: f32) -> TextChar {
        TextChar {
            ch: c,
            rect: [x, y, 10.0, 12.0],
        }
    }

    /// 第一行 "ab cd"，换行，第二行 "ef"
    fn sample() -> PageText {
        PageText {
            chars: vec![
                ch('a', 0.0, 0.0),
                ch('b', 10.0, 0.0),
                ch(' ', 20.0, 0.0),
                ch('c', 30.0, 0.0),
                ch('d', 40.0, 0.0),
                TextChar {
                    ch: '\n',
                    rect: [0.0; 4],
                },
                ch('e', 0.0, 20.0),
                ch('f', 10.0, 20.0),
            ],
        }
    }

    #[test]
    fn hit_test_finds_the_character_under_the_point() {
        let t = sample();
        assert_eq!(t.hit_test(12.0, 5.0).map(|h| h.0), Some(1));
        assert_eq!(t.hit_test(2.0, 25.0).map(|h| h.0), Some(6));
    }

    #[test]
    fn hit_test_prefers_the_same_line_when_between_lines() {
        let t = sample();
        // 两行之间偏上，应该落在第一行
        assert_eq!(t.hit_test(32.0, 14.0).map(|h| h.0), Some(3));
    }

    #[test]
    fn word_range_stops_at_spaces() {
        let t = sample();
        assert_eq!(t.word_range(0), (0, 1));
        assert_eq!(t.word_range(4), (3, 4));
        assert_eq!(t.word_range(2), (2, 2));
    }

    #[test]
    fn line_range_stops_at_newlines() {
        let t = sample();
        assert_eq!(t.line_range(1), (0, 4));
        assert_eq!(t.line_range(7), (6, 7));
    }

    #[test]
    fn rects_merge_characters_on_the_same_line() {
        let t = sample();
        assert_eq!(t.rects(0, 4), vec![[0.0, 0.0, 50.0, 12.0]]);
        assert_eq!(t.rects(3, 6).len(), 2);
    }

    #[test]
    fn text_in_keeps_newlines_and_drops_carriage_returns() {
        let mut t = sample();
        t.chars.insert(
            5,
            TextChar {
                ch: '\r',
                rect: [0.0; 4],
            },
        );
        assert_eq!(t.text_in(0, 8), "ab cd\nef");
    }

    // ---- 等宽文字（代码）的缩进还原 ----

    /// 一个字符宽 6 点的等宽排版：`words` 是（文字, 起始列），行内空格靠列位置体现，
    /// 不放空格字符——和 PDF 里缩进、对齐的实际情况一致。
    fn mono_line(words: &[(&str, usize)], y: f32) -> Vec<TextChar> {
        let mut out = Vec::new();
        for (word, col) in words {
            for (i, c) in word.chars().enumerate() {
                out.push(TextChar {
                    ch: c,
                    rect: [(col + i) as f32 * 6.0, y, 6.0, 12.0],
                });
            }
        }
        out
    }

    fn newline() -> TextChar {
        TextChar {
            ch: '\n',
            rect: [0.0; 4],
        }
    }

    fn mono_page(lines: &[Vec<TextChar>]) -> PageText {
        let mut chars = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                chars.push(newline());
            }
            chars.extend(line.iter().cloned());
        }
        PageText { chars }
    }

    #[test]
    fn code_indentation_is_restored_when_copying() {
        // 书里的这段代码：第二、三行缩进 4 格，PDF 里没有这些空格字符
        let t = mono_page(&[
            mono_line(
                &[
                    ("if", 0),
                    ("numbers.len()", 3),
                    ("==", 17),
                    ("0", 20),
                    ("{", 22),
                ],
                0.0,
            ),
            mono_line(
                &[
                    ("eprintln!(\"Usage:", 4),
                    ("gcd", 22),
                    ("NUMBER", 26),
                    ("...\");", 33),
                ],
                14.0,
            ),
            mono_line(&[("std::process::exit(1);", 4)], 28.0),
            mono_line(&[("}", 0)], 42.0),
        ]);
        let last = t.chars.len() - 1;
        assert_eq!(
            t.text_in(0, last),
            "if numbers.len() == 0 {\n    eprintln!(\"Usage: gcd NUMBER ...\");\n    std::process::exit(1);\n}"
        );
    }

    #[test]
    fn alignment_spaces_inside_a_line_are_restored() {
        let t = mono_page(&[
            mono_line(&[("a", 0), ("=", 4), ("1;", 6)], 0.0),
            mono_line(&[("bcd", 0), ("=", 4), ("2;", 6)], 14.0),
        ]);
        let last = t.chars.len() - 1;
        assert_eq!(t.text_in(0, last), "a   = 1;\nbcd = 2;");
    }

    #[test]
    fn selecting_from_the_middle_of_a_line_adds_no_leading_spaces() {
        let t = mono_page(&[
            mono_line(&[("let", 4), ("x", 8), ("=", 10), ("1;", 12)], 0.0),
            mono_line(&[("let", 4), ("y", 8), ("=", 10), ("2;", 12)], 14.0),
            mono_line(&[("}", 0)], 28.0),
        ]);
        // 从第一行的 "x" 开始选（"let" 是前 3 个字符）
        let last = t.chars.len() - 1;
        assert_eq!(t.text_in(3, last), "x = 1;\n    let y = 2;\n}");
    }

    #[test]
    fn proportional_text_is_copied_as_is() {
        // 宽度参差不齐的正文：不走按列还原，原样拼接
        let widths = [4.0, 9.0, 5.0, 11.0, 6.0, 8.0, 4.0, 10.0];
        let mut chars = Vec::new();
        let mut x = 0.0;
        for (i, c) in "abcd".chars().enumerate() {
            chars.push(TextChar {
                ch: c,
                rect: [x, 0.0, widths[i], 12.0],
            });
            x += widths[i];
        }
        chars.push(newline());
        let mut x = 0.0;
        for (i, c) in "efgh".chars().enumerate() {
            chars.push(TextChar {
                ch: c,
                rect: [x, 14.0, widths[4 + i], 12.0],
            });
            x += widths[4 + i];
        }
        let t = PageText { chars };
        assert_eq!(t.text_in(0, 8), "abcd\nefgh");
    }
}
