use crate::app_icon;
use crate::icons;
use crate::model::{AppData, Category, Priority, SmartFilter, SortMode, Subtask, TodoItem};
use crate::theme::{apply_ios_style, IosPalette};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Id, Layout,
    Margin, Pos2, Rect, ResizeDirection, RichText, ScrollArea, Sense, Stroke, StrokeKind, Vec2,
    ViewportCommand, WindowLevel,
};
use std::time::{Duration as StdDuration, Instant};

fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

const POMODORO_SECS: f32 = 25.0 * 60.0;

struct PomodoroState {
    active: bool,
    running: bool,
    remaining_secs: f32,
    last_tick: Option<Instant>,
    task_title: Option<String>,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            active: false,
            running: false,
            remaining_secs: POMODORO_SECS,
            last_tick: None,
            task_title: None,
        }
    }
}

impl PomodoroState {
    fn start_for(&mut self, title: Option<String>) {
        self.active = true;
        self.running = true;
        self.remaining_secs = POMODORO_SECS;
        self.last_tick = Some(Instant::now());
        self.task_title = title;
    }

    fn toggle_pause(&mut self) {
        if !self.active {
            self.start_for(None);
            return;
        }
        self.running = !self.running;
        self.last_tick = if self.running { Some(Instant::now()) } else { None };
    }

    fn stop(&mut self) {
        self.active = false;
        self.running = false;
        self.remaining_secs = POMODORO_SECS;
        self.last_tick = None;
        self.task_title = None;
    }

    fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        let now = Instant::now();
        if let Some(prev) = self.last_tick {
            let dt = (now - prev).as_secs_f32();
            self.remaining_secs = (self.remaining_secs - dt).max(0.0);
        }
        self.last_tick = Some(now);
        if self.remaining_secs <= 0.0 {
            self.running = false;
            self.last_tick = None;
            return true;
        }
        false
    }

    fn formatted(&self) -> String {
        let total = self.remaining_secs.ceil() as u32;
        format!("{:02}:{:02}", total / 60, total % 60)
    }

    fn progress(&self) -> f32 {
        1.0 - (self.remaining_secs / POMODORO_SECS).clamp(0.0, 1.0)
    }
}

pub struct IosTodoApp {
    data: AppData,
    smart_filter: SmartFilter,
    category_filter: Option<Category>,
    sort_mode: SortMode,
    search_query: String,
    expanded_id: Option<u64>,
    subtask_draft: String,
    draft_title: String,
    draft_priority: Priority,
    draft_category: Category,
    draft_due_offset: Option<i64>,
    always_on_top: bool,
    pomodoro: PomodoroState,
    focus_composer_next: bool,
}

impl IosTodoApp {
    pub fn new() -> Self {
        Self {
            data: AppData::load(),
            smart_filter: SmartFilter::Today,
            category_filter: None,
            sort_mode: SortMode::Default,
            search_query: String::new(),
            expanded_id: None,
            subtask_draft: String::new(),
            draft_title: String::new(),
            draft_priority: Priority::Normal,
            draft_category: Category::Work,
            draft_due_offset: Some(0),
            always_on_top: false,
            pomodoro: PomodoroState::default(),
            focus_composer_next: false,
        }
    }

    fn today() -> NaiveDate {
        Local::now().date_naive()
    }

    fn add_todo(&mut self) {
        let title = self.draft_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let today = Self::today();
        let due_date = self.draft_due_offset.map(|d| today + Duration::days(d));
        let item = TodoItem {
            id: self.data.next_id,
            title,
            note: String::new(),
            completed: false,
            flagged: self.smart_filter == SmartFilter::Flagged,
            priority: self.draft_priority,
            category: self.category_filter.unwrap_or(self.draft_category),
            due_date,
            subtasks: Vec::new(),
            created_at: Local::now(),
        };
        self.data.next_id += 1;
        self.data.items.insert(0, item);
        self.draft_title.clear();
        self.data.save();
    }

    fn format_today_cn() -> String {
        let now = Local::now();
        let weekday = match now.weekday() {
            Weekday::Mon => "周一",
            Weekday::Tue => "周二",
            Weekday::Wed => "周三",
            Weekday::Thu => "周四",
            Weekday::Fri => "周五",
            Weekday::Sat => "周六",
            Weekday::Sun => "周日",
        };
        format!("{}月{}日 · {}", now.month(), now.day(), weekday)
    }

