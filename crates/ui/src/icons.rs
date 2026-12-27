use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use oren_shared::FramingMode;

pub fn draw_stage_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    let r = Rect::from_center_size(c, Vec2::new(s * 0.92, s * 0.72));
    p.rect_stroke(r, egui::CornerRadius::same(2), st, StrokeKind::Inside);
    let line_y = r.bottom() + s * 0.16;
    p.line_segment([Pos2::new(c.x - s * 0.28, line_y), Pos2::new(c.x + s * 0.28, line_y)], st);
    p.line_segment([Pos2::new(c.x, r.bottom()), Pos2::new(c.x, line_y)], st);
    // Tiny wave inside screen
    let w_y = c.y + s * 0.04;
    p.line_segment([Pos2::new(r.left() + 3.0, w_y), Pos2::new(c.x - 1.5, w_y - 2.5)], Stroke::new(1.2, col));
    p.line_segment([Pos2::new(c.x - 1.5, w_y - 2.5), Pos2::new(c.x + 2.0, w_y + 1.5)], Stroke::new(1.2, col));
    p.line_segment([Pos2::new(c.x + 2.0, w_y + 1.5), Pos2::new(r.right() - 3.0, w_y - 1.0)], Stroke::new(1.2, col));
}

pub fn draw_playlists_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    let half = s * 0.42;
    p.line_segment([Pos2::new(c.x - half, c.y - s * 0.26), Pos2::new(c.x + half, c.y - s * 0.26)], st);
    p.line_segment([Pos2::new(c.x - half, c.y), Pos2::new(c.x + s * 0.08, c.y)], st);
    p.line_segment([Pos2::new(c.x - half, c.y + s * 0.26), Pos2::new(c.x + s * 0.08, c.y + s * 0.26)], st);
    let tri = vec![
        Pos2::new(c.x + s * 0.18, c.y - s * 0.06),
        Pos2::new(c.x + s * 0.18, c.y + s * 0.36),
        Pos2::new(c.x + half + 1.0, c.y + s * 0.15),
    ];
    p.add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
}

pub fn draw_preferences_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.4, col);
    let half = s * 0.42;
    for (row, knob_t) in [(-0.26, 0.32), (0.0, 0.68), (0.26, 0.42)] {
        let y = c.y + s * row;
        p.line_segment([Pos2::new(c.x - half, y), Pos2::new(c.x + half, y)], st);
        let kx = c.x - half + knob_t * (half * 2.0);
        p.circle_filled(Pos2::new(kx, y), 2.3, col);
    }
}

pub fn draw_desktop_studio_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    let r = Rect::from_center_size(c, Vec2::new(s * 0.9, s * 0.78));
    p.rect_stroke(r, egui::CornerRadius::same(2), st, StrokeKind::Inside);
    let bar_y = r.bottom() - s * 0.2;
    p.line_segment([Pos2::new(r.left() + 1.0, bar_y), Pos2::new(r.right() - 1.0, bar_y)], Stroke::new(1.3, col));
    p.circle_filled(Pos2::new(c.x - 3.0, (bar_y + r.bottom()) * 0.5), 1.0, col);
    p.circle_filled(Pos2::new(c.x, (bar_y + r.bottom()) * 0.5), 1.0, col);
    p.circle_filled(Pos2::new(c.x + 3.0, (bar_y + r.bottom()) * 0.5), 1.0, col);
}

pub fn draw_widgets_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.4, col);
    let gap = 1.6;
    let box_s = s * 0.36;
    for dx in [-1.0_f32, 1.0] {
        for dy in [-1.0_f32, 1.0] {
            let bc = Pos2::new(c.x + dx * (box_s * 0.5 + gap), c.y + dy * (box_s * 0.5 + gap));
            let r = Rect::from_center_size(bc, Vec2::splat(box_s));
            p.rect_stroke(r, egui::CornerRadius::same(2), st, StrokeKind::Inside);
        }
    }
}

pub fn draw_search_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    let cc = Pos2::new(c.x - s * 0.1, c.y - s * 0.1);
    let rad = s * 0.28;
    p.circle_stroke(cc, rad, st);
    p.line_segment(
        [
            Pos2::new(cc.x + rad * 0.72, cc.y + rad * 0.72),
            Pos2::new(c.x + s * 0.38, c.y + s * 0.38),
        ],
        st,
    );
}

pub fn draw_play_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let tri = vec![
        Pos2::new(c.x - s * 0.28, c.y - s * 0.36),
        Pos2::new(c.x - s * 0.28, c.y + s * 0.36),
        Pos2::new(c.x + s * 0.36, c.y),
    ];
    p.add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
}

