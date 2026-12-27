use eframe::egui;

// Core palette tokens matching Oren's dark glassmorphic design.
pub const BG_APP: egui::Color32 = egui::Color32::from_rgb(0x0F, 0x16, 0x19);
pub const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(0x13, 0x1B, 0x1F);
pub const BG_CARD: egui::Color32 = egui::Color32::from_rgb(0x18, 0x22, 0x27);
pub const BG_STATUS_CARD: egui::Color32 = egui::Color32::from_rgb(0x14, 0x1E, 0x23);
pub const BG_CARD_SELECTED: egui::Color32 = egui::Color32::from_rgb(0x17, 0x33, 0x37);
pub const BG_INPUT: egui::Color32 = egui::Color32::from_rgb(0x10, 0x18, 0x1C);

pub const BORDER_PANEL: egui::Color32 = egui::Color32::from_rgb(0x23, 0x32, 0x38);
pub const BORDER_CARD: egui::Color32 = egui::Color32::from_rgb(0x25, 0x36, 0x3D);
pub const BORDER_ACTIVE: egui::Color32 = egui::Color32::from_rgb(0x2B, 0x5B, 0x60);
pub const BORDER_LIGHT: egui::Color32 = egui::Color32::from_rgb(0x31, 0x47, 0x50);

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x4F, 0xE3, 0xD6);
pub const ACCENT_HOVER: egui::Color32 = egui::Color32::from_rgb(0x74, 0xEE, 0xE3);
pub const ACCENT_BG: egui::Color32 = egui::Color32::from_rgb(0x1B, 0x3B, 0x3D);
pub const ACCENT_DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(0x09, 0x13, 0x16);

pub const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(0xEA, 0xF3, 0xF4);
pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(0x7F, 0x96, 0x9E);

pub const STATUS_GREEN: egui::Color32 = egui::Color32::from_rgb(0x3C, 0xD0, 0x70);
pub const STATUS_AMBER: egui::Color32 = egui::Color32::from_rgb(0xF0, 0xA5, 0x3C);
pub const STATUS_RED: egui::Color32 = egui::Color32::from_rgb(0xE0, 0x5A, 0x5A);

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_APP;
    visuals.window_fill = BG_CARD;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_CARD;

    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = STATUS_AMBER;
    visuals.error_fg_color = STATUS_RED;

    visuals.selection.bg_fill = ACCENT_BG;
    visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);

    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.window_stroke = egui::Stroke::new(1.0, BORDER_CARD);
    visuals.menu_corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.weak_bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER_PANEL);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_MUTED);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = BG_INPUT;
    visuals.widgets.inactive.weak_bg_fill = BG_CARD;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER_CARD);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = ACCENT_BG;
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(0x1E, 0x2F, 0x36);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BORDER_LIGHT);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACCENT_BG;
    visuals.widgets.active.weak_bg_fill = ACCENT_BG;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, ACCENT);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.open.bg_fill = ACCENT_BG;
    visuals.widgets.open.weak_bg_fill = ACCENT_BG;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, ACCENT);
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(8);

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.window_margin = egui::Margin::same(14);
        style.spacing.slider_width = 180.0;
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
    });
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0, BORDER_CARD))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
}

pub fn inner_card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_INPUT)
        .stroke(egui::Stroke::new(1.0, BORDER_PANEL))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::same(10))
}

pub fn primary_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let text_w = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(12.5), ACCENT_DARK_TEXT)
        .size()
        .x;
    let desired = egui::vec2(size.x.max(text_w + 26.0), size.y);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if !ui.is_enabled() {
            egui::Color32::from_rgb(0x28, 0x3D, 0x40)
        } else if resp.is_pointer_button_down_on() {
            egui::Color32::from_rgb(0x3D, 0xC6, 0xBA)
        } else if resp.hovered() {
            ACCENT_HOVER
        } else {
            ACCENT
        };
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(8), fill);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.5),
            ACCENT_DARK_TEXT,
        );
    }
    resp
}