    fn handle_frameless_resize(ctx: &egui::Context) {
        let screen = ctx.screen_rect();
        let margin = 6.0;
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        if let Some(pos) = pointer {
            let left = pos.x <= screen.min.x + margin;
            let right = pos.x >= screen.max.x - margin;
            let top = pos.y <= screen.min.y + margin;
            let bottom = pos.y >= screen.max.y - margin;

            let dir = match (left, right, top, bottom) {
                (true, _, true, _) => Some((ResizeDirection::NorthWest, CursorIcon::ResizeNwSe)),
                (_, true, true, _) => Some((ResizeDirection::NorthEast, CursorIcon::ResizeNeSw)),
                (true, _, _, true) => Some((ResizeDirection::SouthWest, CursorIcon::ResizeNeSw)),
                (_, true, _, true) => Some((ResizeDirection::SouthEast, CursorIcon::ResizeNwSe)),
                (true, _, _, _) => Some((ResizeDirection::West, CursorIcon::ResizeHorizontal)),
                (_, true, _, _) => Some((ResizeDirection::East, CursorIcon::ResizeHorizontal)),
                (_, _, true, _) => Some((ResizeDirection::North, CursorIcon::ResizeVertical)),
                (_, _, _, true) => Some((ResizeDirection::South, CursorIcon::ResizeVertical)),
                _ => None,
            };

            if let Some((resize_dir, cursor)) = dir {
                ctx.set_cursor_icon(cursor);
                if ctx.input(|i| i.pointer.primary_pressed()) {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(resize_dir));
                }
            }
        }
    }

    fn render_custom_titlebar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: &IosPalette) {
        let bar_h = 40.0;
        let (bar_rect, bar_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), bar_h),
            Sense::click_and_drag(),
        );

        if bar_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // Left: macOS-style traffic light dots (Close + Minimize)
        let dot_y = bar_rect.center().y;
        let close_pos = Pos2::new(bar_rect.min.x + 14.0, dot_y);
        let min_pos = Pos2::new(bar_rect.min.x + 34.0, dot_y);

        let close_rect = Rect::from_center_size(close_pos, Vec2::splat(16.0));
        let min_rect = Rect::from_center_size(min_pos, Vec2::splat(16.0));
        let close_resp = ui.interact(close_rect, Id::new("win_close"), Sense::click());
        let min_resp = ui.interact(min_rect, Id::new("win_min"), Sense::click());
        let dots_hovered = close_resp.hovered() || min_resp.hovered();

        ui.painter().circle_filled(close_pos, 6.2, Color32::from_rgb(255, 95, 87));
        ui.painter().circle_filled(min_pos, 6.2, Color32::from_rgb(254, 188, 46));
        if dots_hovered {
            icons::draw_close_icon(ui.painter(), close_pos, 8.0, Color32::from_rgb(90, 15, 10));
            ui.painter().line_segment(
                [Pos2::new(min_pos.x - 3.0, min_pos.y), Pos2::new(min_pos.x + 3.0, min_pos.y)],
                Stroke::new(1.4_f32, Color32::from_rgb(100, 65, 5)),
            );
        }
        if close_resp.clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if min_resp.clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }

        // Center: Dynamic Island Pomodoro capsule
        self.render_dynamic_island(ctx, ui, bar_rect, p);

        // Right: Pin & Theme vector icon buttons
        let theme_pos = Pos2::new(bar_rect.max.x - 16.0, dot_y);
        let pin_pos = Pos2::new(bar_rect.max.x - 46.0, dot_y);

        let theme_rect = Rect::from_center_size(theme_pos, Vec2::splat(26.0));
        let theme_resp = ui
            .interact(theme_rect, Id::new("btn_theme"), Sense::click())
            .on_hover_text(if self.data.dark_mode { "切换浅色模式" } else { "切换深色模式" });
        if theme_resp.hovered() {
            ui.painter().circle_filled(theme_pos, 13.0, p.pill_bg);
        }
        icons::draw_theme_icon(
            ui.painter(),
            theme_pos,
            15.0,
            if self.data.dark_mode { p.orange } else { p.indigo },
            self.data.dark_mode,
        );
        if theme_resp.clicked() {
            self.data.dark_mode = !self.data.dark_mode;
            self.data.save();
        }

        let pin_rect = Rect::from_center_size(pin_pos, Vec2::splat(26.0));
        let pin_resp = ui
            .interact(pin_rect, Id::new("btn_pin"), Sense::click())
            .on_hover_text(if self.always_on_top { "取消窗口置顶" } else { "窗口置顶悬浮" });
        if self.always_on_top {
            ui.painter().circle_filled(pin_pos, 13.0, p.orange.gamma_multiply(0.18));
        } else if pin_resp.hovered() {
            ui.painter().circle_filled(pin_pos, 13.0, p.pill_bg);
        }
        icons::draw_pin_icon(
            ui.painter(),
            pin_pos,
            15.0,
            if self.always_on_top { p.orange } else { p.text_secondary },
            self.always_on_top,
        );
        if pin_resp.clicked() {
            self.always_on_top = !self.always_on_top;
            let level = if self.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
        }
    }

    fn render_dynamic_island(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        bar_rect: Rect,
        p: &IosPalette,
    ) {
        let expand_t = ctx.animate_bool(Id::new("island_expand"), self.pomodoro.active);
        let width = egui::lerp(114.0..=214.0, expand_t);
        let height = 26.0;
        let island_rect = Rect::from_center_size(bar_rect.center(), Vec2::new(width, height));

        let painter = ui.painter();
        painter.rect(
            island_rect,
            CornerRadius::same(13),
            p.island_bg,
            Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
            StrokeKind::Inside,
        );

        if !self.pomodoro.active {
            let resp = ui
                .interact(island_rect, Id::new("island_idle"), Sense::click())
                .on_hover_text("点击开启 25 分钟番茄专注");
            let dot_pos = Pos2::new(island_rect.min.x + 15.0, island_rect.center().y);
            icons::draw_clock_icon(painter, dot_pos, 12.0, p.green);
            painter.text(
                Pos2::new(island_rect.center().x + 6.0, island_rect.center().y),
                Align2::CENTER_CENTER,
                format!("专注 · {}次", self.data.completed_pomodoros),
                FontId::proportional(11.5),
                Color32::from_rgb(235, 235, 240),
            );
            if resp.clicked() {
                self.pomodoro.start_for(None);
            }
        } else {
            let prog = self.pomodoro.progress();
            if prog > 0.01 {
                let fill_w = (island_rect.width() * prog).max(10.0);
                let prog_rect = Rect::from_min_size(island_rect.min, Vec2::new(fill_w, height));
                let tint = if self.pomodoro.running { p.green } else { p.orange };
                painter.rect_filled(prog_rect, CornerRadius::same(13), tint.gamma_multiply(0.24));
            }

            let status_color = if self.pomodoro.running { p.green } else { p.orange };
            painter.circle_filled(
                Pos2::new(island_rect.min.x + 14.0, island_rect.center().y),
                3.5,
                status_color,
            );

            painter.text(
                Pos2::new(island_rect.min.x + 25.0, island_rect.center().y),
                Align2::LEFT_CENTER,
                self.pomodoro.formatted(),
                FontId::monospace(12.5),
                Color32::WHITE,
            );

            if let Some(ref task) = self.pomodoro.task_title {
                let short: String = task.chars().take(6).collect();
                painter.text(
                    Pos2::new(island_rect.min.x + 74.0, island_rect.center().y),
                    Align2::LEFT_CENTER,
                    short,
                    FontId::proportional(11.0),
                    Color32::from_rgb(180, 180, 190),
                );
            }

            let pp_pos = Pos2::new(island_rect.max.x - 36.0, island_rect.center().y);
            let pp_rect = Rect::from_center_size(pp_pos, Vec2::splat(20.0));
            let pp_resp = ui
                .interact(pp_rect, Id::new("island_pp"), Sense::click())
                .on_hover_text(if self.pomodoro.running { "暂停" } else { "继续" });
            icons::draw_play_pause_icon(painter, pp_pos, 11.0, Color32::WHITE, self.pomodoro.running);
            if pp_resp.clicked() {
                self.pomodoro.toggle_pause();
            }

            let stop_pos = Pos2::new(island_rect.max.x - 14.0, island_rect.center().y);
            let stop_rect = Rect::from_center_size(stop_pos, Vec2::splat(20.0));
            let stop_resp = ui
                .interact(stop_rect, Id::new("island_stop"), Sense::click())
                .on_hover_text("结束专注");
            icons::draw_close_icon(painter, stop_pos, 11.0, Color32::from_rgb(180, 180, 190));
            if stop_resp.clicked() {
                self.pomodoro.stop();
            }
        }
    }

    fn render_header(&mut self, ui: &mut egui::Ui, p: &IosPalette) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            app_icon::draw_header_app_icon(ui.painter(), icon_rect, self.data.dark_mode);

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new("提醒事项")
                        .font(font_medium(22.0))
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(Self::format_today_cn())
                        .size(12.0)
                        .color(p.text_secondary),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                Frame::new()
                    .fill(p.input_bg)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            icons::draw_search_icon(
                                ui.painter(),
                                icon_rect.center(),
                                13.0,
                                p.text_secondary,
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text("搜索...")
                                    .frame(false)
                                    .desired_width(98.0),
                            );
                            if !self.search_query.is_empty() {
                                let (clr_rect, clr_resp) =
                                    ui.allocate_exact_size(Vec2::splat(14.0), Sense::click());
                                icons::draw_close_icon(
                                    ui.painter(),
                                    clr_rect.center(),
                                    10.0,
                                    p.text_secondary,
                                );
                                if clr_resp.clicked() {
                                    self.search_query.clear();
                                }
                            }
                        });
                    });
            });
        });
    }

    fn render_bento_grid(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: &IosPalette) {
        let today = Self::today();
        let today_num = today.day();
        let count_today = self
            .data
            .items
            .iter()
            .filter(|i| !i.completed && (i.is_due_today(today) || i.is_overdue(today)))
            .count();
        let count_sched = self
            .data
            .items
            .iter()
            .filter(|i| !i.completed && i.due_date.is_some())
            .count();
        let count_flagged = self
            .data
            .items
            .iter()
            .filter(|i| !i.completed && i.flagged)
            .count();
        let count_all = self.data.items.iter().filter(|i| !i.completed).count();

        let gap = 10.0;
        let card_w = ((ui.available_width() - gap) / 2.0).max(140.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if bento_card(
                ctx,
                ui,
                "bento_today",
                card_w,
                "今天",
                count_today,
                p.blue,
                self.smart_filter == SmartFilter::Today,
                p,
                |painter, c, color| icons::draw_calendar_icon(painter, c, 15.0, color, today_num),
            )
            .clicked()
            {
                self.smart_filter = SmartFilter::Today;
            }

            if bento_card(
                ctx,
                ui,
                "bento_sched",
                card_w,
                "计划",
                count_sched,
                p.red,
                self.smart_filter == SmartFilter::Scheduled,
                p,
                |painter, c, color| icons::draw_clock_icon(painter, c, 15.0, color),
            )
            .clicked()
            {
                self.smart_filter = SmartFilter::Scheduled;
            }
        });

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if bento_card(
                ctx,
                ui,
                "bento_flag",
                card_w,
                "旗标",
                count_flagged,
                p.orange,
                self.smart_filter == SmartFilter::Flagged,
                p,
                |painter, c, color| icons::draw_flag_icon(painter, c, 14.0, color, true),
            )
            .clicked()
            {
                self.smart_filter = SmartFilter::Flagged;
            }

            if bento_card(
                ctx,
                ui,
                "bento_all",
                card_w,
                "全部",
                count_all,
                p.indigo,
                self.smart_filter == SmartFilter::All,
                p,
                |painter, c, color| icons::draw_inbox_icon(painter, c, 15.0, color),
            )
            .clicked()
            {
                self.smart_filter = SmartFilter::All;
            }
        });
    }

    fn render_category_strip(&mut self, ui: &mut egui::Ui, p: &IosPalette) {
        let completed_count = self.data.items.iter().filter(|i| i.completed).count();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            if filter_pill(ui, "全部", None, self.category_filter.is_none(), p.blue, p).clicked() {
                self.category_filter = None;
            }
            for cat in Category::ALL {
                let c_color = p.category_color(cat);
                let selected = self.category_filter == Some(cat);
                if filter_pill(ui, cat.label(), Some(c_color), selected, c_color, p).clicked() {
                    self.category_filter = if selected { None } else { Some(cat) };
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let is_comp = self.smart_filter == SmartFilter::Completed;
                if filter_pill(
                    ui,
                    &format!("已完成 {}", completed_count),
                    Some(p.green),
                    is_comp,
                    p.green,
                    p,
                )
                .clicked()
                {
                    self.smart_filter = if is_comp {
                        SmartFilter::All
                    } else {
                        SmartFilter::Completed
                    };
                }
            });
        });
    }

    fn render_list_section_header(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: &IosPalette) {
        let total = self.data.items.len();
        let done = self.data.items.iter().filter(|i| i.completed).count();
        let target_ratio = if total > 0 { done as f32 / total as f32 } else { 0.0 };
        let anim_ratio = ctx.animate_value_with_time(Id::new("prog_bar"), target_ratio, 0.25);

        ui.horizontal(|ui| {
            let mut heading = self.smart_filter.label().to_string();
            if let Some(cat) = self.category_filter {
                heading.push_str(&format!(" · {}", cat.label()));
            }
            ui.label(
                RichText::new(heading)
                    .font(font_medium(15.0))
                    .color(p.text_primary),
            );

            if total > 0 {
                ui.label(
                    RichText::new(format!("{:.0}%", anim_ratio * 100.0))
                        .size(11.5)
                        .color(p.green),
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (sort_rect, sort_resp) =
                    ui.allocate_exact_size(Vec2::new(76.0, 22.0), Sense::click());
                if sort_resp.hovered() {
                    ui.painter()
                        .rect_filled(sort_rect, CornerRadius::same(8), p.pill_bg);
                }
                icons::draw_sort_icon(
                    ui.painter(),
                    Pos2::new(sort_rect.min.x + 12.0, sort_rect.center().y),
                    12.0,
                    p.text_secondary,
                );
                ui.painter().text(
                    Pos2::new(sort_rect.min.x + 24.0, sort_rect.center().y),
                    Align2::LEFT_CENTER,
                    self.sort_mode.label(),
                    FontId::proportional(11.5),
                    p.text_secondary,
                );
                if sort_resp.clicked() {
                    self.sort_mode = self.sort_mode.next();
                }
            });
        });

        if total > 0 {
            let bar_h = 4.0;
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), bar_h), Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(2), p.divider);
            if anim_ratio > 0.005 {
                let fill_rect = Rect::from_min_size(
                    rect.min,
                    Vec2::new((rect.width() * anim_ratio).max(6.0), bar_h),
                );
                ui.painter()
                    .rect_filled(fill_rect, CornerRadius::same(2), p.green);
            }
        }
    }

    fn visible_item_ids(&self) -> Vec<u64> {
        let today = Self::today();
        let query = self.search_query.trim().to_lowercase();

        let mut refs: Vec<&TodoItem> = self
            .data
            .items
            .iter()
            .filter(|item| {
                let match_smart = match self.smart_filter {
                    SmartFilter::Today => {
                        !item.completed && (item.is_due_today(today) || item.is_overdue(today))
                    }
                    SmartFilter::Scheduled => !item.completed && item.due_date.is_some(),
                    SmartFilter::Flagged => !item.completed && item.flagged,
                    SmartFilter::All => !item.completed,
                    SmartFilter::Completed => item.completed,
                };
                let match_cat = self
                    .category_filter
                    .map_or(true, |c| item.category == c);
                let match_search = query.is_empty()
                    || item.title.to_lowercase().contains(&query)
                    || item.note.to_lowercase().contains(&query)
                    || item
                        .subtasks
                        .iter()
                        .any(|s| s.title.to_lowercase().contains(&query));
                match_smart && match_cat && match_search
            })
            .collect();

        match self.sort_mode {
            SortMode::Default => {}
            SortMode::Priority => {
                refs.sort_by_key(|i| (i.priority.rank(), !i.flagged));
            }
            SortMode::DueDate => {
                refs.sort_by_key(|i| {
                    (
                        i.due_date.is_none(),
                        i.due_date.unwrap_or(today + Duration::days(3650)),
                    )
                });
            }
        }

        refs.into_iter().map(|i| i.id).collect()
    }

    fn render_todo_list(&mut self, ui: &mut egui::Ui, p: &IosPalette) {
        let today = Self::today();
        let visible_ids = self.visible_item_ids();
        let mut changed = false;
        let mut delete_id: Option<u64> = None;
        let mut focus_task: Option<String> = None;
        let mut next_subtask_id = self.data.next_id;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if visible_ids.is_empty() {
                    Frame::new()
                        .fill(p.card)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .shadow(p.card_shadow)
                        .inner_margin(Margin::symmetric(16, 40))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                let (icon_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                                ui.painter().circle_filled(
                                    icon_r.center(),
                                    17.0,
                                    p.green.gamma_multiply(0.14),
                                );
                                icons::draw_check_icon(
                                    ui.painter(),
                                    icon_r.center(),
                                    18.0,
                                    p.green,
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("一切井井有条")
                                        .size(15.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new("当前视图暂无提醒，可在底部快速添加")
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                            });
                        });
                    return;
                }

                Frame::new()
                    .fill(p.card)
                    .corner_radius(CornerRadius::same(16))
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .shadow(p.card_shadow)
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let count = visible_ids.len();
                        for (idx, id) in visible_ids.iter().enumerate() {
                            if let Some(item) = self.data.items.iter_mut().find(|i| i.id == *id) {
                                let accent = p.priority_color(item.priority);
                                let is_expanded = self.expanded_id == Some(item.id);

                                let row_total_w = ui.available_width();
                                let right_actions_w = if !item.completed { 82.0 } else { 56.0 };
                                let middle_w = (row_total_w - 30.0 - right_actions_w).max(110.0);

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;

                                    if ios_checkbox(ui, item.completed, accent, p.divider).clicked()
                                    {
                                        item.completed = !item.completed;
                                        changed = true;
                                    }

                                    let content_resp = ui
                                        .allocate_ui_with_layout(
                                            Vec2::new(middle_w, 0.0),
                                            Layout::top_down(Align::LEFT),
                                            |ui| {
                                                ui.set_width(middle_w);
                                                ui.set_max_width(middle_w);
                                                ui.spacing_mut().item_spacing.y = 3.0;

                                                ui.horizontal_wrapped(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    let prio_badge = item.priority.badge();
                                                    if !prio_badge.is_empty() && !item.completed {
                                                        ui.label(
                                                            RichText::new(prio_badge)
                                                                .size(14.0)
                                                                .strong()
                                                                .color(accent),
                                                        );
                                                    }
                                                    let mut rt =
                                                        RichText::new(&item.title)
                                                            .font(font_medium(13.8));
                                                    if item.completed {
                                                        rt =
                                                            rt.strikethrough().color(p.text_muted);
                                                    } else {
                                                        rt = rt.color(p.text_primary);
                                                    }
                                                    ui.add(egui::Label::new(rt).wrap());
                                                });

                                                if !item.note.is_empty() && !is_expanded {
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&item.note)
                                                                .size(11.8)
                                                                .color(p.text_secondary),
                                                        )
                                                        .truncate(),
                                                    );
                                                }

                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 8.0;

                                                    let cat_color = p.category_color(item.category);
                                                    let (dot_r, _) = ui.allocate_exact_size(
                                                        Vec2::splat(7.0),
                                                        Sense::hover(),
                                                    );
                                                    ui.painter().circle_filled(
                                                        dot_r.center(),
                                                        3.2,
                                                        cat_color,
                                                    );
                                                    ui.label(
                                                        RichText::new(item.category.label())
                                                            .size(11.0)
                                                            .color(p.text_secondary),
                                                    );

                                                    if let Some((due_text, overdue)) =
                                                        item.due_label(today)
                                                    {
                                                        let due_color = if overdue {
                                                            p.red
                                                        } else if item.is_due_today(today) {
                                                            p.blue
                                                        } else {
                                                            p.text_secondary
                                                        };
                                                        ui.label(
                                                            RichText::new(due_text)
                                                                .size(11.0)
                                                                .color(due_color),
                                                        );
                                                    }

                                                    if !item.subtasks.is_empty() {
                                                        let s_done = item
                                                            .subtasks
                                                            .iter()
                                                            .filter(|s| s.done)
                                                            .count();
                                                        let s_total = item.subtasks.len();
                                                        let s_color = if s_done == s_total {
                                                            p.green
                                                        } else {
                                                            p.text_secondary
                                                        };
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "子任务 {}/{}",
                                                                s_done, s_total
                                                            ))
                                                            .size(11.0)
                                                            .color(s_color),
                                                        );
                                                    }
                                                });
                                            },
                                        )
                                        .response
                                        .interact(Sense::click());

                                    if content_resp.clicked() {
                                        if is_expanded {
                                            self.expanded_id = None;
                                        } else {
                                            self.expanded_id = Some(item.id);
                                            self.subtask_draft.clear();
                                        }
                                    }

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;

                                        let (chev_r, chev_resp) = ui.allocate_exact_size(
                                            Vec2::splat(22.0),
                                            Sense::click(),
                                        );
                                        if chev_resp.hovered() {
                                            ui.painter().circle_filled(
                                                chev_r.center(),
                                                11.0,
                                                p.pill_bg,
                                            );
                                        }
                                        icons::draw_chevron_icon(
                                            ui.painter(),
                                            chev_r.center(),
                                            12.0,
                                            p.text_secondary,
                                            is_expanded,
                                        );
                                        if chev_resp.on_hover_text("展开详情与子任务").clicked() {
                                            if is_expanded {
                                                self.expanded_id = None;
                                            } else {
                                                self.expanded_id = Some(item.id);
                                                self.subtask_draft.clear();
                                            }
                                        }

                                        let (flag_r, flag_resp) = ui.allocate_exact_size(
                                            Vec2::splat(22.0),
                                            Sense::click(),
                                        );
                                        if flag_resp.hovered() {
                                            ui.painter().circle_filled(
                                                flag_r.center(),
                                                11.0,
                                                p.orange.gamma_multiply(0.14),
                                            );
                                        }
                                        icons::draw_flag_icon(
                                            ui.painter(),
                                            flag_r.center(),
                                            13.0,
                                            if item.flagged {
                                                p.orange
                                            } else {
                                                p.text_muted
                                            },
                                            item.flagged,
                                        );
                                        if flag_resp.on_hover_text("旗标").clicked() {
                                            item.flagged = !item.flagged;
                                            changed = true;
                                        }

                                        if !item.completed {
                                            let (foc_r, foc_resp) = ui.allocate_exact_size(
                                                Vec2::splat(22.0),
                                                Sense::click(),
                                            );
                                            if foc_resp.hovered() {
                                                ui.painter().circle_filled(
                                                    foc_r.center(),
                                                    11.0,
                                                    p.blue.gamma_multiply(0.14),
                                                );
                                            }
                                            icons::draw_clock_icon(
                                                ui.painter(),
                                                foc_r.center(),
                                                13.0,
                                                if foc_resp.hovered() {
                                                    p.blue
                                                } else {
                                                    p.text_muted
                                                },
                                            );
                                            if foc_resp.on_hover_text("专注此任务 (25分钟)").clicked()
                                            {
                                                focus_task = Some(item.title.clone());
                                            }
                                        }
                                    });
                                });

                                if is_expanded {
                                    ui.add_space(6.0);
                                    Frame::new()
                                        .fill(p.card_elevated)
                                        .corner_radius(CornerRadius::same(12))
                                        .stroke(Stroke::new(1.0_f32, p.divider))
                                        .inner_margin(Margin::symmetric(10, 10))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 7.0;

                                            Frame::new()
                                                .fill(p.card)
                                                .corner_radius(CornerRadius::same(9))
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    let t_resp = ui.add(
                                                        egui::TextEdit::singleline(&mut item.title)
                                                            .hint_text("任务标题")
                                                            .frame(false)
                                                            .desired_width(ui.available_width()),
                                                    );
                                                    if t_resp.changed() {
                                                        changed = true;
                                                    }
                                                });

                                            Frame::new()
                                                .fill(p.card)
                                                .corner_radius(CornerRadius::same(9))
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    let n_resp = ui.add(
                                                        egui::TextEdit::singleline(&mut item.note)
                                                            .hint_text("添加备注说明...")
                                                            .frame(false)
                                                            .desired_width(ui.available_width()),
                                                    );
                                                    if n_resp.changed() {
                                                        changed = true;
                                                    }
                                                });

                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing.x = 5.0;
                                                ui.label(
                                                    RichText::new("截止:")
                                                        .size(11.5)
                                                        .color(p.text_secondary),
                                                );
                                                let due_opts: [(&str, Option<NaiveDate>); 4] = [
                                                    ("无", None),
                                                    ("今天", Some(today)),
                                                    ("明天", Some(today + Duration::days(1))),
                                                    ("下周", Some(today + Duration::days(7))),
                                                ];
                                                for (lbl, target) in due_opts {
                                                    let sel = item.due_date == target;
                                                    if mini_chip(ui, lbl, sel, p.blue, p).clicked()
                                                    {
                                                        item.due_date = target;
                                                        changed = true;
                                                    }
                                                }
                                            });

                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing.x = 5.0;
                                                for prio in [
                                                    Priority::Normal,
                                                    Priority::High,
                                                    Priority::Urgent,
                                                ] {
                                                    let c = p.priority_color(prio);
                                                    if mini_chip(
                                                        ui,
                                                        prio.label(),
                                                        item.priority == prio,
                                                        c,
                                                        p,
                                                    )
                                                    .clicked()
                                                    {
                                                        item.priority = prio;
                                                        changed = true;
                                                    }
                                                }
                                                ui.add_space(4.0);
                                                for cat in Category::ALL {
                                                    let c = p.category_color(cat);
                                                    if mini_chip(
                                                        ui,
                                                        cat.label(),
                                                        item.category == cat,
                                                        c,
                                                        p,
                                                    )
                                                    .clicked()
                                                    {
                                                        item.category = cat;
                                                        changed = true;
                                                    }
                                                }
                                            });

                                            let mut remove_sub_idx: Option<usize> = None;
                                            for (s_idx, sub) in
                                                item.subtasks.iter_mut().enumerate()
                                            {
                                                ui.horizontal(|ui| {
                                                    if ios_small_checkbox(
                                                        ui, sub.done, p.green, p.divider,
                                                    )
                                                    .clicked()
                                                    {
                                                        sub.done = !sub.done;
                                                        changed = true;
                                                    }
                                                    let mut srt =
                                                        RichText::new(&sub.title).size(12.5);
                                                    if sub.done {
                                                        srt = srt
                                                            .strikethrough()
                                                            .color(p.text_muted);
                                                    } else {
                                                        srt = srt.color(p.text_primary);
                                                    }
                                                    ui.label(srt);
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            let (dr, dresp) = ui
                                                                .allocate_exact_size(
                                                                    Vec2::splat(16.0),
                                                                    Sense::click(),
                                                                );
                                                            icons::draw_close_icon(
                                                                ui.painter(),
                                                                dr.center(),
                                                                9.0,
                                                                p.text_muted,
                                                            );
                                                            if dresp.clicked() {
                                                                remove_sub_idx = Some(s_idx);
                                                            }
                                                        },
                                                    );
                                                });
                                            }
                                            if let Some(rm) = remove_sub_idx {
                                                item.subtasks.remove(rm);
                                                changed = true;
                                            }

                                            ui.horizontal(|ui| {
                                                let mut enter_sub = false;
                                                Frame::new()
                                                    .fill(p.card)
                                                    .corner_radius(CornerRadius::same(9))
                                                    .stroke(Stroke::new(1.0_f32, p.border))
                                                    .inner_margin(Margin::symmetric(10, 5))
                                                    .show(ui, |ui| {
                                                        let sub_resp = ui.add(
                                                            egui::TextEdit::singleline(
                                                                &mut self.subtask_draft,
                                                            )
                                                            .hint_text("+ 添加子任务 (回车)")
                                                            .frame(false)
                                                            .desired_width(
                                                                (ui.available_width() - 60.0)
                                                                    .max(100.0),
                                                            ),
                                                        );
                                                        enter_sub = sub_resp.lost_focus()
                                                            && ui.input(|i| {
                                                                i.key_pressed(egui::Key::Enter)
                                                            });
                                                    });
                                                let click_sub = mini_chip(
                                                    ui,
                                                    "添加",
                                                    !self.subtask_draft.trim().is_empty(),
                                                    p.blue,
                                                    p,
                                                )
                                                .clicked();
                                                if (enter_sub || click_sub)
                                                    && !self.subtask_draft.trim().is_empty()
                                                {
                                                    item.subtasks.push(Subtask {
                                                        id: next_subtask_id,
                                                        title: self
                                                            .subtask_draft
                                                            .trim()
                                                            .to_string(),
                                                        done: false,
                                                    });
                                                    next_subtask_id += 1;
                                                    self.subtask_draft.clear();
                                                    changed = true;
                                                }
                                            });

                                            ui.horizontal(|ui| {
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        let (tr_r, tr_resp) = ui
                                                            .allocate_exact_size(
                                                                Vec2::new(66.0, 22.0),
                                                                Sense::click(),
                                                            );
                                                        if tr_resp.hovered() {
                                                            ui.painter().rect_filled(
                                                                tr_r,
                                                                CornerRadius::same(7),
                                                                p.red.gamma_multiply(0.14),
                                                            );
                                                        }
                                                        icons::draw_trash_icon(
                                                            ui.painter(),
                                                            Pos2::new(
                                                                tr_r.min.x + 12.0,
                                                                tr_r.center().y,
                                                            ),
                                                            12.0,
                                                            p.red,
                                                        );
                                                        ui.painter().text(
                                                            Pos2::new(
                                                                tr_r.min.x + 23.0,
                                                                tr_r.center().y,
                                                            ),
                                                            Align2::LEFT_CENTER,
                                                            "删除任务",
                                                            FontId::proportional(11.5),
                                                            p.red,
                                                        );
                                                        if tr_resp.clicked() {
                                                            delete_id = Some(item.id);
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                }

                                if idx + 1 < count {
                                    ui.add_space(6.0);
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 1.0),
                                        Sense::hover(),
                                    );
                                    ui.painter().line_segment(
                                        [
                                            Pos2::new(rect.min.x + 32.0, rect.min.y),
                                            Pos2::new(rect.max.x, rect.min.y),
                                        ],
                                        Stroke::new(1.0_f32, p.divider),
                                    );
                                    ui.add_space(6.0);
                                }
                            }
                        }
                    });
                ui.add_space(12.0);
            });

        if next_subtask_id != self.data.next_id {
            self.data.next_id = next_subtask_id;
        }
        if let Some(title) = focus_task {
            self.pomodoro.start_for(Some(title));
        }
        if let Some(id) = delete_id {
            self.data.items.retain(|i| i.id != id);
            if self.expanded_id == Some(id) {
                self.expanded_id = None;
            }
            changed = true;
        }
        if changed {
            self.data.save();
        }
    }

    fn render_floating_composer(&mut self, ui: &mut egui::Ui, p: &IosPalette) {
        let completed_count = self.data.items.iter().filter(|i| i.completed).count();

        Frame::new()
            .fill(p.card)
            .corner_radius(CornerRadius::same(18))
            .stroke(Stroke::new(1.0_f32, p.border))
            .shadow(p.floating_shadow)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let input = egui::TextEdit::singleline(&mut self.draft_title)
                        .hint_text("新建提醒事项... (Ctrl+N 聚焦，回车添加)")
                        .frame(false)
                        .desired_width(ui.available_width() - 36.0);
                    let resp = ui.add(input);
                    if self.focus_composer_next {
                        resp.request_focus();
                        self.focus_composer_next = false;
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.add_todo();
                        resp.request_focus();
                    }

                    let can_add = !self.draft_title.trim().is_empty();
                    let (btn_rect, btn_resp) =
                        ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                    let bg = if can_add { p.blue } else { p.pill_bg };
                    let fg = if can_add { Color32::WHITE } else { p.text_muted };
                    ui.painter().circle_filled(btn_rect.center(), 14.0, bg);
                    icons::draw_plus_icon(ui.painter(), btn_rect.center(), 15.0, fg);
                    if btn_resp.clicked() && can_add {
                        self.add_todo();
                    }
                });

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    let (due_lbl, due_color) = match self.draft_due_offset {
                        Some(0) => ("今天", p.blue),
                        Some(1) => ("明天", p.indigo),
                        _ => ("无日期", p.text_secondary),
                    };
                    if mini_chip(ui, due_lbl, self.draft_due_offset.is_some(), due_color, p)
                        .clicked()
                    {
                        self.draft_due_offset = match self.draft_due_offset {
                            Some(0) => Some(1),
                            Some(1) => None,
                            _ => Some(0),
                        };
                    }

                    let p_color = p.priority_color(self.draft_priority);
                    if mini_chip(
                        ui,
                        self.draft_priority.label(),
                        self.draft_priority != Priority::Normal,
                        p_color,
                        p,
                    )
                    .clicked()
                    {
                        self.draft_priority = self.draft_priority.next();
                    }

                    let active_cat = self.category_filter.unwrap_or(self.draft_category);
                    let c_color = p.category_color(active_cat);
                    if mini_chip(ui, active_cat.label(), true, c_color, p).clicked() {
                        self.draft_category = active_cat.next();
                        self.category_filter = None;
                    }

                    if completed_count > 0 {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("清除已完成({})", completed_count))
                                            .size(11.5)
                                            .color(p.red),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                self.data.items.retain(|i| !i.completed);
                                self.data.save();
                            }
                        });
                    }
                });
            });
    }
}