pub fn draw_pause_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let h = s * 0.68;
    let w = s * 0.2;
    p.rect_filled(
        Rect::from_center_size(Pos2::new(c.x - s * 0.18, c.y), Vec2::new(w, h)),
        egui::CornerRadius::same(1),
        col,
    );
    p.rect_filled(
        Rect::from_center_size(Pos2::new(c.x + s * 0.18, c.y), Vec2::new(w, h)),
        egui::CornerRadius::same(1),
        col,
    );
}

pub fn draw_heart_icon(p: &Painter, c: Pos2, s: f32, filled: bool, col: Color32) {
    let r = s * 0.21;
    let left = Pos2::new(c.x - r * 0.85, c.y - r * 0.45);
    let right = Pos2::new(c.x + r * 0.85, c.y - r * 0.45);
    let tip = Pos2::new(c.x, c.y + s * 0.36);
    if filled {
        p.circle_filled(left, r, col);
        p.circle_filled(right, r, col);
        p.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(c.x - r * 1.72, c.y - r * 0.05),
                Pos2::new(c.x + r * 1.72, c.y - r * 0.05),
                tip,
            ],
            col,
            Stroke::NONE,
        ));
    } else {
        let st = Stroke::new(1.4, col);
        p.line_segment([Pos2::new(c.x - r * 1.65, c.y - r * 0.2), tip], st);
        p.line_segment([Pos2::new(c.x + r * 1.65, c.y - r * 0.2), tip], st);
        p.circle_stroke(left, r * 0.9, st);
        p.circle_stroke(right, r * 0.9, st);
        // Clean center notch cover not needed; simple diamond-top heart outline looks crisp.
    }
}

pub fn draw_pin_icon(p: &Painter, c: Pos2, s: f32, filled: bool, col: Color32) {
    let st = Stroke::new(1.4, col);
    let top = Rect::from_center_size(Pos2::new(c.x, c.y - s * 0.2), Vec2::new(s * 0.48, s * 0.22));
    if filled {
        p.rect_filled(top, egui::CornerRadius::same(1), col);
    } else {
        p.rect_stroke(top, egui::CornerRadius::same(1), st, StrokeKind::Inside);
    }
    p.line_segment([Pos2::new(c.x, top.bottom()), Pos2::new(c.x, c.y + s * 0.38)], st);
    p.line_segment([Pos2::new(c.x - s * 0.28, c.y + s * 0.02), Pos2::new(c.x + s * 0.28, c.y + s * 0.02)], st);
}

pub fn draw_volume_icon(p: &Painter, c: Pos2, s: f32, muted: bool, col: Color32) {
    let st = Stroke::new(1.4, col);
    let cone = vec![
        Pos2::new(c.x - s * 0.34, c.y - s * 0.14),
        Pos2::new(c.x - s * 0.14, c.y - s * 0.14),
        Pos2::new(c.x + s * 0.06, c.y - s * 0.32),
        Pos2::new(c.x + s * 0.06, c.y + s * 0.32),
        Pos2::new(c.x - s * 0.14, c.y + s * 0.14),
        Pos2::new(c.x - s * 0.34, c.y + s * 0.14),
    ];
    p.add(egui::Shape::convex_polygon(cone, col, Stroke::NONE));
    if muted {
        p.line_segment(
            [Pos2::new(c.x + s * 0.16, c.y - s * 0.16), Pos2::new(c.x + s * 0.38, c.y + s * 0.16)],
            st,
        );
        p.line_segment(
            [Pos2::new(c.x + s * 0.38, c.y - s * 0.16), Pos2::new(c.x + s * 0.16, c.y + s * 0.16)],
            st,
        );
    } else {
        p.line_segment(
            [Pos2::new(c.x + s * 0.18, c.y - s * 0.14), Pos2::new(c.x + s * 0.22, c.y + s * 0.14)],
            st,
        );
        p.line_segment(
            [Pos2::new(c.x + s * 0.32, c.y - s * 0.24), Pos2::new(c.x + s * 0.36, c.y + s * 0.24)],
            st,
        );
    }
}

