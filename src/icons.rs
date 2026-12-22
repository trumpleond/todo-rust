use eframe::egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Crisp vector calendar icon showing today's day number.
pub fn draw_calendar_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, day: u32) {
    let half = size * 0.48;
    let rect = Rect::from_center_size(center, Vec2::splat(half * 2.0));
    painter.rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(1.5_f32, color),
        StrokeKind::Inside,
    );
    // Top header bar
    let header_h = rect.height() * 0.30;
    let header = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + header_h));
    painter.rect_filled(header, CornerRadius::same(2), color);
    // Day number
    painter.text(
        Pos2::new(center.x, center.y + size * 0.14),
        Align2::CENTER_CENTER,
        day.to_string(),
        FontId::proportional(size * 0.48),
        color,
    );
}

/// Crisp vector clock / schedule icon.
pub fn draw_clock_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.44;
    let stroke = Stroke::new(1.6_f32, color);
    painter.circle_stroke(center, r, stroke);
    painter.line_segment(
        [center, Pos2::new(center.x, center.y - r * 0.56)],
        stroke,
    );
    painter.line_segment(
        [center, Pos2::new(center.x + r * 0.44, center.y + r * 0.18)],
        stroke,
    );
}

/// Crisp vector flag icon.
pub fn draw_flag_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, filled: bool) {
    let s = size * 0.42;
    let pole_x = center.x - s * 0.55;
    let top_y = center.y - s * 0.85;
    let bot_y = center.y + s * 0.85;
    let stroke = Stroke::new(1.6_f32, color);

    // Pole
    painter.line_segment([Pos2::new(pole_x, top_y), Pos2::new(pole_x, bot_y)], stroke);

    // Pennant polygon
    let pts = vec![
        Pos2::new(pole_x + 0.5, top_y),
        Pos2::new(center.x + s * 0.85, top_y + s * 0.32),
        Pos2::new(pole_x + 0.5, top_y + s * 0.92),
    ];
    if filled {
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    } else {
        painter.add(Shape::closed_line(pts, stroke));
    }
}

/// Crisp vector inbox / tray icon for "All".
pub fn draw_inbox_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let half = size * 0.44;
    let rect = Rect::from_center_size(center, Vec2::splat(half * 2.0));
    let stroke = Stroke::new(1.5_f32, color);
    painter.rect_stroke(rect, CornerRadius::same(3), stroke, StrokeKind::Inside);

    // Inner divider tray dip
    let mid_y = center.y + half * 0.10;
    let pts = vec![
        Pos2::new(rect.min.x + 1.0, mid_y),
        Pos2::new(center.x - half * 0.32, mid_y),
        Pos2::new(center.x - half * 0.18, mid_y + half * 0.28),
        Pos2::new(center.x + half * 0.18, mid_y + half * 0.28),
        Pos2::new(center.x + half * 0.32, mid_y),
        Pos2::new(rect.max.x - 1.0, mid_y),
    ];
    painter.add(Shape::line(pts, stroke));
}

/// Crisp vector checkmark icon.
pub fn draw_check_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.38;
    let stroke = Stroke::new(2.0_f32, color);
    let p1 = Pos2::new(center.x - s * 0.85, center.y + s * 0.05);
    let p2 = Pos2::new(center.x - s * 0.20, center.y + s * 0.72);
    let p3 = Pos2::new(center.x + s * 0.92, center.y - s * 0.65);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

/// Crisp vector magnifying glass icon.
pub fn draw_search_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.30;
    let c = Pos2::new(center.x - size * 0.10, center.y - size * 0.10);
    let stroke = Stroke::new(1.5_f32, color);
    painter.circle_stroke(c, r, stroke);
    let handle_start = Pos2::new(c.x + r * 0.72, c.y + r * 0.72);
    let handle_end = Pos2::new(center.x + size * 0.36, center.y + size * 0.36);
    painter.line_segment([handle_start, handle_end], stroke);
}

/// Crisp vector sun (for dark->light) or moon (for light->dark) icon.
pub fn draw_theme_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, is_dark: bool) {
    let stroke = Stroke::new(1.5_f32, color);
    if is_dark {
        // Sun
        let r = size * 0.23;
        painter.circle_stroke(center, r, stroke);
        for i in 0..8 {
            let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
            let dir = Vec2::new(angle.cos(), angle.sin());
            painter.line_segment(
                [center + dir * (r + 2.0), center + dir * (r + 4.0)],
                stroke,
            );
        }
    } else {
        // Crisp crescent moon using outer + inner arc
        let r = size * 0.36;
        let outer: Vec<Pos2> = (0..=16)
            .map(|i| {
                let a = (-0.38 + (i as f32 / 16.0) * 1.48) * std::f32::consts::PI;
                Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r)
            })
            .collect();
        let inner: Vec<Pos2> = (0..=12)
            .rev()
            .map(|i| {
                let a = (-0.28 + (i as f32 / 12.0) * 1.25) * std::f32::consts::PI;
                Pos2::new(
                    center.x + r * 0.38 + a.cos() * (r * 0.78),
                    center.y - r * 0.18 + a.sin() * (r * 0.78),
                )
            })
            .collect();
        let mut closed = outer;
        closed.extend(inner);
        painter.add(Shape::closed_line(closed, Stroke::new(1.5_f32, color)));
    }
}