impl eframe::App for IosTodoApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.pomodoro.tick() {
            self.data.completed_pomodoros += 1;
            self.data.save();
        }
        if self.pomodoro.running {
            ctx.request_repaint_after(StdDuration::from_millis(250));
        }

        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
            self.focus_composer_next = true;
        }

        Self::handle_frameless_resize(ctx);
        let p = apply_ios_style(ctx, self.data.dark_mode);

        let outer_frame = Frame::new()
            .fill(p.bg)
            .corner_radius(CornerRadius::same(18))
            .stroke(Stroke::new(1.0_f32, p.outer_border));

        egui::CentralPanel::default()
            .frame(outer_frame)
            .show(ctx, |ui| {
                self.render_custom_titlebar(ctx, ui, &p);

                let (hr, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().line_segment(
                    [hr.left_center(), hr.right_center()],
                    Stroke::new(1.0_f32, p.divider.gamma_multiply(0.6)),
                );

                egui::TopBottomPanel::bottom("floating_composer_panel")
                    .show_separator_line(false)
                    .frame(
                        Frame::new()
                            .fill(Color32::TRANSPARENT)
                            .inner_margin(Margin::symmetric(14, 12)),
                    )
                    .show_inside(ui, |ui| {
                        self.render_floating_composer(ui, &p);
                    });

                egui::CentralPanel::default()
                    .frame(
                        Frame::new()
                            .fill(Color32::TRANSPARENT)
                            .inner_margin(Margin {
                                left: 16,
                                right: 16,
                                top: 10,
                                bottom: 4,
                            }),
                    )
                    .show_inside(ui, |ui| {
                        self.render_header(ui, &p);
                        ui.add_space(10.0);
                        self.render_bento_grid(ctx, ui, &p);
                        ui.add_space(10.0);
                        self.render_category_strip(ui, &p);
                        ui.add_space(8.0);
                        self.render_list_section_header(ctx, ui, &p);
                        ui.add_space(8.0);
                        self.render_todo_list(ui, &p);
                    });
            });
    }
}