pub fn draw_expand_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.4, col);
    let h = s * 0.34;
    let a = s * 0.14;
    // Top-left corner
    p.line_segment([Pos2::new(c.x - h, c.y - h), Pos2::new(c.x - h + a, c.y - h)], st);
    p.line_segment([Pos2::new(c.x - h, c.y - h), Pos2::new(c.x - h, c.y - h + a)], st);
    // Top-right corner
    p.line_segment([Pos2::new(c.x + h, c.y - h), Pos2::new(c.x + h - a, c.y - h)], st);
    p.line_segment([Pos2::new(c.x + h, c.y - h), Pos2::new(c.x + h, c.y - h + a)], st);
    // Bottom-left corner
    p.line_segment([Pos2::new(c.x - h, c.y + h), Pos2::new(c.x - h + a, c.y + h)], st);
    p.line_segment([Pos2::new(c.x - h, c.y + h), Pos2::new(c.x - h, c.y + h - a)], st);
    // Bottom-right corner
    p.line_segment([Pos2::new(c.x + h, c.y + h), Pos2::new(c.x + h - a, c.y + h)], st);
    p.line_segment([Pos2::new(c.x + h, c.y + h), Pos2::new(c.x + h, c.y + h - a)], st);
}

pub fn draw_framing_icon(p: &Painter, c: Pos2, s: f32, mode: FramingMode, col: Color32) {
    let st = Stroke::new(1.4, col);
    let outer = Rect::from_center_size(c, Vec2::new(s * 0.92, s * 0.68));
    p.rect_stroke(outer, egui::CornerRadius::same(2), st, StrokeKind::Inside);
    match mode {
        FramingMode::Fill => {
            p.rect_filled(outer.shrink(2.5), egui::CornerRadius::same(1), col.gamma_multiply(0.45));
        }
        FramingMode::Fit => {
            let inner = Rect::from_center_size(c, Vec2::new(outer.width() * 0.56, outer.height() - 3.0));
            p.rect_filled(inner, egui::CornerRadius::same(1), col.gamma_multiply(0.55));
        }
        FramingMode::Stretch => {
            let y = c.y;
            p.line_segment([Pos2::new(outer.left() + 3.0, y), Pos2::new(outer.right() - 3.0, y)], st);
            p.line_segment([Pos2::new(outer.left() + 3.0, y), Pos2::new(outer.left() + 5.5, y - 2.2)], st);
            p.line_segment([Pos2::new(outer.left() + 3.0, y), Pos2::new(outer.left() + 5.5, y + 2.2)], st);
            p.line_segment([Pos2::new(outer.right() - 3.0, y), Pos2::new(outer.right() - 5.5, y - 2.2)], st);
            p.line_segment([Pos2::new(outer.right() - 3.0, y), Pos2::new(outer.right() - 5.5, y + 2.2)], st);
        }
        FramingMode::Center => {
            p.rect_filled(
                Rect::from_center_size(c, Vec2::new(s * 0.34, s * 0.28)),
                egui::CornerRadius::same(1),
                col.gamma_multiply(0.65),
            );
        }
    }
}

pub fn draw_prev_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let x = c.x - s * 0.28;
    p.rect_filled(
        Rect::from_center_size(Pos2::new(x, c.y), Vec2::new(2.0, s * 0.62)),
        egui::CornerRadius::ZERO,
        col,
    );
    let tri = vec![
        Pos2::new(c.x + s * 0.3, c.y - s * 0.3),
        Pos2::new(c.x + s * 0.3, c.y + s * 0.3),
        Pos2::new(c.x - s * 0.16, c.y),
    ];
    p.add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
}

pub fn draw_next_icon(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let x = c.x + s * 0.28;
    p.rect_filled(
        Rect::from_center_size(Pos2::new(x, c.y), Vec2::new(2.0, s * 0.62)),
        egui::CornerRadius::ZERO,
        col,
    );
    let tri = vec![
        Pos2::new(c.x - s * 0.3, c.y - s * 0.3),
        Pos2::new(c.x - s * 0.3, c.y + s * 0.3),
        Pos2::new(c.x + s * 0.16, c.y),
    ];
    p.add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
}

pub fn draw_chevron_up(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    p.line_segment([Pos2::new(c.x - s * 0.3, c.y + s * 0.15), Pos2::new(c.x, c.y - s * 0.18)], st);
    p.line_segment([Pos2::new(c.x, c.y - s * 0.18), Pos2::new(c.x + s * 0.3, c.y + s * 0.15)], st);
}

pub fn draw_chevron_down(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    p.line_segment([Pos2::new(c.x - s * 0.3, c.y - s * 0.15), Pos2::new(c.x, c.y + s * 0.18)], st);
    p.line_segment([Pos2::new(c.x, c.y + s * 0.18), Pos2::new(c.x + s * 0.3, c.y - s * 0.15)], st);
}

pub fn draw_close_x(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5, col);
    let h = s * 0.28;
    p.line_segment([Pos2::new(c.x - h, c.y - h), Pos2::new(c.x + h, c.y + h)], st);
    p.line_segment([Pos2::new(c.x + h, c.y - h), Pos2::new(c.x - h, c.y + h)], st);
}
