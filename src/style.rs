//! 商务风格的配色与控件样式：浅灰工作区、白色面板、青绿强调色。

use iced::theme::Palette;
use iced::widget::{button, container, scrollable, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

// ---- 配色 ----
pub const WORKSPACE: Color = Color::from_rgb(0.918, 0.929, 0.941); // #EAEDF0 阅读区背景
pub const SURFACE: Color = Color::WHITE; // 工具栏 / 状态栏
pub const SIDEBAR_BG: Color = Color::from_rgb(0.973, 0.978, 0.984); // #F8F9FB
pub const LINE: Color = Color::from_rgb(0.886, 0.902, 0.922); // #E2E6EB 分隔线
pub const LINE_STRONG: Color = Color::from_rgb(0.800, 0.827, 0.859); // #CCD3DB 输入框边框
pub const TEXT: Color = Color::from_rgb(0.110, 0.137, 0.188); // #1C2330
pub const MUTED: Color = Color::from_rgb(0.420, 0.463, 0.529); // #6B7687
pub const FAINT: Color = Color::from_rgb(0.620, 0.659, 0.718); // #9EA8B7
pub const DANGER: Color = Color::from_rgb(0.835, 0.255, 0.255); // #D54141

pub const ACCENT: Color = Color::from_rgb(0.051, 0.580, 0.533); // #0D9488
pub const ACCENT_HOVER: Color = Color::from_rgb(0.059, 0.463, 0.431); // #0F766E
pub const ACCENT_PRESSED: Color = Color::from_rgb(0.067, 0.369, 0.349); // #115E59
pub const ACCENT_TINT: Color = Color::from_rgb(0.902, 0.961, 0.953); // #E6F5F3
pub const ACCENT_TINT_STRONG: Color = Color::from_rgb(0.800, 0.922, 0.906); // #CCEBE7

const HOVER_BG: Color = Color::from_rgb(0.937, 0.945, 0.957); // #EFF1F4
const PRESSED_BG: Color = Color::from_rgb(0.894, 0.906, 0.925); // #E4E7EC

pub fn theme() -> Theme {
    Theme::custom(
        "Business".to_string(),
        Palette {
            background: WORKSPACE,
            text: TEXT,
            primary: ACCENT,
            success: ACCENT,
            danger: Color::from_rgb(0.863, 0.208, 0.271),
        },
    )
}

fn rounded(radius: f32) -> Border {
    Border {
        radius: radius.into(),
        ..Border::default()
    }
}

fn with_alpha(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

// ---- 按钮 ----

/// 主按钮：青绿底白字
pub fn primary_button(_: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Active => ACCENT,
        button::Status::Hovered => ACCENT_HOVER,
        button::Status::Pressed => ACCENT_PRESSED,
        button::Status::Disabled => with_alpha(ACCENT, 0.35),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: rounded(6.0),
        shadow: Shadow::default(),
    }
}

/// 幽灵按钮：平时无底色，悬停浅灰
pub fn ghost_button(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Active => (None, TEXT),
        button::Status::Hovered => (Some(HOVER_BG), TEXT),
        button::Status::Pressed => (Some(PRESSED_BG), TEXT),
        button::Status::Disabled => (None, FAINT),
    };
    button::Style {
        background: bg.map(Background::Color),
        text_color: fg,
        border: rounded(6.0),
        shadow: Shadow::default(),
    }
}

/// 标签/开关按钮：选中时青绿浅底 + 青绿文字
pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if active && !matches!(status, button::Status::Disabled) {
            button::Style {
                background: Some(Background::Color(ACCENT_TINT)),
                text_color: ACCENT_HOVER,
                border: rounded(6.0),
                shadow: Shadow::default(),
            }
        } else {
            ghost_button(theme, status)
        }
    }
}

/// 目录条目：悬停时青绿浅底
pub fn outline_button(_: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Active => (None, TEXT),
        button::Status::Hovered => (Some(ACCENT_TINT), ACCENT_HOVER),
        button::Status::Pressed => (Some(ACCENT_TINT_STRONG), ACCENT_HOVER),
        button::Status::Disabled => (None, FAINT),
    };
    button::Style {
        background: bg.map(Background::Color),
        text_color: fg,
        border: rounded(5.0),
        shadow: Shadow::default(),
    }
}

/// 缩略图按钮：当前页用青绿描边
pub fn thumb_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let (bg, border_color, fg) = if selected {
            (Some(ACCENT_TINT), ACCENT, ACCENT_HOVER)
        } else if hovered {
            (Some(HOVER_BG), LINE_STRONG, TEXT)
        } else {
            (None, Color::TRANSPARENT, MUTED)
        };
        button::Style {
            background: bg.map(Background::Color),
            text_color: fg,
            border: Border {
                color: border_color,
                width: 2.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

// ---- 容器 ----

pub fn bar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        ..Default::default()
    }
}

pub fn sidebar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SIDEBAR_BG)),
        ..Default::default()
    }
}

pub fn line(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(LINE)),
        ..Default::default()
    }
}

/// 页面卡片：白底、细边框、柔和投影
pub fn page_card(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::WHITE)),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 2.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.08, 0.12, 0.20, 0.16),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
        ..Default::default()
    }
}

pub fn thumb_placeholder(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb(0.949, 0.957, 0.965))),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    }
}

/// 缩放控件的分组外框
pub fn pill(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: LINE_STRONG,
            width: 1.0,
            radius: 7.0.into(),
        },
        ..Default::default()
    }
}

/// 搜索命中数量徽标
pub fn badge(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(ACCENT_TINT)),
        border: rounded(10.0),
        ..Default::default()
    }
}

/// 加载时盖住整个窗口的半透明遮罩
pub fn scrim(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.92, 0.93, 0.94, 0.62))),
        ..Default::default()
    }
}

/// 提示条：深色底，白字
pub fn toast(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TEXT)),
        border: rounded(10.0),
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 20.0,
        },
        ..Default::default()
    }
}

/// 提示条左侧的红色圆点
pub fn danger_dot(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(DANGER)),
        border: rounded(4.0),
        ..Default::default()
    }
}

/// 提示条上的关闭按钮
pub fn toast_close(_: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => {
            Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14)))
        }
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: Color::WHITE,
        border: rounded(5.0),
        shadow: Shadow::default(),
    }
}

/// 空状态的居中卡片
pub fn empty_card(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.08, 0.12, 0.20, 0.08),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 24.0,
        },
        ..Default::default()
    }
}

// ---- 输入框 ----

pub fn input(_: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => ACCENT,
        text_input::Status::Hovered => FAINT,
        _ => LINE_STRONG,
    };
    text_input::Style {
        background: Background::Color(SURFACE),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 7.0.into(),
        },
        icon: MUTED,
        placeholder: FAINT,
        value: TEXT,
        selection: with_alpha(ACCENT, 0.25),
    }
}

// ---- 滚动条 ----

/// 淡色滑轨 + 深灰滑块，悬停/拖动时逐级加深
pub fn scroll(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    let alpha = match status {
        scrollable::Status::Active => 0.28,
        scrollable::Status::Hovered { .. } => 0.50,
        scrollable::Status::Dragged { .. } => 0.70,
    };
    let rail_bg = match status {
        scrollable::Status::Active => None,
        _ => Some(Background::Color(Color::from_rgba(0.10, 0.15, 0.25, 0.05))),
    };
    for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
        rail.background = rail_bg;
        rail.border = rounded(6.0);
        rail.scroller.color = Color::from_rgba(0.25, 0.30, 0.38, alpha);
        rail.scroller.border = rounded(4.0);
    }
    style
}
