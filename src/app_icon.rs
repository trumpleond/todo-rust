use crate::icons;
use eframe::egui::{Color32, CornerRadius, IconData, Painter, Pos2, Rect, Stroke, StrokeKind};
use std::sync::Arc;

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h)
}

fn blend(dst: [f32; 4], src: [f32; 4], alpha: f32) -> [f32; 4] {
    let a = (src[3] * alpha).clamp(0.0, 1.0);
    let inv = 1.0 - a;
    [
        src[0] * a + dst[0] * inv,
        src[1] * a + dst[1] * inv,
        src[2] * a + dst[2] * inv,
        (a + dst[3] * inv).clamp(0.0, 1.0),
    ]
}

fn sample_icon(u: f32, v: f32) -> [f32; 4] {
    let mut col = [0.0_f32; 4];

    let d_sq = sd_rounded_box(u, v, 0.90, 0.90, 0.40);
    if d_sq < 0.02 {
        let cov = ((-d_sq) / 0.02).clamp(0.0, 1.0);
        let t = ((v + 0.90) / 1.80).clamp(0.0, 1.0);
        let bg = [1.0 - t * 0.065, 1.0 - t * 0.055, 1.0 - t * 0.025, 1.0];
        col = blend(col, bg, cov);

        let rim = (1.0 - ((d_sq + 0.018).abs() / 0.022)).clamp(0.0, 1.0);
        col = blend(col, [0.80, 0.83, 0.90, 0.55], rim * cov);

        let rows: [(f32, [f32; 4], f32); 3] = [
            (-0.40, [0.00, 0.48, 1.00, 1.0], 0.54),
            (0.00, [1.00, 0.58, 0.00, 1.0], 0.54),
            (0.40, [1.00, 0.23, 0.19, 1.0], 0.34),
        ];

        for (ry, dot_col, bar_end) in rows {
            let d_dot = (u + 0.46).hypot(v - ry) - 0.125;
            if d_dot < 0.025 {
                let c = ((-d_dot) / 0.025).clamp(0.0, 1.0);
                col = blend(col, dot_col, c * cov);
            }
            let d_bar = sd_segment(u, v, -0.18, ry, bar_end, ry) - 0.058;
            if d_bar < 0.022 {
                let c = ((-d_bar) / 0.022).clamp(0.0, 1.0);
                col = blend(col, [0.76, 0.79, 0.85, 1.0], c * cov);
            }
        }
    }

    let bx = 0.48_f32;
    let by = 0.48_f32;
    let d_ring = (u - bx).hypot(v - by) - 0.36;
    if d_ring < 0.025 {
        let c = ((-d_ring) / 0.025).clamp(0.0, 1.0);
        col = blend(col, [1.0, 1.0, 1.0, 1.0], c);
    }
    let d_badge = (u - bx).hypot(v - by) - 0.30;
    if d_badge < 0.025 {
        let c = ((-d_badge) / 0.025).clamp(0.0, 1.0);
        col = blend(col, [0.20, 0.78, 0.35, 1.0], c);
    }
    let c1 = sd_segment(u, v, bx - 0.13, by + 0.01, bx - 0.03, by + 0.11);
    let c2 = sd_segment(u, v, bx - 0.03, by + 0.11, bx + 0.14, by - 0.09);
    let d_chk = c1.min(c2) - 0.045;
    if d_chk < 0.022 {
        let c = ((-d_chk) / 0.022).clamp(0.0, 1.0);
        col = blend(col, [1.0, 1.0, 1.0, 1.0], c);
    }

    col
}

/// High-res supersampled RGBA window/taskbar icon (128x128).
pub fn window_icon() -> Arc<IconData> {
    let size = 128u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0_f32; 4];
            for sy in 0..2 {
                for sx in 0..2 {
                    let fx = (x as f32 + (sx as f32 + 0.5) * 0.5) / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) * 0.5) / size as f32;
                    let s = sample_icon(fx * 2.0 - 1.0, fy * 2.0 - 1.0);
                    for i in 0..4 {
                        acc[i] += s[i] * 0.25;
                    }
                }
            }
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = (acc[0].clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 1] = (acc[1].clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 2] = (acc[2].clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 3] = (acc[3].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    Arc::new(IconData {
        rgba,
        width: size,
        height: size,
    })
}

/// Crisp vector iOS App Icon badge rendered in the app header.
pub fn draw_header_app_icon(painter: &Painter, rect: Rect, dark: bool) {
    let bg = if dark {
        Color32::from_rgb(38, 38, 44)
    } else {
        Color32::WHITE
    };
    let border = if dark {
        Color32::from_rgb(64, 64, 72)
    } else {
        Color32::from_rgb(218, 222, 232)
    };
    let bar_col = if dark {
        Color32::from_rgb(122, 126, 138)
    } else {
        Color32::from_rgb(194, 200, 214)
    };

    painter.rect(
        rect,
        CornerRadius::same(9),
        bg,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );

    let w = rect.width();
    let h = rect.height();
    let rows = [
        (0.28_f32, Color32::from_rgb(0, 122, 255), 0.78_f32),
        (0.50_f32, Color32::from_rgb(255, 149, 0), 0.78_f32),
        (0.72_f32, Color32::from_rgb(255, 59, 48), 0.62_f32),
    ];

    for (ry, dot_col, bar_end) in rows {
        let cy = rect.min.y + h * ry;
        let dot_c = Pos2::new(rect.min.x + w * 0.25, cy);
        painter.circle_filled(dot_c, w * 0.072, dot_col);
        painter.line_segment(
            [
                Pos2::new(rect.min.x + w * 0.40, cy),
                Pos2::new(rect.min.x + w * bar_end, cy),
            ],
            Stroke::new(2.0_f32, bar_col),
        );
    }

    // Mini green checkmark badge bottom-right
    let badge_c = Pos2::new(rect.max.x - w * 0.16, rect.max.y - h * 0.16);
    painter.circle_filled(badge_c, w * 0.21, bg);
    painter.circle_filled(badge_c, w * 0.17, Color32::from_rgb(52, 199, 89));
    icons::draw_check_icon(painter, badge_c, w * 0.22, Color32::WHITE);
}