#[allow(clippy::too_many_arguments)]
fn bento_card<F>(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    id_salt: &str,
    width: f32,
    title: &str,
    count: usize,
    accent: Color32,
    selected: bool,
    p: &IosPalette,
    draw_icon: F,
) -> egui::Response
where
    F: FnOnce(&egui::Painter, Pos2, Color32),
{
    let height = 68.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hover_t = ctx.animate_bool(Id::new(id_salt), resp.hovered() && !selected);
    let painter = ui.painter();

    let shadow_shape = p.card_shadow.as_shape(rect, CornerRadius::same(16));
    painter.add(shadow_shape);

    let fill = if selected {
        accent
    } else if hover_t > 0.01 {
        p.card_elevated
    } else {
        p.card
    };
    let border = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, p.border)
    };

    painter.rect(rect, CornerRadius::same(16), fill, border, StrokeKind::Inside);

    let badge_center = Pos2::new(rect.min.x + 25.0, rect.min.y + 23.0);
    let badge_bg = if selected { Color32::WHITE } else { accent };
    let badge_fg = if selected { accent } else { Color32::WHITE };
    painter.circle_filled(badge_center, 13.5, badge_bg);
    draw_icon(painter, badge_center, badge_fg);

    let count_color = if selected {
        Color32::WHITE
    } else {
        p.text_primary
    };
    painter.text(
        Pos2::new(rect.max.x - 14.0, rect.min.y + 23.0),
        Align2::RIGHT_CENTER,
        count.to_string(),
        font_medium(24.0),
        count_color,
    );

    let title_color = if selected {
        Color32::WHITE.gamma_multiply(0.94)
    } else {
        p.text_secondary
    };
    painter.text(
        Pos2::new(rect.min.x + 14.0, rect.max.y - 16.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.0),
        title_color,
    );

    resp
}

