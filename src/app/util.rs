//! 与界面无关的小工具：定时器、文件名与路径的显示处理。

/// 等待指定毫秒数的 future。没有异步运行时可用的定时器，
/// 这里用一个休眠线程 + oneshot 实现，够提示条和加载动画使用。
pub(super) fn sleep_future(ms: u64) -> impl std::future::Future<Output = ()> {
    let (tx, rx) = iced::futures::channel::oneshot::channel::<()>();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        let _ = tx.send(());
    });
    async move {
        let _ = rx.await;
    }
}

/// 文件名（取不到时退回完整路径），用于提示文字
pub(super) fn file_label(path: &std::path::Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// 保留开头，超长时末尾加省略号（用于文件名）
pub(super) fn clip_end(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

/// 保留末尾，超长时开头加省略号（用于目录路径）
pub(super) fn clip_start(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        s.to_string()
    } else {
        let tail: String = s.chars().skip(n - max.saturating_sub(1)).collect();
        format!("…{tail}")
    }
}

/// Windows 下去掉 `std::fs::canonicalize` 产生的 `\\?\` 扩展路径前缀
pub(super) fn strip_verbatim_str(s: &str) -> String {
    if cfg!(target_os = "windows") {
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }
    s.to_string()
}

/// Windows 下去掉 PathBuf 的 `\\?\` 扩展路径前缀
pub(super) fn strip_verbatim_path(path: std::path::PathBuf) -> std::path::PathBuf {
    if cfg!(target_os = "windows") {
        if let Some(s) = path.to_str() {
            let stripped = strip_verbatim_str(s);
            if stripped.len() != s.len() {
                return std::path::PathBuf::from(stripped);
            }
        }
    }
    path
}

/// 文件所在目录的显示文本：用户主目录缩写为 ~，过长时截断开头
pub(super) fn display_dir(path: &std::path::Path) -> String {
    let parent = path
        .parent()
        .map(|p| strip_verbatim_str(&p.display().to_string()))
        .unwrap_or_default();
    let home_var = if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    };
    let shown = match std::env::var(home_var) {
        Ok(home) if !home.is_empty() && parent.starts_with(&home) => {
            format!("~{}", &parent[home.len()..])
        }
        _ => parent,
    };
    clip_start(&shown, 44)
}
