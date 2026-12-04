//! 最近打开记录：保存到本机应用数据目录下的一个小文本文件。
//!
//! 每行一条记录，格式为 `页码<TAB>文件路径`，最近打开的在最前面。
//! macOS：~/Library/Application Support/rustle-pdf/recent.txt
//! 其他系统：$XDG_CONFIG_HOME（或 ~/.config）/rustle-pdf/recent.txt

use std::path::{Path, PathBuf};

const MAX_ENTRIES: usize = 20;

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    /// 上次阅读到的页（从 0 开始）
    pub page: usize,
}

#[derive(Debug, Default)]
pub struct History {
    entries: Vec<Entry>,
}

fn file_path() -> Option<PathBuf> {
    let dir = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)?
            .join("rustle-pdf")
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(PathBuf::from)?
            .join("Library/Application Support/rustle-pdf")
    } else {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("rustle-pdf")
    };
    Some(dir.join("recent.txt"))
}

impl History {
    pub fn load() -> Self {
        let Some(file) = file_path() else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(file) else {
            return Self::default();
        };

        let mut entries: Vec<Entry> = Vec::new();
        for line in text.lines() {
            let Some((page, path)) = line.split_once('\t') else {
                continue;
            };
            let Ok(page) = page.parse::<usize>() else {
                continue;
            };
            let path = PathBuf::from(path);
            if entries.iter().any(|e| e.path == path) {
                continue;
            }
            entries.push(Entry { path, page });
        }
        entries.truncate(MAX_ENTRIES);
        Self { entries }
    }

    /// 写入失败（目录不可写等）不影响使用，直接忽略。
    fn save(&self) {
        let Some(file) = file_path() else { return };
        if let Some(dir) = file.parent() {
            if std::fs::create_dir_all(dir).is_err() {
                return;
            }
        }
        let body: String = self
            .entries
            .iter()
            .map(|e| format!("{}\t{}\n", e.page, e.path.display()))
            .collect();
        // 先写临时文件再改名，避免写到一半被中断导致文件损坏
        let tmp = file.with_extension("txt.tmp");
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, &file);
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn page_of(&self, path: &Path) -> Option<usize> {
        self.entries.iter().find(|e| e.path == path).map(|e| e.page)
    }

    /// 记录一次打开：移到最前面，保留原有页码。
    pub fn touch(&mut self, path: &Path) {
        let page = self.page_of(path).unwrap_or(0);
        self.entries.retain(|e| e.path != path);
        self.entries.insert(
            0,
            Entry {
                path: path.to_path_buf(),
                page,
            },
        );
        self.entries.truncate(MAX_ENTRIES);
        self.save();
    }

    pub fn set_page(&mut self, path: &Path, page: usize) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.path == path) {
            if e.page != page {
                e.page = page;
                self.save();
            }
        }
    }

    pub fn remove(&mut self, path: &Path) {
        self.entries.retain(|e| e.path != path);
        self.save();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
    }
}
