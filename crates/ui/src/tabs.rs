use std::time::Duration;

use eframe::egui;
use oren_shared::{
    FramingMode, PauseRule, PerformanceProfile, Playlist, Rotation, TaskbarStyle, WallpaperMode,
};

use crate::icons;
use crate::theme::{
    badge_pill, card_frame, draw_aurora_preview, draw_bottom_scrim, draw_video_preview,
    filter_pill, icon_button, inner_card_frame, measure_pill_width, outline_button, paint_pill_at,
    pill_toggle, primary_button, segmented_control, teal_slider, ACCENT, ACCENT_BG, BG_APP,
    BG_CARD, BG_CARD_SELECTED, BG_INPUT, BORDER_ACTIVE, BORDER_CARD, BORDER_PANEL, STATUS_GREEN,
    TEXT_MUTED, TEXT_PRIMARY,
};
use crate::{LibraryFilter, OrenUiApp};

pub fn render_stage_tab(app: &mut OrenUiApp, ui: &mut egui::Ui) {
    let anim_time = ui.ctx().input(|i| i.time as f32);
    if !app.config.paused {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
    let preview_time = anim_time * app.config.speed.clamp(0.25, 2.5) * 0.55;

    // Right Column — Clean Inspector Panel (~268px)
    egui::Panel::right("stage_inspector")
        .resizable(false)
        .exact_size(272.0)
        .frame(
            egui::Frame::new().fill(BG_APP).inner_margin(egui::Margin {
                left: 8,
                right: 16,
                top: 14,
                bottom: 14,
            }),
        )
        .show(ui, |ui| {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height());

                ui.label(
                    egui::RichText::new("INSPECTOR")
                        .size(11.5)
                        .strong()
                        .color(ACCENT),
                );
                ui.label(
                    egui::RichText::new("Display & rendering")
                        .small()
                        .color(TEXT_MUTED),
                );
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // Target dropdown
                ui.label(egui::RichText::new("Target").small().color(TEXT_MUTED));
                egui::ComboBox::from_id_salt("display_target_combo")
                    .width(ui.available_width())
                    .selected_text("Primary Monitor")
                    .show_ui(ui, |ui| {
                        let _ = ui.selectable_label(true, "Primary Monitor");
                    });

                ui.add_space(12.0);
                // Framing: 4 rounded icon+label cards (2x2 grid)
                ui.label(egui::RichText::new("Framing").small().color(TEXT_MUTED));
                ui.add_space(2.0);
                let framing_items = [
                    (FramingMode::Fill, "Fill (Cover)"),
                    (FramingMode::Fit, "Fit"),
                    (FramingMode::Stretch, "Stretch"),
                    (FramingMode::Center, "Center"),
                ];
                let card_w = (ui.available_width() - 8.0) * 0.5;
                for row in 0..2 {
                    ui.horizontal(|ui| {
                        for col in 0..2 {
                            let (mode, label) = framing_items[row * 2 + col];
                            let active = app.config.framing == mode;
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(card_w, 46.0),
                                egui::Sense::click(),
                            );
                            if resp.clicked() {
                                app.config.framing = mode;
                            }
                            let p = ui.painter();
                            let fill = if active {
                                ACCENT_BG
                            } else if resp.hovered() {
                                egui::Color32::from_rgb(0x1C, 0x2A, 0x30)
                            } else {
                                BG_INPUT
                            };
                            let border = if active { ACCENT } else { BORDER_CARD };
                            let fg = if active { ACCENT } else { TEXT_PRIMARY };
                            p.rect(
                                rect,
                                egui::CornerRadius::same(8),
                                fill,
                                egui::Stroke::new(if active { 1.3 } else { 1.0 }, border),
                                egui::StrokeKind::Inside,
                            );
                            icons::draw_framing_icon(
                                p,
                                egui::pos2(rect.center().x, rect.top() + 16.0),
                                18.0,
                                mode,
                                if active { ACCENT } else { TEXT_MUTED },
                            );
                            p.text(
                                egui::pos2(rect.center().x, rect.bottom() - 10.0),
                                egui::Align2::CENTER_CENTER,
                                label,
                                egui::FontId::proportional(10.5),
                                fg,
                            );
                        }
                    });
                }

                ui.add_space(12.0);
                ui.label(egui::RichText::new("Rotation").small().color(TEXT_MUTED));
                segmented_control(
                    ui,
                    &[
                        (Rotation::Deg0, "0°"),
                        (Rotation::Deg90, "90°"),
                        (Rotation::Deg180, "180°"),
                        (Rotation::Deg270, "270°"),
                    ],
                    &mut app.config.rotation,
                );

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                // Motion Speed
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Motion Speed").small().color(TEXT_MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.2}x", app.config.speed))
                                .small()
                                .strong()
                                .color(ACCENT),
                        );
                    });
                });
                teal_slider(ui, &mut app.config.speed, 0.25, 2.5);

                ui.add_space(8.0);
                // Crossfade Duration
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Crossfade Duration")
                            .small()
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{} ms", app.config.crossfade_ms))
                                .small()
                                .strong()
                                .color(ACCENT),
                        );
                    });
                });
                let mut cf = app.config.crossfade_ms as f32;
                if teal_slider(ui, &mut cf, 0.0, 2000.0) {
                    app.config.crossfade_ms = cf.round() as u32;
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(egui::RichText::new("Frame Rate Cap").small().color(TEXT_MUTED));
                segmented_control(
                    ui,
                    &[
                        (30u32, "30"),
                        (60u32, "60"),
                        (90u32, "90"),
                        (120u32, "120"),
                        (0u32, "Max"),
                    ],
                    &mut app.config.fps_cap,
                );

                ui.add_space(12.0);
                inner_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                egui::RichText::new("Hardware Acceleration")
                                    .small()
                                    .strong(),
                            );
                            let hw_txt = if app.hw_accel {
                                "ON (D3D12/DXVA)"
                            } else {
                                "OFF (Software)"
                            };
                            ui.label(egui::RichText::new(hw_txt).size(10.5).color(TEXT_MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            pill_toggle(ui, &mut app.hw_accel);
                        });
                    });
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if primary_button(
                        ui,
                        "Apply Display Settings",
                        egui::vec2(ui.available_width(), 34.0),
                    )
                    .clicked()
                    {
                        app.apply_display_settings();
                    }
                });
            });
        });

    // Left Column — Full-Bleed 16:9 Wallpaper Cards (~240px)
    egui::Panel::left("stage_library")
        .resizable(false)
        .exact_size(242.0)
        .frame(
            egui::Frame::new().fill(BG_APP).inner_margin(egui::Margin {
                left: 16,
                right: 8,
                top: 14,
                bottom: 14,
            }),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("LIBRARY").size(11.0).strong().color(TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} items", app.config.library.len()))
                            .size(10.5)
                            .color(TEXT_MUTED),
                    );
                });
            });
            ui.add_space(6.0);

            let query = app.search_query.trim().to_lowercase();
            let filtered_ids: Vec<String> = app
                .config
                .library
                .iter()
                .filter(|entry| match app.library_filter {
                    LibraryFilter::All => true,
                    LibraryFilter::Favorites => entry.favorite,
                    LibraryFilter::Pinned => entry.pinned,
                    LibraryFilter::Shaders => matches!(entry.mode, WallpaperMode::Shader),
                    LibraryFilter::Videos => matches!(entry.mode, WallpaperMode::Video { .. }),
                    LibraryFilter::Local => !entry.path.is_empty(),
                })
                .filter(|entry| {
                    query.is_empty()
                        || entry.title.to_lowercase().contains(&query)
                        || entry.path.to_lowercase().contains(&query)
                })
                .map(|e| e.id.clone())
                .collect();

            let mut select_id: Option<String> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                if filtered_ids.is_empty() {
                    card_frame().show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("No wallpapers match the current filter.")
                                .small()
                                .color(TEXT_MUTED),
                        );
                    });
                }

                for id in filtered_ids {
                    let Some(entry) = app.config.library.iter().find(|e| e.id == id) else {
                        continue;
                    };
                    let is_selected = app.config.selected_wallpaper_id.as_deref() == Some(&id);
                    let is_active = app.config.mode == entry.mode;
                    let card_w = ui.available_width();
                    let card_h = (card_w * 9.0 / 16.0).clamp(112.0, 134.0);
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(card_w, card_h), egui::Sense::click());
                    if resp.clicked() {
                        select_id = Some(id);
                    }

                    let p = ui.painter_at(rect);
                    match entry.mode {
                        WallpaperMode::Shader => {
                            draw_aurora_preview(&p, rect, preview_time, 12);
                        }
                        WallpaperMode::Video { .. } => {
                            draw_video_preview(&p, rect, 12, true);
                        }
                    }
                    draw_bottom_scrim(&p, rect, 12);

                    // Top-left active indicator pill
                    if is_active {
                        let pw = measure_pill_width(&p, "Active", true);
                        let pr = egui::Rect::from_min_size(
                            egui::pos2(rect.left() + 8.0, rect.top() + 8.0),
                            egui::vec2(pw, 20.0),
                        );
                        paint_pill_at(
                            &p,
                            pr,
                            "Active",
                            STATUS_GREEN,
                            egui::Color32::from_rgba_unmultiplied(12, 24, 19, 215),
                            egui::Color32::from_rgba_unmultiplied(60, 208, 112, 140),
                            Some(STATUS_GREEN),
                        );
                    }

                    // Top-right favorite / pin vector glyphs
                    let mut ix = rect.right() - 14.0;
                    if entry.favorite {
                        icons::draw_heart_icon(
                            &p,
                            egui::pos2(ix, rect.top() + 17.0),
                            13.0,
                            true,
                            ACCENT,
                        );
                        ix -= 18.0;
                    }
                    if entry.pinned {
                        icons::draw_pin_icon(
                            &p,
                            egui::pos2(ix, rect.top() + 17.0),
                            13.0,
                            true,
                            TEXT_PRIMARY,
                        );
                    }

                    // Bottom title & subtitle overlay
                    p.text(
                        egui::pos2(rect.left() + 10.0, rect.bottom() - 25.0),
                        egui::Align2::LEFT_CENTER,
                        &entry.title,
                        egui::FontId::proportional(12.5),
                        TEXT_PRIMARY,
                    );
                    let sub = match entry.mode {
                        WallpaperMode::Shader => {
                            if is_active {
                                "WGSL Live Shader · Active"
                            } else {
                                "WGSL Live Shader"
                            }
                        }
                        WallpaperMode::Video { .. } => {
                            if is_active {
                                "Video · 1080p · Active"
                            } else {
                                "Video · 1080p · HW"
                            }
                        }
                    };
                    p.text(
                        egui::pos2(rect.left() + 10.0, rect.bottom() - 11.0),
                        egui::Align2::LEFT_CENTER,
                        sub,
                        egui::FontId::proportional(10.0),
                        TEXT_MUTED,
                    );

                    // Crisp glowing teal border on selected card
                    let border_col = if is_selected {
                        ACCENT
                    } else if resp.hovered() {
                        BORDER_ACTIVE
                    } else {
                        BORDER_CARD
                    };
                    p.rect_stroke(
                        rect,
                        egui::CornerRadius::same(12),
                        egui::Stroke::new(if is_selected { 1.8 } else { 1.0 }, border_col),
                        egui::StrokeKind::Inside,
                    );

                    ui.add_space(10.0);
                }
            });

            if let Some(id) = select_id {
                app.config.selected_wallpaper_id = Some(id);
            }
        });

    // Center Column — Hero Live Preview Stage
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new().fill(BG_APP).inner_margin(egui::Margin {
                left: 8,
                right: 8,
                top: 14,
                bottom: 14,
            }),
        )
        .show(ui, |ui| {
            let Some(idx) = app.selected_entry_index() else {
                card_frame().show(ui, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("Select or add a wallpaper from the library.")
                                .color(TEXT_MUTED),
                        );
                    });
                });
                return;
            };

            let entry = app.config.library[idx].clone();
            let is_builtin = entry.id == "builtin-aurora";
            let is_shader = matches!(entry.mode, WallpaperMode::Shader);

            // Hero preview surface (pure painter overlay badges — ZERO layout overlap!)
            let preview_h = (ui.available_height() - 184.0).max(220.0);
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), preview_h),
                egui::Sense::hover(),
            );
            let p = ui.painter_at(rect);
            if is_shader {
                draw_aurora_preview(&p, rect, preview_time, 12);
            } else {
                draw_video_preview(&p, rect, 12, true);
            }
            p.rect_stroke(
                rect,
                egui::CornerRadius::same(12),
                egui::Stroke::new(1.0, BORDER_CARD),
                egui::StrokeKind::Inside,
            );

            // Top-left floating LIVE PREVIEW pill
            let live_w = measure_pill_width(&p, "LIVE PREVIEW", true);
            paint_pill_at(
                &p,
                egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 14.0, rect.top() + 14.0),
                    egui::vec2(live_w, 24.0),
                ),
                "LIVE PREVIEW",
                ACCENT,
                egui::Color32::from_rgba_unmultiplied(12, 28, 32, 215),
                egui::Color32::from_rgba_unmultiplied(79, 227, 214, 130),
                Some(ACCENT),
            );

            // Top-right floating spec pills
            let fps_txt = if app.config.fps_cap == 0 {
                "VSync".to_string()
            } else {
                format!("{} FPS", app.config.fps_cap)
            };
            let type_txt = if is_shader {
                "WGSL Shader"
            } else {
                "MP4 · NV12"
            };
            let dark_bg = egui::Color32::from_rgba_unmultiplied(11, 17, 22, 200);
            let dark_border = egui::Color32::from_rgba_unmultiplied(64, 88, 98, 175);
            let mut rx = rect.right() - 14.0;
            for txt in [type_txt, "1080p", fps_txt.as_str()] {
                let w = measure_pill_width(&p, txt, false);
                let pr = egui::Rect::from_min_size(
                    egui::pos2(rx - w, rect.top() + 14.0),
                    egui::vec2(w, 24.0),
                );
                paint_pill_at(&p, pr, txt, TEXT_PRIMARY, dark_bg, dark_border, None);
                rx -= w + 6.0;
            }

            // Title, Subtitle & Status Tags strictly BELOW the preview card
            ui.add_space(12.0);
            ui.label(egui::RichText::new(&entry.title).size(19.0).strong());
            let subtitle = if is_shader {
                "Live Procedural WGSL Shader · shader.wgsl".to_string()
            } else {
                format!("Hardware-Decoded MP4 · {}", entry.path)
            };
            ui.add(
                egui::Label::new(egui::RichText::new(subtitle).small().color(TEXT_MUTED))
                    .truncate(),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                badge_pill(ui, app.config.framing.label(), TEXT_MUTED, BG_CARD, BORDER_CARD);
                badge_pill(
                    ui,
                    &format!("{} Rotation", app.config.rotation.label()),
                    TEXT_MUTED,
                    BG_CARD,
                    BORDER_CARD,
                );
                badge_pill(
                    ui,
                    if app.hw_accel { "DX12 HW" } else { "Software" },
                    ACCENT,
                    ACCENT_BG,
                    BORDER_ACTIVE,
                );
                if entry.favorite {
                    badge_pill(ui, "Favorite", ACCENT, ACCENT_BG, BORDER_ACTIVE);
                }
            });

            ui.add_space(10.0);

            // Clean bottom media control bar inside Stage center
            card_frame()
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Media scrubber row
                    ui.horizontal(|ui| {
                        let paused = app.config.paused;
                        if icon_button(ui, egui::vec2(32.0, 28.0), !paused, |p, c, s, col| {
                            if paused {
                                icons::draw_play_icon(p, c, s, col);
                            } else {
                                icons::draw_pause_icon(p, c, s, col);
                            }
                        })
                        .on_hover_text(if paused { "Resume" } else { "Pause" })
                        .clicked()
                        {
                            app.toggle_pause();
                        }

                        ui.label(egui::RichText::new("0:00").small().color(TEXT_MUTED));
                        let avail = (ui.available_width() - 40.0).max(80.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(avail, 22.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                teal_slider(ui, &mut app.preview_scrubber, 0.0, 1.0);
                            },
                        );

                        let muted = app.preview_muted;
                        if icon_button(ui, egui::vec2(30.0, 28.0), muted, |p, c, s, col| {
                            icons::draw_volume_icon(p, c, s, muted, col);
                        })
                        .on_hover_text(if muted { "Unmute" } else { "Mute" })
                        .clicked()
                        {
                            app.preview_muted = !app.preview_muted;
                        }
                    });

                    ui.add_space(6.0);
                    // Action buttons row
                    ui.horizontal(|ui| {
                        let fav = entry.favorite;
                        if icon_button(ui, egui::vec2(32.0, 28.0), fav, |p, c, s, col| {
                            icons::draw_heart_icon(p, c, s, fav, col);
                        })
                        .on_hover_text("Toggle Favorite")
                        .clicked()
                        {
                            app.config.library[idx].favorite = !app.config.library[idx].favorite;
                            app.persist_config();
                        }

                        let pin = entry.pinned;
                        if icon_button(ui, egui::vec2(32.0, 28.0), pin, |p, c, s, col| {
                            icons::draw_pin_icon(p, c, s, pin, col);
                        })
                        .on_hover_text("Toggle Pin")
                        .clicked()
                        {
                            app.config.library[idx].pinned = !app.config.library[idx].pinned;
                            app.persist_config();
                        }

                        if outline_button(ui, "+ Add to Playlist", egui::vec2(120.0, 28.0))
                            .clicked()
                        {
                            app.add_selected_to_active_playlist();
                        }

                        if outline_button(ui, "Fullscreen Preview", egui::vec2(126.0, 28.0))
                            .clicked()
                        {
                            app.feedback =
                                "Click 'Apply to Desktop' to preview live behind icons."
                                    .to_string();
                        }

                        if !is_builtin
                            && outline_button(ui, "Remove", egui::vec2(66.0, 28.0)).clicked()
                        {
                            app.remove_selected_wallpaper();
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let _ = icon_button(ui, egui::vec2(30.0, 28.0), false, |p, c, s, col| {
                                icons::draw_expand_icon(p, c, s, col);
                            })
                            .on_hover_text("Fullscreen Preview");
                        });
                    });
                });
        });
}