pub fn outline_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let text_w = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(12.5), TEXT_PRIMARY)
        .size()
        .x;
    let desired = egui::vec2(size.x.max(text_w + 22.0), size.y);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let fill = if enabled && resp.hovered() {
            ACCENT_BG
        } else {
            BG_CARD
        };
        let border = if enabled && resp.hovered() {
            ACCENT
        } else {
            BORDER_LIGHT
        };
        let fg = if enabled { TEXT_PRIMARY } else { TEXT_MUTED };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(8),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.5),
            fg,
        );
    }
    resp
}

pub fn icon_button(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    active: bool,
    draw_icon: impl FnOnce(&egui::Painter, egui::Pos2, f32, egui::Color32),
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            ACCENT_BG
        } else if resp.hovered() {
            egui::Color32::from_rgb(0x1E, 0x2F, 0x36)
        } else {
            BG_INPUT
        };
        let border = if active {
            ACCENT
        } else if resp.hovered() {
            BORDER_LIGHT
        } else {
            BORDER_CARD
        };
        let fg = if active {
            ACCENT
        } else if resp.hovered() {
            TEXT_PRIMARY
        } else {
            TEXT_MUTED
        };
        let p = ui.painter();
        p.rect(
            rect,
            egui::CornerRadius::same(8),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        draw_icon(p, rect.center(), size.y.min(size.x) * 0.56, fg);
    }
    resp
}

pub fn text_link_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(11.5), TEXT_MUTED);
    let desired = egui::vec2(ui.available_width().max(galley.size().x + 8.0), 22.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    let fg = if resp.hovered() { ACCENT } else { TEXT_MUTED };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.5),
        fg,
    );
    resp
}

pub fn filter_pill(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let text_width = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(11.5), TEXT_PRIMARY)
        .size()
        .x;
    let desired = egui::vec2(text_width + 20.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let (fill, border, fg) = if active {
            (ACCENT_BG, ACCENT, ACCENT)
        } else if resp.hovered() {
            (egui::Color32::from_rgb(0x1C, 0x2A, 0x30), BORDER_LIGHT, TEXT_PRIMARY)
        } else {
            (BG_INPUT, BORDER_CARD, TEXT_MUTED)
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(13),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.5),
            fg,
        );
    }
    resp
}

pub fn badge_pill(
    ui: &mut egui::Ui,
    text: &str,
    fg: egui::Color32,
    bg: egui::Color32,
    border: egui::Color32,
) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), egui::FontId::proportional(10.0), fg);
    let desired = egui::vec2(galley.size().x + 16.0, 21.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    paint_pill_at(ui.painter(), rect, text, fg, bg, border, None);
}

/// Pure painter pill helper used for overlay badges inside preview cards so layout never overlaps.
pub fn paint_pill_at(
    painter: &egui::Painter,
    rect: egui::Rect,
    text: &str,
    fg: egui::Color32,
    bg: egui::Color32,
    border: egui::Color32,
    dot_color: Option<egui::Color32>,
) {
    painter.rect(
        rect,
        egui::CornerRadius::same(11),
        bg,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let text_x = if let Some(dot) = dot_color {
        painter.circle_filled(egui::pos2(rect.left() + 10.0, rect.center().y), 3.0, dot);
        rect.left() + 18.0
    } else {
        rect.center().x
    };
    let align = if dot_color.is_some() {
        egui::Align2::LEFT_CENTER
    } else {
        egui::Align2::CENTER_CENTER
    };
    painter.text(
        egui::pos2(text_x, rect.center().y),
        align,
        text,
        egui::FontId::proportional(10.0),
        fg,
    );
}

pub fn measure_pill_width(painter: &egui::Painter, text: &str, has_dot: bool) -> f32 {
    let w = painter
        .layout_no_wrap(text.into(), egui::FontId::proportional(10.0), TEXT_PRIMARY)
        .size()
        .x;
    w + if has_dot { 28.0 } else { 18.0 }
}

pub fn pill_toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired = egui::vec2(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(resp.id, *on);
        let bg = egui::Color32::from_rgb(
            lerp_u8(0x23, ACCENT.r(), t),
            lerp_u8(0x32, ACCENT.g(), t),
            lerp_u8(0x38, ACCENT.b(), t),
        );
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(11), bg);
        let knob_x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
        let knob_color = if *on { ACCENT_DARK_TEXT } else { TEXT_PRIMARY };
        painter.circle_filled(egui::pos2(knob_x, rect.center().y), 8.0, knob_color);
    }
    resp
}