fn filter_pill(
    ui: &mut egui::Ui,
    label: &str,
    dot_color: Option<Color32>,
    selected: bool,
    accent: Color32,
    p: &IosPalette,
) -> egui::Response {
    let fill = if selected { accent } else { p.card };
    let fg = if selected {
        Color32::WHITE
    } else {
        p.text_secondary
    };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, p.border)
    };

    let text_w = label.chars().count() as f32 * 10.5 + if dot_color.is_some() { 14.0 } else { 0.0 };
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(text_w.max(42.0) + 12.0, 24.0), Sense::click());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(12), fill, stroke, StrokeKind::Inside);

    if let Some(dc) = dot_color {
        let dot_c = if selected { Color32::WHITE } else { dc };
        painter.circle_filled(Pos2::new(rect.min.x + 11.0, rect.center().y), 3.2, dot_c);
        painter.text(
            Pos2::new(rect.min.x + 18.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.5),
            fg,
        );
    } else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(11.5),
            fg,
        );
    }

    resp
}

fn mini_chip(
    ui: &mut egui::Ui,
    text: &str,
    active: bool,
    accent: Color32,
    p: &IosPalette,
) -> egui::Response {
    let fill = if active {
        accent.gamma_multiply(0.16)
    } else {
        p.pill_bg.gamma_multiply(0.7)
    };
    let fg = if active { accent } else { p.text_secondary };
    ui.add(
        egui::Button::new(RichText::new(text).size(11.5).color(fg))
            .fill(fill)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(9)),
    )
}

fn ios_checkbox(
    ui: &mut egui::Ui,
    checked: bool,
    accent: Color32,
    unchecked_border: Color32,
) -> egui::Response {
    let size = Vec2::splat(22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let center = rect.center();
    let radius = 9.5;

    if checked {
        painter.circle_filled(center, radius, accent);
        icons::draw_check_icon(painter, center, 13.0, Color32::WHITE);
    } else {
        let stroke_color = if resp.hovered() {
            accent
        } else {
            unchecked_border
        };
        painter.circle_stroke(center, radius, Stroke::new(1.8_f32, stroke_color));
    }
    resp
}

fn ios_small_checkbox(
    ui: &mut egui::Ui,
    checked: bool,
    accent: Color32,
    unchecked_border: Color32,
) -> egui::Response {
    let size = Vec2::splat(16.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let center = rect.center();
    let radius = 6.8;

    if checked {
        painter.circle_filled(center, radius, accent);
        icons::draw_check_icon(painter, center, 9.5, Color32::WHITE);
    } else {
        let stroke_color = if resp.hovered() {
            accent
        } else {
            unchecked_border
        };
        painter.circle_stroke(center, radius, Stroke::new(1.5_f32, stroke_color));
    }
    resp
}