pub fn render_playlists_tab(app: &mut OrenUiApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Playlists").size(20.0).strong());
            ui.label(
                egui::RichText::new("Organize wallpapers into automatic rotations.")
                    .small()
                    .color(TEXT_MUTED),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if primary_button(ui, "+ New Playlist", egui::vec2(126.0, 32.0)).clicked() {
                let next_num = app.config.playlists.len() + 1;
                let id = format!("playlist-{next_num}-{}", app.next_uid());
                app.config.playlists.push(Playlist {
                    id,
                    name: format!("Playlist {next_num}"),
                    item_ids: Vec::new(),
                    interval_secs: 300,
                    shuffle: false,
                    looping: true,
                });
                app.selected_playlist_idx = app.config.playlists.len() - 1;
                app.persist_config();
            }
        });
    });
    ui.add_space(12.0);

    if app.config.playlists.is_empty() {
        card_frame().show(ui, |ui| {
            ui.label(
                egui::RichText::new("No playlists yet. Click '+ New Playlist'.").color(TEXT_MUTED),
            );
        });
        return;
    }

    if app.selected_playlist_idx >= app.config.playlists.len() {
        app.selected_playlist_idx = 0;
    }

    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("SAVED PLAYLISTS")
                        .size(11.0)
                        .strong()
                        .color(ACCENT),
                );
                ui.add_space(8.0);

                for (i, pl) in app.config.playlists.iter().enumerate() {
                    let selected = i == app.selected_playlist_idx;
                    let is_active = app.config.active_playlist_id.as_deref() == Some(&pl.id);
                    let stroke = if selected {
                        egui::Stroke::new(1.5, ACCENT)
                    } else {
                        egui::Stroke::new(1.0, BORDER_PANEL)
                    };
                    let fill = if selected { BG_CARD_SELECTED } else { BG_INPUT };

                    let resp = egui::Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(egui::CornerRadius::same(9))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&pl.name).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if is_active {
                                            badge_pill(
                                                ui,
                                                "Active",
                                                STATUS_GREEN,
                                                BG_CARD,
                                                STATUS_GREEN,
                                            );
                                        }
                                    },
                                );
                            });
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} items · {}s interval",
                                    pl.item_ids.len(),
                                    pl.interval_secs
                                ))
                                .small()
                                .color(TEXT_MUTED),
                            );
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        app.selected_playlist_idx = i;
                    }
                    ui.add_space(6.0);
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if icon_button(ui, egui::vec2(38.0, 30.0), false, icons::draw_prev_icon)
                        .on_hover_text("Previous")
                        .clicked()
                    {
                        app.playlist_step(-1);
                    }
                    if primary_button(ui, "Play", egui::vec2(88.0, 30.0)).clicked() {
                        app.play_selected_playlist();
                    }
                    if icon_button(ui, egui::vec2(38.0, 30.0), false, icons::draw_next_icon)
                        .on_hover_text("Next")
                        .clicked()
                    {
                        app.playlist_step(1);
                    }
                });
            });
        });

        cols[1].vertical(|ui| {
            let idx = app.selected_playlist_idx;
            let mut delete_playlist = false;
            let mut changed = false;

            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("EDIT PLAYLIST")
                        .size(11.0)
                        .strong()
                        .color(ACCENT),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Name").small().color(TEXT_MUTED));
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut app.config.playlists[idx].name)
                                .desired_width(220.0),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if outline_button(ui, "Delete", egui::vec2(68.0, 28.0)).clicked() {
                            delete_playlist = true;
                        }
                    });
                });

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Rotation Interval")
                        .small()
                        .color(TEXT_MUTED),
                );
                if segmented_control(
                    ui,
                    &[
                        (30u64, "30s"),
                        (60u64, "1m"),
                        (300u64, "5m"),
                        (900u64, "15m"),
                        (3600u64, "1h"),
                    ],
                    &mut app.config.playlists[idx].interval_secs,
                ) {
                    changed = true;
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if pill_toggle(ui, &mut app.config.playlists[idx].shuffle).changed() {
                        changed = true;
                    }
                    ui.label("Shuffle");
                    ui.add_space(16.0);
                    if pill_toggle(ui, &mut app.config.playlists[idx].looping).changed() {
                        changed = true;
                    }
                    ui.label("Loop");
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("ITEMS")
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);

                let mut move_op: Option<(usize, isize)> = None;
                let mut remove_idx: Option<usize> = None;
                let item_count = app.config.playlists[idx].item_ids.len();

                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                    for (pos, item_id) in app.config.playlists[idx].item_ids.iter().enumerate() {
                        let title = app
                            .config
                            .library
                            .iter()
                            .find(|e| &e.id == item_id)
                            .map(|e| e.title.as_str())
                            .unwrap_or("(Missing entry)");
                        inner_card_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(format!("{}. {title}", pos + 1));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_button(
                                            ui,
                                            egui::vec2(24.0, 22.0),
                                            false,
                                            icons::draw_close_x,
                                        )
                                        .on_hover_text("Remove")
                                        .clicked()
                                        {
                                            remove_idx = Some(pos);
                                        }
                                        ui.add_enabled_ui(pos + 1 < item_count, |ui| {
                                            if icon_button(
                                                ui,
                                                egui::vec2(24.0, 22.0),
                                                false,
                                                icons::draw_chevron_down,
                                            )
                                            .clicked()
                                            {
                                                move_op = Some((pos, 1));
                                            }
                                        });
                                        ui.add_enabled_ui(pos > 0, |ui| {
                                            if icon_button(
                                                ui,
                                                egui::vec2(24.0, 22.0),
                                                false,
                                                icons::draw_chevron_up,
                                            )
                                            .clicked()
                                            {
                                                move_op = Some((pos, -1));
                                            }
                                        });
                                    },
                                );
                            });
                        });
                        ui.add_space(4.0);
                    }
                });

                if let Some((pos, dir)) = move_op {
                    let target = (pos as isize + dir) as usize;
                    app.config.playlists[idx].item_ids.swap(pos, target);
                    changed = true;
                }
                if let Some(pos) = remove_idx {
                    app.config.playlists[idx].item_ids.remove(pos);
                    changed = true;
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Add").small().color(TEXT_MUTED));
                    egui::ComboBox::from_id_salt("playlist_add_item")
                        .width(240.0)
                        .selected_text("Choose wallpaper...")
                        .show_ui(ui, |ui| {
                            for entry in &app.config.library {
                                if ui.button(&entry.title).clicked() {
                                    app.config.playlists[idx].item_ids.push(entry.id.clone());
                                    changed = true;
                                }
                            }
                        });
                });
            });

            if delete_playlist {
                let removed_id = app.config.playlists.remove(idx).id;
                if app.config.active_playlist_id.as_deref() == Some(&removed_id) {
                    app.config.active_playlist_id = None;
                }
                app.selected_playlist_idx = app.selected_playlist_idx.saturating_sub(1);
                app.persist_config();
            } else if changed {
                app.persist_config();
            }
        });
    });
}

