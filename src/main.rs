#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_icon;
mod icons;
mod model;
mod theme;
mod ui;

use eframe::egui;
use std::sync::Arc;
use ui::IosTodoApp;

fn load_first_font(candidates: &[&str]) -> Option<Vec<u8>> {
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            return Some(bytes);
        }
    }
    None
}

fn configure_refined_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // 1. Delicate body typography: Segoe UI Semilight (Latin/numerals) + Microsoft YaHei Light (CJK)
    if let Some(bytes) = load_first_font(&[
        "C:\\Windows\\Fonts\\segoeuisl.ttf",
        "C:\\Windows\\Fonts\\segoeuil.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ]) {
        fonts
            .font_data
            .insert("latin_light".into(), Arc::new(egui::FontData::from_owned(bytes)));
    }

    if let Some(bytes) = load_first_font(&[
        "C:\\Windows\\Fonts\\msyhl.ttc",
        "C:\\Windows\\Fonts\\Dengl.ttf",
        "C:\\Windows\\Fonts\\msyh.ttc",
    ]) {
        fonts
            .font_data
            .insert("cjk_light".into(), Arc::new(egui::FontData::from_owned(bytes)));
    }

    // 2. Clean Medium/Regular typography for titles & big numbers
    if let Some(bytes) = load_first_font(&[
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\segoeuisl.ttf",
    ]) {
        fonts
            .font_data
            .insert("latin_med".into(), Arc::new(egui::FontData::from_owned(bytes)));
    }

    if let Some(bytes) = load_first_font(&[
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\Deng.ttf",
    ]) {
        fonts
            .font_data
            .insert("cjk_med".into(), Arc::new(egui::FontData::from_owned(bytes)));
    }

    // Wire Proportional = delicate light stack
    let prop = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    if fonts.font_data.contains_key("cjk_light") {
        prop.insert(0, "cjk_light".into());
    }
    if fonts.font_data.contains_key("latin_light") {
        prop.insert(0, "latin_light".into());
    }

    // Wire dedicated "medium" family for headings, task titles & counters
    let mut med_stack = Vec::new();
    if fonts.font_data.contains_key("latin_med") {
        med_stack.push("latin_med".into());
    }
    if fonts.font_data.contains_key("cjk_med") {
        med_stack.push("cjk_med".into());
    }
    if !med_stack.is_empty() {
        fonts
            .families
            .insert(egui::FontFamily::Name("medium".into()), med_stack);
    }

    // Wire Monospace with CJK fallback
    let mono = fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default();
    if fonts.font_data.contains_key("cjk_light") {
        mono.push("cjk_light".into());
    }

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("iOS Todo")
            .with_icon(app_icon::window_icon())
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_inner_size([440.0, 740.0])
            .with_min_inner_size([390.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "iOS Todo",
        options,
        Box::new(|cc| {
            configure_refined_fonts(&cc.egui_ctx);
            Ok(Box::new(IosTodoApp::new()))
        }),
    )
}