/// Crisp vector pushpin icon.
pub fn draw_pin_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, pinned: bool) {
    let s = size * 0.36;
    let stroke = Stroke::new(1.5_f32, color);
    let head = Rect::from_center_size(
        Pos2::new(center.x, center.y - s * 0.35),
        Vec2::new(s * 1.2, s * 0.75),
    );
    if pinned {
        painter.rect_filled(head, CornerRadius::same(2), color);
    } else {
        painter.rect_stroke(head, CornerRadius::same(2), stroke, StrokeKind::Inside);
    }
    painter.line_segment(
        [
            Pos2::new(center.x - s * 0.85, center.y + s * 0.15),
            Pos2::new(center.x + s * 0.85, center.y + s * 0.15),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y + s * 0.15),
            Pos2::new(center.x, center.y + s * 0.95),
        ],
        stroke,
    );
}

/// Crisp vector plus icon.
pub fn draw_plus_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.34;
    let stroke = Stroke::new(2.0_f32, color);
    painter.line_segment(
        [Pos2::new(center.x - s, center.y), Pos2::new(center.x + s, center.y)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(center.x, center.y - s), Pos2::new(center.x, center.y + s)],
        stroke,
    );
}

/// Crisp vector close (×) icon.
pub fn draw_close_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.28;
    let stroke = Stroke::new(1.6_f32, color);
    painter.line_segment(
        [Pos2::new(center.x - s, center.y - s), Pos2::new(center.x + s, center.y + s)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(center.x + s, center.y - s), Pos2::new(center.x - s, center.y + s)],
        stroke,
    );
}

/// Crisp vector trash can icon.
pub fn draw_trash_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.36;
    let stroke = Stroke::new(1.4_f32, color);
    // Lid
    painter.line_segment(
        [
            Pos2::new(center.x - s, center.y - s * 0.65),
            Pos2::new(center.x + s, center.y - s * 0.65),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - s * 0.35, center.y - s * 0.95),
            Pos2::new(center.x + s * 0.35, center.y - s * 0.95),
        ],
        stroke,
    );
    // Body
    let body = Rect::from_min_max(
        Pos2::new(center.x - s * 0.72, center.y - s * 0.55),
        Pos2::new(center.x + s * 0.72, center.y + s * 0.88),
    );
    painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
}

/// Crisp vector chevron (down when expanded, right when collapsed).
pub fn draw_chevron_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, expanded: bool) {
    let s = size * 0.28;
    let stroke = Stroke::new(1.6_f32, color);
    if expanded {
        let p1 = Pos2::new(center.x - s, center.y - s * 0.45);
        let p2 = Pos2::new(center.x, center.y + s * 0.55);
        let p3 = Pos2::new(center.x + s, center.y - s * 0.45);
        painter.line_segment([p1, p2], stroke);
        painter.line_segment([p2, p3], stroke);
    } else {
        let p1 = Pos2::new(center.x - s * 0.45, center.y - s);
        let p2 = Pos2::new(center.x + s * 0.55, center.y);
        let p3 = Pos2::new(center.x - s * 0.45, center.y + s);
        painter.line_segment([p1, p2], stroke);
        painter.line_segment([p2, p3], stroke);
    }
}

/// Crisp vector play/pause icon for Pomodoro.
pub fn draw_play_pause_icon(painter: &Painter, center: Pos2, size: f32, color: Color32, playing: bool) {
    let s = size * 0.34;
    if playing {
        let stroke = Stroke::new(2.0_f32, color);
        painter.line_segment(
            [Pos2::new(center.x - s * 0.45, center.y - s), Pos2::new(center.x - s * 0.45, center.y + s)],
            stroke,
        );
        painter.line_segment(
            [Pos2::new(center.x + s * 0.45, center.y - s), Pos2::new(center.x + s * 0.45, center.y + s)],
            stroke,
        );
    } else {
        let pts = vec![
            Pos2::new(center.x - s * 0.55, center.y - s),
            Pos2::new(center.x + s * 0.95, center.y),
            Pos2::new(center.x - s * 0.55, center.y + s),
        ];
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }
}

/// Crisp vector sort icon (three staggered horizontal bars).
pub fn draw_sort_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.36;
    let stroke = Stroke::new(1.5_f32, color);
    painter.line_segment(
        [Pos2::new(center.x - s, center.y - s * 0.65), Pos2::new(center.x + s, center.y - s * 0.65)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(center.x - s * 0.65, center.y), Pos2::new(center.x + s * 0.65, center.y)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(center.x - s * 0.3, center.y + s * 0.65), Pos2::new(center.x + s * 0.3, center.y + s * 0.65)],
        stroke,
    );
}