pub fn render_preferences_tab(app: &mut OrenUiApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Preferences").size(20.0).strong());
    ui.label(
        egui::RichText::new("Smart performance tuning, startup, and auto-pause rules.")
            .small()
            .color(TEXT_MUTED),
    );
    ui.add_space(14.0);

    ui.label(
        egui::RichText::new("SMART PERFORMANCE PROFILE")
            .size(11.0)
            .strong()
            .color(ACCENT),
    );
    ui.add_space(6.0);

    let mut changed = false;
    ui.columns(3, |cols| {
        for (i, profile) in PerformanceProfile::ALL.into_iter().enumerate() {
            let selected = app.config.performance_profile == profile;
            let stroke = if selected {
                egui::Stroke::new(1.5, ACCENT)
            } else {
                egui::Stroke::new(1.0, BORDER_CARD)
            };
            let fill = if selected { BG_CARD_SELECTED } else { BG_CARD };
            let resp = egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(16))
                .show(&mut cols[i], |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(profile.label()).strong().size(15.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if selected {
                                badge_pill(ui, "Active", ACCENT, ACCENT_BG, ACCENT);
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(profile.description())
                            .small()
                            .color(TEXT_MUTED),
                    );
                })
                .response
                .interact(egui::Sense::click());
            if resp.clicked() {
                app.apply_performance_profile(profile);
                changed = true;
            }
        }
    });

    ui.add_space(16.0);
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Start with Windows").strong());
                ui.label(
                    egui::RichText::new("Launch oren-daemon automatically on sign-in.")
                        .small()
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_toggle(ui, &mut app.config.start_with_windows).changed() {
                    changed = true;
                }
            });
        });
    });

    ui.add_space(14.0);
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("AUTO-PAUSE RULES")
                .size(11.0)
                .strong()
                .color(ACCENT),
        );
        ui.add_space(10.0);

        egui::Grid::new("pause_rules_grid")
            .num_columns(2)
            .spacing([40.0, 12.0])
            .show(ui, |ui| {
                ui.label("Fullscreen App");
                egui::ComboBox::from_id_salt("rule_fullscreen")
                    .width(180.0)
                    .selected_text(app.config.fullscreen_rule.label())
                    .show_ui(ui, |ui| {
                        for r in PauseRule::ALL {
                            if ui
                                .selectable_value(&mut app.config.fullscreen_rule, r, r.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("Covered Desktop");
                egui::ComboBox::from_id_salt("rule_covered")
                    .width(180.0)
                    .selected_text(app.config.covered_rule.label())
                    .show_ui(ui, |ui| {
                        for r in PauseRule::ALL {
                            if ui
                                .selectable_value(&mut app.config.covered_rule, r, r.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("Battery Saver");
                egui::ComboBox::from_id_salt("rule_battery")
                    .width(180.0)
                    .selected_text(app.config.battery_rule.label())
                    .show_ui(ui, |ui| {
                        for r in PauseRule::ALL {
                            if ui
                                .selectable_value(&mut app.config.battery_rule, r, r.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();
            });
    });

    if changed {
        app.persist_config();
    }
}

pub fn render_desktop_studio_tab(app: &mut OrenUiApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Desktop Studio").size(20.0).strong());
    ui.label(
        egui::RichText::new(
            "Taskbar styling settings saved to config.toml for upcoming daemon rendering.",
        )
        .small()
        .color(TEXT_MUTED),
    );
    ui.add_space(14.0);

    let mut changed = false;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new("TASKBAR STYLE")
                .size(11.0)
                .strong()
                .color(ACCENT),
        );
        ui.add_space(8.0);

        if segmented_control(
            ui,
            &[
                (TaskbarStyle::Default, "System Default"),
                (TaskbarStyle::Transparent, "Transparent"),
                (TaskbarStyle::Blur, "Blur"),
                (TaskbarStyle::Floating, "Floating"),
            ],
            &mut app.config.desktop_studio.taskbar_style,
        ) {
            changed = true;
        }

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.label("Taskbar Opacity");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{:.0}%",
                        app.config.desktop_studio.taskbar_opacity * 100.0
                    ))
                    .strong()
                    .color(ACCENT),
                );
            });
        });
        if teal_slider(
            ui,
            &mut app.config.desktop_studio.taskbar_opacity,
            0.0,
            1.0,
        ) {
            changed = true;
        }

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Floating Rounded Bar").strong());
                ui.label(
                    egui::RichText::new("Detaches the taskbar with subtle rounded margins.")
                        .small()
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_toggle(ui, &mut app.config.desktop_studio.floating_bar).changed() {
                    changed = true;
                }
            });
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Hide Hairline Border").strong());
                ui.label(
                    egui::RichText::new("Removes the top 1px separator line above the taskbar.")
                        .small()
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_toggle(ui, &mut app.config.desktop_studio.auto_hide_border).changed() {
                    changed = true;
                }
            });
        });
    });

    if changed {
        app.persist_config();
    }
}

