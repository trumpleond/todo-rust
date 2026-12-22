use chrono::{DateTime, Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum Priority {
    #[default]
    Normal,
    High,
    Urgent,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Priority::Normal => "普通",
            Priority::High => "重要",
            Priority::Urgent => "紧急",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Priority::Normal => "",
            Priority::High => "!",
            Priority::Urgent => "!!",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Priority::Urgent => 0,
            Priority::High => 1,
            Priority::Normal => 2,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Priority::Normal => Priority::High,
            Priority::High => Priority::Urgent,
            Priority::Urgent => Priority::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Category {
    #[default]
    Personal,
    Work,
    Study,
    Idea,
}

impl Category {
    pub const ALL: [Category; 4] = [
        Category::Personal,
        Category::Work,
        Category::Study,
        Category::Idea,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Personal => "生活",
            Category::Work => "工作",
            Category::Study => "学习",
            Category::Idea => "灵感",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Category::Personal => Category::Work,
            Category::Work => Category::Study,
            Category::Study => Category::Idea,
            Category::Idea => Category::Personal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartFilter {
    Today,
    Scheduled,
    Flagged,
    All,
    Completed,
}

impl SmartFilter {
    pub fn label(self) -> &'static str {
        match self {
            SmartFilter::Today => "今天",
            SmartFilter::Scheduled => "计划",
            SmartFilter::Flagged => "旗标",
            SmartFilter::All => "全部",
            SmartFilter::Completed => "已完成",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Default,
    Priority,
    DueDate,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            SortMode::Default => "默认排序",
            SortMode::Priority => "按优先级",
            SortMode::DueDate => "按截止日",
        }
    }

    pub fn next(self) -> Self {
        match self {
            SortMode::Default => SortMode::Priority,
            SortMode::Priority => SortMode::DueDate,
            SortMode::DueDate => SortMode::Default,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtask {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub flagged: bool,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default)]
    pub category: Category,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub subtasks: Vec<Subtask>,
    #[serde(default = "Local::now")]
    pub created_at: DateTime<Local>,
}

impl TodoItem {
    pub fn is_due_today(&self, today: NaiveDate) -> bool {
        self.due_date == Some(today)
    }

    pub fn is_overdue(&self, today: NaiveDate) -> bool {
        !self.completed && matches!(self.due_date, Some(d) if d < today)
    }

    pub fn due_label(&self, today: NaiveDate) -> Option<(String, bool)> {
        let d = self.due_date?;
        if d < today {
            let days = (today - d).num_days();
            Some((format!("已逾期{}天", days), true))
        } else if d == today {
            Some(("今天".to_string(), false))
        } else if d == today + Duration::days(1) {
            Some(("明天".to_string(), false))
        } else {
            Some((d.format("%m月%d日").to_string(), false))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub next_id: u64,
    #[serde(default)]
    pub dark_mode: bool,
    #[serde(default)]
    pub completed_pomodoros: u32,
    pub items: Vec<TodoItem>,
}

impl Default for AppData {
    fn default() -> Self {
        let now = Local::now();
        let today = now.date_naive();
        let tomorrow = today + Duration::days(1);
        Self {
            next_id: 20,
            dark_mode: false,
            completed_pomodoros: 2,
            items: vec![
                TodoItem {
                    id: 1,
                    title: "完成季度产品规划与界面打磨".to_string(),
                    note: "点击任务行可展开子任务与编辑面板，也可直接开启专注倒计时".to_string(),
                    completed: false,
                    flagged: true,
                    priority: Priority::Urgent,
                    category: Category::Work,
                    due_date: Some(today),
                    subtasks: vec![
                        Subtask {
                            id: 101,
                            title: "梳理核心功能与交互细节".to_string(),
                            done: true,
                        },
                        Subtask {
                            id: 102,
                            title: "补充子任务与番茄专注模式".to_string(),
                            done: false,
                        },
                    ],
                    created_at: now,
                },
                TodoItem {
                    id: 2,
                    title: "整理桌面工作区并测试置顶悬浮".to_string(),
                    note: "顶部灵动岛支持一键开启 25 分钟番茄专注".to_string(),
                    completed: false,
                    flagged: false,
                    priority: Priority::High,
                    category: Category::Personal,
                    due_date: Some(today),
                    subtasks: vec![],
                    created_at: now,
                },
                TodoItem {
                    id: 3,
                    title: "阅读 Rust 异步与图形渲染文档".to_string(),
                    note: "记录自定义矢量绘制和动画插值技巧".to_string(),
                    completed: false,
                    flagged: true,
                    priority: Priority::Normal,
                    category: Category::Study,
                    due_date: Some(tomorrow),
                    subtasks: vec![],
                    created_at: now,
                },
                TodoItem {
                    id: 4,
                    title: "给远控小工具增加快捷手势灵感".to_string(),
                    note: "双指滚动与单手快捷操作".to_string(),
                    completed: false,
                    flagged: false,
                    priority: Priority::Normal,
                    category: Category::Idea,
                    due_date: None,
                    subtasks: vec![],
                    created_at: now,
                },
            ],
        }
    }
}

impl AppData {
    pub fn storage_path() -> PathBuf {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("todos.json")
    }

    pub fn load() -> Self {
        let path = Self::storage_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<AppData>(&raw) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::storage_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