pub fn segmented_control<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str)],
    current: &mut T,
) -> bool {
    let mut changed = false;
    let total_width = ui.available_width().max(120.0);
    let height = 30.0;
    let (outer_rect, _) =
        ui.allocate_exact_size(egui::vec2(total_width, height), egui::Sense::hover());

    let painter = ui.painter();
    painter.rect(
        outer_rect,
        egui::CornerRadius::same(8),
        BG_INPUT,
        egui::Stroke::new(1.0, BORDER_CARD),
        egui::StrokeKind::Inside,
    );

    let count = options.len().max(1) as f32;
    let seg_w = (outer_rect.width() - 4.0) / count;
    for (i, (val, label)) in options.iter().enumerate() {
        let seg_rect = egui::Rect::from_min_size(
            egui::pos2(outer_rect.left() + 2.0 + seg_w * i as f32, outer_rect.top() + 2.0),
            egui::vec2(seg_w, outer_rect.height() - 4.0),
        );
        let resp = ui.interact(
            seg_rect,
            ui.scope_id().with(("seg", i, *label)),
            egui::Sense::click(),
        );
        let active = *current == *val;
        if resp.clicked() && !active {
            *current = *val;
            changed = true;
        }
        let painter = ui.painter();
        if active {
            painter.rect(
                seg_rect,
                egui::CornerRadius::same(6),
                ACCENT_BG,
                egui::Stroke::new(1.0, BORDER_ACTIVE),
                egui::StrokeKind::Inside,
            );
        } else if resp.hovered() {
            painter.rect_filled(
                seg_rect,
                egui::CornerRadius::same(6),
                egui::Color32::from_rgb(0x19, 0x24, 0x29),
            );
        }
        let fg = if active {
            ACCENT
        } else if resp.hovered() {
            TEXT_PRIMARY
        } else {
            TEXT_MUTED
        };
        painter.text(
            seg_rect.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            egui::FontId::proportional(11.5),
            fg,
        );
    }

    changed
}

pub fn teal_slider(ui: &mut egui::Ui, value: &mut f32, min: f32, max: f32) -> bool {
    let width = ui.available_width().max(80.0);
    let height = 22.0;
    let (rect, mut resp) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click_and_drag());

    let range = (max - min).max(f32::EPSILON);
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t =
                ((pos.x - (rect.left() + 8.0)) / (rect.width() - 16.0).max(1.0)).clamp(0.0, 1.0);
            *value = min + t * range;
            resp.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let t = ((*value - min) / range).clamp(0.0, 1.0);
        let track_left = rect.left() + 6.0;
        let track_right = rect.right() - 6.0;
        let track_y = rect.center().y;
        let knob_x = egui::lerp(track_left..=track_right, t);

        let painter = ui.painter();
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(track_left, track_y - 2.5),
                egui::pos2(track_right, track_y + 2.5),
            ),
            egui::CornerRadius::same(3),
            egui::Color32::from_rgb(0x21, 0x30, 0x36),
        );
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(track_left, track_y - 2.5),
                egui::pos2(knob_x, track_y + 2.5),
            ),
            egui::CornerRadius::same(3),
            ACCENT,
        );
        let halo_r = if resp.hovered() || resp.dragged() { 9.5 } else { 7.0 };
        painter.circle_filled(
            egui::pos2(knob_x, track_y),
            halo_r,
            egui::Color32::from_rgba_unmultiplied(0x4F, 0xE3, 0xD6, 48),
        );
        painter.circle_filled(egui::pos2(knob_x, track_y), 5.5, ACCENT);
        painter.circle_filled(egui::pos2(knob_x, track_y), 2.5, ACCENT_DARK_TEXT);
    }

    resp.changed()
}