pub fn render_widgets_tab(app: &mut OrenUiApp, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Widgets").size(20.0).strong());
    ui.label(
        egui::RichText::new(
            "Configure lightweight desktop widgets saved to config.toml for upcoming daemon rendering.",
        )
        .small()
        .color(TEXT_MUTED),
    );
    ui.add_space(14.0);

    let mut changed = false;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Enable Desktop Widgets").strong());
                ui.label(
                    egui::RichText::new("Renders minimal vector overlays behind desktop icons.")
                        .small()
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_toggle(ui, &mut app.config.widgets.enabled).changed() {
                    changed = true;
                }
            });
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(10.0);

        ui.add_enabled_ui(app.config.widgets.enabled, |ui| {
            ui.label(
                egui::RichText::new("ACTIVE WIDGETS")
                    .size(11.0)
                    .strong()
                    .color(ACCENT),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (id, label) in [
                    ("clock", "Clock"),
                    ("date", "Date"),
                    ("system", "CPU / RAM"),
                    ("media", "Now Playing"),
                    ("weather", "Weather"),
                ] {
                    let mut present = app.config.widgets.widgets.iter().any(|w| w == id);
                    if filter_pill(ui, label, present).clicked() {
                        present = !present;
                        if present {
                            app.config.widgets.widgets.push(id.to_string());
                        } else {
                            app.config.widgets.widgets.retain(|w| w != id);
                        }
                        changed = true;
                    }
                }
            });

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.label("Scale");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{:.2}x", app.config.widgets.scale))
                            .strong()
                            .color(ACCENT),
                    );
                });
            });
            if teal_slider(ui, &mut app.config.widgets.scale, 0.6, 1.6) {
                changed = true;
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label("Opacity");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{:.0}%", app.config.widgets.opacity * 100.0))
                            .strong()
                            .color(ACCENT),
                    );
                });
            });
            if teal_slider(ui, &mut app.config.widgets.opacity, 0.2, 1.0) {
                changed = true;
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("Accent Color");
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut app.config.widgets.accent_color)
                            .desired_width(110.0),
                    )
                    .changed()
                {
                    changed = true;
                }
                for (name, hex) in [
                    ("Aurora", "#4FE3D6"),
                    ("Teal", "#1E98A8"),
                    ("Emerald", "#3CD070"),
                    ("Amber", "#F0A53C"),
                ] {
                    if filter_pill(
                        ui,
                        name,
                        app.config.widgets.accent_color.eq_ignore_ascii_case(hex),
                    )
                    .clicked()
                    {
                        app.config.widgets.accent_color = hex.to_string();
                        changed = true;
                    }
                }
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("Use 24-hour clock format");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pill_toggle(ui, &mut app.config.widgets.use_24h_format).changed() {
                        changed = true;
                    }
                });
            });
        });
    });

    if changed {
        app.persist_config();
    }
}
