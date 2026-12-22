use crate::model::{Category, Priority};
use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};

#[derive(Clone, Copy)]
pub struct IosPalette {
    pub bg: Color32,
    pub card: Color32,
    pub card_elevated: Color32,
    pub input_bg: Color32,
    pub divider: Color32,
    pub border: Color32,
    pub outer_border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub blue: Color32,
    pub red: Color32,
    pub orange: Color32,
    pub green: Color32,
    pub indigo: Color32,
    pub purple: Color32,
    pub teal: Color32,
    pub pill_bg: Color32,
    pub island_bg: Color32,
    pub card_shadow: Shadow,
    pub floating_shadow: Shadow,
}

impl IosPalette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                bg: Color32::from_rgb(14, 14, 16),
                card: Color32::from_rgb(28, 28, 32),
                card_elevated: Color32::from_rgb(38, 38, 43),
                input_bg: Color32::from_rgb(36, 36, 40),
                divider: Color32::from_rgb(52, 52, 56),
                border: Color32::from_rgb(48, 48, 54),
                outer_border: Color32::from_rgb(62, 62, 68),
                text_primary: Color32::from_rgb(245, 245, 247),
                text_secondary: Color32::from_rgb(152, 152, 160),
                text_muted: Color32::from_rgb(104, 104, 112),
                blue: Color32::from_rgb(10, 132, 255),
                red: Color32::from_rgb(255, 69, 58),
                orange: Color32::from_rgb(255, 159, 10),
                green: Color32::from_rgb(48, 209, 88),
                indigo: Color32::from_rgb(94, 92, 230),
                purple: Color32::from_rgb(191, 90, 242),
                teal: Color32::from_rgb(64, 200, 224),
                pill_bg: Color32::from_rgb(44, 44, 50),
                island_bg: Color32::from_rgb(26, 26, 30),
                card_shadow: Shadow {
                    offset: [0, 2],
                    blur: 10,
                    spread: 0,
                    color: Color32::from_black_alpha(70),
                },
                floating_shadow: Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                },
            }
        } else {
            Self {
                bg: Color32::from_rgb(242, 242, 247),
                card: Color32::from_rgb(255, 255, 255),
                card_elevated: Color32::from_rgb(248, 248, 252),
                input_bg: Color32::from_rgb(232, 232, 238),
                divider: Color32::from_rgb(232, 232, 237),
                border: Color32::from_rgb(228, 228, 234),
                outer_border: Color32::from_rgb(206, 206, 214),
                text_primary: Color32::from_rgb(24, 24, 28),
                text_secondary: Color32::from_rgb(130, 130, 138),
                text_muted: Color32::from_rgb(168, 168, 176),
                blue: Color32::from_rgb(0, 122, 255),
                red: Color32::from_rgb(255, 59, 48),
                orange: Color32::from_rgb(255, 149, 0),
                green: Color32::from_rgb(52, 199, 89),
                indigo: Color32::from_rgb(88, 86, 214),
                purple: Color32::from_rgb(175, 82, 222),
                teal: Color32::from_rgb(48, 176, 199),
                pill_bg: Color32::from_rgb(229, 229, 235),
                island_bg: Color32::from_rgb(20, 20, 24),
                card_shadow: Shadow {
                    offset: [0, 2],
                    blur: 10,
                    spread: 0,
                    color: Color32::from_black_alpha(14),
                },
                floating_shadow: Shadow {
                    offset: [0, 6],
                    blur: 20,
                    spread: 0,
                    color: Color32::from_black_alpha(26),
                },
            }
        }
    }

    pub fn priority_color(&self, p: Priority) -> Color32 {
        match p {
            Priority::Normal => self.blue,
            Priority::High => self.orange,
            Priority::Urgent => self.red,
        }
    }

    pub fn category_color(&self, c: Category) -> Color32 {
        match c {
            Category::Personal => self.green,
            Category::Work => self.blue,
            Category::Study => self.purple,
            Category::Idea => self.teal,
        }
    }
}

pub fn apply_ios_style(ctx: &egui::Context, dark: bool) -> IosPalette {
    let p = IosPalette::for_mode(dark);
    let mut visuals = if dark { Visuals::dark() } else { Visuals::light() };

    visuals.panel_fill = p.bg;
    visuals.window_fill = p.bg;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.card_elevated;
    visuals.override_text_color = Some(p.text_primary);
    visuals.selection.bg_fill = p.blue.gamma_multiply(0.22);
    visuals.selection.stroke = Stroke::new(1.0_f32, p.blue);

    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(12);

    visuals.widgets.inactive.bg_fill = p.pill_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = p.blue.gamma_multiply(0.14);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.blue.gamma_multiply(0.35));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = p.blue.gamma_multiply(0.24);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.blue);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.scroll.bar_width = 4.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);

    p
}
