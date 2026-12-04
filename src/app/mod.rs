//! 应用核心：状态定义与启动入口。
//!
//! 子模块：`consts` 常量，`message` 消息，`layout` 版面计算，`tasks` 任务调度，
//! `update` 消息处理，`subscription` 事件订阅，`view` 视图，`util` 小工具。

mod consts;
mod layout;
mod message;
mod selection;
mod subscription;
mod tasks;
mod update;
mod util;
mod view;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iced::widget::image;
use iced::{window, Font, Point, Size, Task};

use crate::app::consts::{DEFAULT_H, DEFAULT_W, MIN_H, MIN_W};
use crate::app::message::{Message, Tab};
use crate::app::selection::Selection;
use crate::history::History;
use crate::pdf::{DocInfo, Match, PageText, Worker};
use crate::style;

struct App {
    worker: Worker,
    path: Option<PathBuf>,
    doc: Option<DocInfo>,
    status: String,

    zoom: f32,
    /// 渲染代号：缩放或换文档时递增，用于丢弃过期结果
    gen: u64,
    /// 文档编号：每次打开新文件递增
    doc_id: u64,

    pages: HashMap<usize, (image::Handle, f32)>,
    /// 为 true 时，窗口大小或侧栏变化会自动重新适应宽度；手动缩放后置为 false
    auto_fit: bool,
    pending: HashSet<usize>,
    thumbs: HashMap<usize, image::Handle>,
    thumb_pending: HashSet<usize>,

    scroll_y: f32,
    view_h: f32,
    thumb_scroll_y: f32,
    thumb_view_h: f32,
    win: Size,

    current: usize,
    page_input: String,
    sidebar: bool,
    /// 双页并排模式
    double: bool,
    /// 双页模式下第 1 页（封面）单独成排
    cover_alone: bool,
    tab: Tab,

    query: String,
    matches: Vec<Match>,
    cur_match: Option<usize>,
    /// 是否正在后台搜索
    searching: bool,
    /// 当前搜索词是否已完成搜索（用于展示“无结果”）
    searched: bool,
    /// 搜索请求序号：用于丢弃已取消或过期的搜索结果
    search_seq: u64,

    /// 最近打开记录（持久化到磁盘）
    history: History,
    /// 是否显示“最近打开”浮层
    show_recent: bool,
    /// 打开文档后要恢复到的页码（来自历史记录）
    restore_page: Option<usize>,
    /// 打开请求序号：用来丢弃过期的打开结果
    open_seq: u64,
    /// 历史中已不存在的文件（用于在列表里标灰）
    missing: HashSet<PathBuf>,
    /// 提示条：(序号, 文字)。序号用于避免旧的定时器清掉新的提示
    toast: Option<(u64, String)>,
    toast_seq: u64,
    /// 正在打开的文件名；有值时显示加载提示
    opening: Option<String>,
    opening_dots: usize,
    /// 打开加密文件时弹出的密码对话框；密码只存在内存里，不会写入历史记录
    password_prompt: Option<PasswordPrompt>,

    /// 当前可见页的字符数据（选择、高亮、复制用），随滚动按需加载 / 清理
    texts: HashMap<usize, Arc<PageText>>,
    /// 已经发出请求、还没返回的页
    text_pending: HashSet<usize>,
    /// 当前选区
    selection: Option<Selection>,
    /// 鼠标是否正按着拖选
    selecting: bool,
    /// 上一次在页面上按下鼠标的时间、页码与位置，用来判断双击 / 三击
    last_click: Option<(Instant, usize, Point)>,
    /// 最近这次按下算第几击：1 单击，2 双击，3 三击
    click_count: u8,
    /// 这次选择的起点范围（起, 止），都是（页码, 字符序号）：
    /// 单击是一个字符，双击是一个词，三击是一行。拖动时以它为基准向两侧延伸，
    /// 这样双击选中的词不会因为手稍微一动就缩回去
    sel_origin: Option<((usize, usize), (usize, usize))>,
}

/// 密码对话框的状态
struct PasswordPrompt {
    /// 正在尝试打开的文件
    path: PathBuf,
    /// 输入框内容
    input: String,
    /// 上一次提交的密码不对（用来显示红色提示）
    wrong: bool,
}

impl App {
    pub(super) fn new() -> (Self, Task<Message>) {
        let mut app = App {
            worker: Worker::spawn(),
            path: None,
            doc: None,
            status: String::new(),
            zoom: 1.0,
            gen: 1,
            doc_id: 0,
            pages: HashMap::new(),
            auto_fit: true,
            pending: HashSet::new(),
            thumbs: HashMap::new(),
            thumb_pending: HashSet::new(),
            scroll_y: 0.0,
            view_h: 700.0,
            thumb_scroll_y: 0.0,
            thumb_view_h: 700.0,
            win: Size::new(DEFAULT_W, DEFAULT_H),
            current: 0,
            page_input: "1".into(),
            sidebar: true,
            double: false,
            cover_alone: false,
            tab: Tab::Outline,
            query: String::new(),
            matches: Vec::new(),
            cur_match: None,
            searching: false,
            searched: false,
            search_seq: 0,
            history: History::load(),
            show_recent: false,
            restore_page: None,
            open_seq: 0,
            missing: HashSet::new(),
            toast: None,
            toast_seq: 0,
            opening: None,
            opening_dots: 0,
            password_prompt: None,
            texts: HashMap::new(),
            text_pending: HashSet::new(),
            selection: None,
            selecting: false,
            last_click: None,
            click_count: 0,
            sel_origin: None,
        };
        app.worker.set_gen(app.gen);
        app.refresh_missing();

        // 支持命令行参数：rustle-pdf file.pdf
        let task = match std::env::args().nth(1) {
            Some(p) => Task::done(Message::Picked(Some(PathBuf::from(p)))),
            None => Task::none(),
        };
        (app, task)
    }
}

/// 启动应用
pub fn run() -> iced::Result {
    let default_font = if cfg!(target_os = "windows") {
        "Microsoft YaHei"
    } else {
        "PingFang SC"
    };
    let icon = window::icon::from_file_data(include_bytes!("../../assets/icon.png"), None).ok();
    iced::application("Rustle", App::update, App::view)
        .subscription(App::subscription)
        .default_font(Font::with_name(default_font))
        .theme(|_| style::theme())
        .window(window::Settings {
            size: Size::new(DEFAULT_W, DEFAULT_H),
            min_size: Some(Size::new(MIN_W, MIN_H)),
            icon,
            ..window::Settings::default()
        })
        .run_with(App::new)
}