pub fn draw_aurora_preview(painter: &egui::Painter, rect: egui::Rect, time: f32, radius: u8) {
    let base_top = egui::Color32::from_rgb(8, 17, 25);
    let base_bot = egui::Color32::from_rgb(13, 35, 44);

    let strips = 24;
    let strip_h = rect.height() / strips as f32;
    for i in 0..strips {
        let t = i as f32 / (strips - 1) as f32;
        let c = egui::Color32::from_rgb(
            lerp_u8(base_top.r(), base_bot.r(), t),
            lerp_u8(base_top.g(), base_bot.g(), t),
            lerp_u8(base_top.b(), base_bot.b(), t),
        );
        let r = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.top() + i as f32 * strip_h),
            egui::vec2(rect.width(), strip_h + 1.0),
        );
        let rounding = if i == 0 {
            egui::CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 }
        } else if i == strips - 1 {
            egui::CornerRadius { nw: 0, ne: 0, sw: radius, se: radius }
        } else {
            egui::CornerRadius::ZERO
        };
        painter.rect_filled(r, rounding, c);
    }

    // Soft layered aurora ribbons.
    let scale = (rect.height() / 320.0).clamp(0.35, 1.3);
    let layers = [
        (0.45, 0.09, 1.7, 0.9, egui::Color32::from_rgba_unmultiplied(79, 227, 214, 34), 48.0 * scale),
        (0.55, 0.11, 1.3, -0.7, egui::Color32::from_rgba_unmultiplied(46, 194, 148, 28), 38.0 * scale),
        (0.40, 0.08, 2.2, 0.5, egui::Color32::from_rgba_unmultiplied(80, 118, 215, 26), 54.0 * scale),
    ];

    for (cy_frac, amp, freq, spd, color, thickness) in layers {
        let segs = 36;
        let mut pts = Vec::with_capacity(segs + 1);
        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let x = rect.left() + u * rect.width();
            let wave = (u * std::f32::consts::TAU * freq + time * spd).sin() * amp * rect.height();
            let y = rect.top() + cy_frac * rect.height() + wave;
            pts.push(egui::pos2(x, y));
        }
        painter.add(egui::Shape::line(pts.clone(), egui::Stroke::new(thickness, color)));
        let inner = egui::Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            color.a().saturating_mul(2),
        );
        painter.add(egui::Shape::line(pts, egui::Stroke::new(thickness * 0.35, inner)));
    }
}

pub fn draw_video_preview(painter: &egui::Painter, rect: egui::Rect, radius: u8, show_play: bool) {
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(radius),
        egui::Color32::from_rgb(15, 22, 32),
    );
    let glow = egui::Rect::from_center_size(
        rect.center(),
        egui::vec2(rect.width() * 0.62, rect.height() * 0.48),
    );
    painter.rect_filled(
        glow,
        egui::CornerRadius::same(60),
        egui::Color32::from_rgba_unmultiplied(79, 227, 214, 18),
    );
    if show_play {
        let rad = (rect.height() * 0.14).clamp(14.0, 30.0);
        let c = rect.center();
        painter.circle_filled(c, rad, ACCENT_BG);
        painter.circle_stroke(c, rad, egui::Stroke::new(1.5, ACCENT));
        crate::icons::draw_play_icon(p_ref(painter), c, rad * 0.95, ACCENT);
    }
}

fn p_ref(p: &egui::Painter) -> &egui::Painter {
    p
}

pub fn draw_bottom_scrim(painter: &egui::Painter, rect: egui::Rect, radius: u8) {
    let scrim_h = rect.height() * 0.56;
    let steps = 10;
    let sh = scrim_h / steps as f32;
    let start_y = rect.bottom() - scrim_h;
    for i in 0..steps {
        let t = (i + 1) as f32 / steps as f32;
        let alpha = (t * t * 215.0) as u8;
        let r = egui::Rect::from_min_size(
            egui::pos2(rect.left(), start_y + i as f32 * sh),
            egui::vec2(rect.width(), sh + 1.0),
        );
        let rounding = if i == steps - 1 {
            egui::CornerRadius { nw: 0, ne: 0, sw: radius, se: radius }
        } else {
            egui::CornerRadius::ZERO
        };
        painter.rect_filled(
            r,
            rounding,
            egui::Color32::from_rgba_unmultiplied(8, 13, 17, alpha),
        );
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
}
