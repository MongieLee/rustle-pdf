//! 版面计算：每页的位置与尺寸、双页分排、缩略图高度、适应宽度。

use crate::app::consts::{BASE, GAP, PAD, SIDEBAR_W, THUMB_GAP, THUMB_W};
use crate::app::App;

impl App {
    pub(super) fn page_size(&self, i: usize) -> (f32, f32) {
        match &self.doc {
            Some(d) => {
                let (w, h) = d.sizes[i];
                (w * self.zoom * BASE, h * self.zoom * BASE)
            }
            None => (0.0, 0.0),
        }
    }

    /// 把页面按“排”分组：单页模式每排一页；双页模式每排两页，
    /// 开启“封面单页”时第 1 页单独一排。返回每排的页范围 [start, end)。
    pub(super) fn row_ranges(&self) -> Vec<(usize, usize)> {
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        if !self.double {
            return (0..n).map(|i| (i, i + 1)).collect();
        }
        let mut rows = Vec::with_capacity(n / 2 + 1);
        let mut i = 0;
        if self.cover_alone && n > 0 {
            rows.push((0, 1));
            i = 1;
        }
        while i < n {
            rows.push((i, (i + 2).min(n)));
            i += 2;
        }
        rows
    }

    /// 返回每页顶部 y 坐标、所在排的高度、总高度（均为滚动内容坐标系）。
    /// 同一排的两页共用同一个 top 和排高，便于按页索引做可见性判断。
    pub(super) fn layout(&self) -> (Vec<f32>, Vec<f32>, f32) {
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        let mut tops = vec![0.0; n];
        let mut hs = vec![0.0; n];
        let mut y = PAD;
        for (start, end) in self.row_ranges() {
            let row_h = (start..end)
                .map(|i| self.page_size(i).1)
                .fold(0.0_f32, f32::max);
            for i in start..end {
                tops[i] = y;
                hs[i] = row_h;
            }
            y += row_h + GAP;
        }
        (tops, hs, y - GAP + PAD)
    }

    pub(super) fn thumb_height(&self, i: usize) -> f32 {
        match &self.doc {
            Some(d) => {
                let (w, h) = d.sizes[i];
                THUMB_W * h / w
            }
            None => 0.0,
        }
    }

    /// 缩略图单元格固定高度 = 图片 + 页码标签
    pub(super) fn thumb_cell_height(&self, i: usize) -> f32 {
        self.thumb_height(i) + 28.0
    }

    pub(super) fn thumb_tops(&self) -> Vec<f32> {
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        let mut y = THUMB_GAP;
        (0..n)
            .map(|i| {
                let top = y;
                y += self.thumb_cell_height(i) + THUMB_GAP;
                top
            })
            .collect()
    }

    pub(super) fn fit_zoom(&self) -> f32 {
        let Some(d) = &self.doc else { return 1.0 };
        let sidebar = if self.sidebar { SIDEBAR_W } else { 0.0 };
        // 双页模式下要同时放下两页，中间还有一个页间距
        let cols = if self.double { 2.0 } else { 1.0 };
        let avail = (self.win.width - sidebar - 2.0 * PAD - 20.0 - GAP * (cols - 1.0)).max(100.0);
        (avail / (cols * d.sizes[0].0 * BASE)).clamp(0.25, 6.0)
    }

    pub(super) fn visible_range(tops: &[f32], hs: &[f32], y: f32, view_h: f32) -> (usize, usize) {
        let n = tops.len();
        let mut first = n;
        let mut last = 0;
        for i in 0..n {
            if tops[i] + hs[i] >= y && tops[i] <= y + view_h {
                first = first.min(i);
                last = i + 1;
            }
        }
        if first == n {
            (0, 0)
        } else {
            (first, last)
        }
    }
}
