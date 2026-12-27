mod icons;
mod tabs;
mod theme;

use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui;
use oren_shared::{
    load_config, save_config, IpcCommand, IpcResponse, OrenConfig, PauseRule, PerformanceProfile,
    WallpaperEntry, WallpaperMode, PIPE_NAME,
};

use theme::{
    apply_theme, filter_pill, outline_button, paint_pill_at, primary_button, text_link_button,
    ACCENT, ACCENT_BG, BG_APP, BG_CARD_SELECTED, BG_INPUT, BG_PANEL, BG_STATUS_CARD,
    BORDER_ACTIVE, BORDER_CARD, BORDER_PANEL, STATUS_AMBER, STATUS_GREEN, TEXT_MUTED, TEXT_PRIMARY,
};

const ERROR_PIPE_BUSY: i32 = 231;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Stage,
    Playlists,
    Preferences,
    DesktopStudio,
    Widgets,
}

impl NavTab {
    const ALL: [(NavTab, &'static str, &'static str); 5] = [
        (NavTab::Stage, "Stage", "Active Wallpaper"),
        (NavTab::Playlists, "Playlists", "Rotation Queue"),
        (NavTab::Preferences, "Preferences", "Smart Performance"),
        (NavTab::DesktopStudio, "Desktop Studio", "Taskbar Styling"),
        (NavTab::Widgets, "Widgets", "Desktop Overlays"),
    ];

    fn breadcrumb(self) -> (&'static str, &'static str) {
        for (tab, name, sub) in Self::ALL {
            if tab == self {
                return (name, sub);
            }
        }
        ("Stage", "Active Wallpaper")
    }

    fn draw_icon(self, p: &egui::Painter, c: egui::Pos2, s: f32, col: egui::Color32) {
        match self {
            NavTab::Stage => icons::draw_stage_icon(p, c, s, col),
            NavTab::Playlists => icons::draw_playlists_icon(p, c, s, col),
            NavTab::Preferences => icons::draw_preferences_icon(p, c, s, col),
            NavTab::DesktopStudio => icons::draw_desktop_studio_icon(p, c, s, col),
            NavTab::Widgets => icons::draw_widgets_icon(p, c, s, col),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryFilter {
    All,
    Favorites,
    Pinned,
    Shaders,
    Videos,
    Local,
}

pub struct OrenUiApp {
    active_tab: NavTab,
    pub library_filter: LibraryFilter,
    pub search_query: String,
    pub selected_playlist_idx: usize,
    playlist_cursor: usize,
    uid_counter: u64,

    pub hw_accel: bool,
    pub preview_scrubber: f32,
    pub preview_muted: bool,
    logo_texture: Option<egui::TextureHandle>,

    pub connected: bool,
    pub config: OrenConfig,
    pub feedback: String,
}

impl OrenUiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&cc.egui_ctx);

        let logo_texture = load_window_icon().map(|icon| {
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            cc.egui_ctx
                .load_texture("oren-logo", color_image, egui::TextureOptions::LINEAR)
        });

        let config = load_config();
        let mut app = Self {
            active_tab: NavTab::Stage,
            library_filter: LibraryFilter::All,
            search_query: String::new(),
            selected_playlist_idx: 0,
            playlist_cursor: 0,
            uid_counter: 1,
            hw_accel: true,
            preview_scrubber: 0.35,
            preview_muted: false,
            logo_texture,
            connected: false,
            config,
            feedback: String::new(),
        };
        app.refresh_status();
        app
    }

    pub fn next_uid(&mut self) -> u64 {
        self.uid_counter += 1;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        ts.wrapping_add(self.uid_counter)
    }

    pub fn selected_entry_index(&self) -> Option<usize> {
        let sel = self.config.selected_wallpaper_id.as_deref()?;
        self.config.library.iter().position(|e| e.id == sel)
    }

    pub fn persist_config(&mut self) {
        if let Err(err) = save_config(&self.config) {
            self.feedback = format!("Save failed: {err}");
        }
    }

    fn refresh_status(&mut self) {
        match send_command(&IpcCommand::GetStatus) {
            Ok(IpcResponse::Status { mode, paused }) => {
                self.connected = true;
                self.config.paused = paused;
                self.config.mode = mode;
                self.feedback = "Synced with daemon.".to_string();
            }
            Ok(IpcResponse::Error(err)) => {
                self.connected = true;
                self.feedback = format!("Daemon error: {err}");
            }
            Ok(IpcResponse::Ok) => {
                self.connected = true;
            }
            Err(_) => {
                self.connected = false;
                self.feedback = "Daemon offline.".to_string();
            }
        }
    }

    fn launch_daemon(&mut self) {
        let exe_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("oren-daemon.exe")));

        let Some(daemon_exe) = exe_path else {
            self.feedback = "Could not locate oren-daemon.exe.".to_string();
            return;
        };
        if !daemon_exe.is_file() {
            self.feedback = format!("Missing: {}", daemon_exe.display());
            return;
        }

        match Command::new(&daemon_exe).spawn() {
            Ok(_) => {
                for _ in 0..20 {
                    thread::sleep(Duration::from_millis(100));
                    if send_command(&IpcCommand::GetStatus).is_ok() {
                        self.refresh_status();
                        self.feedback = "Started oren-daemon.".to_string();
                        return;
                    }
                }
                self.feedback = "Launched daemon; click Refresh when ready.".to_string();
            }
            Err(err) => {
                self.feedback = format!("Failed to start daemon: {err}");
            }
        }
    }

    fn restart_daemon(&mut self) {
        let _ = send_command(&IpcCommand::Shutdown);
        self.connected = false;
        thread::sleep(Duration::from_millis(350));
        self.launch_daemon();
    }

    pub fn add_wallpaper_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Video", &["mp4", "m4v", "mov"])
            .pick_file()
        else {
            return;
        };

        let path_str = path.to_string_lossy().into_owned();
        if let Some(existing) = self.config.library.iter().find(|e| e.path == path_str) {
            self.config.selected_wallpaper_id = Some(existing.id.clone());
            self.feedback = "Already in library.".to_string();
            return;
        }

        let title = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Video Wallpaper".to_string());
        let id = format!("vid-{}", self.next_uid());

        self.config.library.push(WallpaperEntry {
            id: id.clone(),
            title,
            path: path_str.clone(),
            mode: WallpaperMode::Video { path: path_str },
            favorite: false,
            pinned: false,
        });
        self.config.selected_wallpaper_id = Some(id);
        self.active_tab = NavTab::Stage;
        self.persist_config();
        self.feedback = "Added wallpaper.".to_string();
    }

    pub fn remove_selected_wallpaper(&mut self) {
        let Some(idx) = self.selected_entry_index() else {
            return;
        };
        if self.config.library[idx].id == "builtin-aurora" {
            return;
        }
        let removed_id = self.config.library.remove(idx).id;
        for pl in &mut self.config.playlists {
            pl.item_ids.retain(|id| id != &removed_id);
        }
        self.config.selected_wallpaper_id = self.config.library.first().map(|e| e.id.clone());
        self.persist_config();
        self.feedback = "Removed wallpaper.".to_string();
    }

    pub fn add_selected_to_active_playlist(&mut self) {
        let Some(sel_id) = self.config.selected_wallpaper_id.clone() else {
            return;
        };
        if self.config.playlists.is_empty() {
            return;
        }
        let idx = self
            .selected_playlist_idx
            .min(self.config.playlists.len() - 1);
        self.config.playlists[idx].item_ids.push(sel_id);
        self.persist_config();
        self.feedback = format!("Added to '{}'.", self.config.playlists[idx].name);
    }

    pub fn play_selected_playlist(&mut self) {
        let Some(pl) = self.config.playlists.get(self.selected_playlist_idx) else {
            return;
        };
        if pl.item_ids.is_empty() {
            self.feedback = "Playlist is empty.".to_string();
            return;
        }
        self.config.active_playlist_id = Some(pl.id.clone());
        self.playlist_cursor = 0;
        let first_id = pl.item_ids[0].clone();
        self.activate_library_item(&first_id);
    }

    pub fn playlist_step(&mut self, delta: isize) {
        let Some(pl) = self.config.playlists.get(self.selected_playlist_idx) else {
            return;
        };
        if pl.item_ids.is_empty() {
            return;
        }
        let len = pl.item_ids.len() as isize;
        let next = (self.playlist_cursor as isize + delta).rem_euclid(len) as usize;
        self.playlist_cursor = next;
        let item_id = pl.item_ids[next].clone();
        self.activate_library_item(&item_id);
    }

    fn activate_library_item(&mut self, item_id: &str) {
        let Some(entry) = self.config.library.iter().find(|e| e.id == item_id).cloned() else {
            self.feedback = "Playlist item missing.".to_string();
            return;
        };
        self.config.selected_wallpaper_id = Some(entry.id);
        self.config.mode = entry.mode;
        self.apply_selected_wallpaper();
    }

    pub fn apply_display_settings(&mut self) {
        self.persist_config();
        if !self.connected {
            self.feedback = "Saved display settings.".to_string();
            return;
        }
        let cmd = IpcCommand::ApplyDisplay {
            framing: self.config.framing,
            rotation: self.config.rotation,
            speed: self.config.speed,
            fps_cap: self.config.fps_cap,
        };
        match send_command(&cmd) {
            Ok(IpcResponse::Ok) => {
                self.feedback = "Applied display settings.".to_string();
            }
            Ok(IpcResponse::Error(err)) => {
                self.feedback = format!("Apply failed: {err}");
            }
            Ok(IpcResponse::Status { .. }) => {}
            Err(err) => {
                self.connected = false;
                self.feedback = format!("Connection lost: {err}");
            }
        }
    }

    fn apply_selected_wallpaper(&mut self) {
        if let Some(idx) = self.selected_entry_index() {
            self.config.mode = self.config.library[idx].mode.clone();
        }
        self.persist_config();

        if self.connected {
            let mode = self.config.mode.clone();
            match send_command(&IpcCommand::SetMode(mode)) {
                Ok(IpcResponse::Ok) => {
                    let _ = send_command(&IpcCommand::ApplyDisplay {
                        framing: self.config.framing,
                        rotation: self.config.rotation,
                        speed: self.config.speed,
                        fps_cap: self.config.fps_cap,
                    });
                    self.feedback = "Applied to desktop.".to_string();
                }
                Ok(IpcResponse::Error(err)) => {
                    self.feedback = format!("Apply failed: {err}");
                }
                Ok(IpcResponse::Status { .. }) => {}
                Err(err) => {
                    self.connected = false;
                    self.feedback = format!("Connection lost: {err}");
                }
            }
        } else {
            self.feedback = "Saved to config.toml.".to_string();
        }
    }

    pub fn apply_performance_profile(&mut self, profile: PerformanceProfile) {
        self.config.performance_profile = profile;
        match profile {
            PerformanceProfile::Adaptive => {
                self.config.fps_cap = 60;
                self.config.fullscreen_rule = PauseRule::Pause;
                self.config.covered_rule = PauseRule::Pause;
                self.config.battery_rule = PauseRule::Pause;
            }
            PerformanceProfile::Eco => {
                self.config.fps_cap = 30;
                self.config.fullscreen_rule = PauseRule::Pause;
                self.config.covered_rule = PauseRule::Pause;
                self.config.battery_rule = PauseRule::Pause;
            }
            PerformanceProfile::Cinema => {
                self.config.fps_cap = 60;
                self.config.fullscreen_rule = PauseRule::KeepRunning;
                self.config.covered_rule = PauseRule::KeepRunning;
                self.config.battery_rule = PauseRule::Mute;
            }
        }
        self.persist_config();
        if self.connected {
            self.apply_display_settings();
        }
    }

    pub fn toggle_pause(&mut self) {
        let next = !self.config.paused;
        self.config.paused = next;
        self.persist_config();

        if self.connected {
            match send_command(&IpcCommand::SetPaused(next)) {
                Ok(IpcResponse::Ok) => {
                    self.feedback = if next {
                        "Wallpaper paused.".to_string()
                    } else {
                        "Wallpaper resumed.".to_string()
                    };
                }
                Ok(IpcResponse::Error(err)) => {
                    self.feedback = format!("Error: {err}");
                }
                Ok(IpcResponse::Status { .. }) => {}
                Err(err) => {
                    self.connected = false;
                    self.feedback = format!("Connection lost: {err}");
                }
            }
        }
    }

    fn restore_defaults(&mut self) {
        self.config = OrenConfig::default();
        self.selected_playlist_idx = 0;
        self.persist_config();
        if self.connected {
            let _ = send_command(&IpcCommand::ReloadConfig);
        }
        self.feedback = "Restored defaults.".to_string();
    }

    fn stop_daemon(&mut self) {
        match send_command(&IpcCommand::Shutdown) {
            Ok(_) => {
                self.connected = false;
                self.feedback = "Daemon stopped.".to_string();
            }
            Err(err) => {
                self.connected = false;
                self.feedback = format!("Could not stop daemon: {err}");
            }
        }
    }
}

impl eframe::App for OrenUiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let monitor_res = ui
            .ctx()
            .input(|i| i.viewport().monitor_size)
            .map(|s| format!("{:.0}x{:.0}", s.x, s.y))
            .unwrap_or_else(|| "Primary".to_string());

        let ctrl_k = ui.ctx().input_mut(|i| {
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
        });
        let search_id = ui.scope_id().with("header_search_input");

        // Persistent Bottom Status Bar
        egui::Panel::bottom("bottom_bar")
            .resizable(false)
            .exact_size(50.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::new(1.0, BORDER_PANEL))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let (dot_color, status_text) = if self.connected {
                        (
                            STATUS_GREEN,
                            format!(
                                "Daemon Connected  ·  Primary Display {monitor_res}  ·  Auto-Optimize Active"
                            ),
                        )
                    } else {
                        (
                            STATUS_AMBER,
                            format!("Daemon Offline  ·  Primary Display {monitor_res}"),
                        )
                    };
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 4.5, dot_color);
                    ui.label(egui::RichText::new(status_text).small().color(TEXT_MUTED));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if primary_button(ui, "Apply to Desktop", egui::vec2(132.0, 32.0)).clicked()
                        {
                            self.apply_selected_wallpaper();
                        }
                        let pause_label = if self.config.paused {
                            "Resume"
                        } else {
                            "Pause"
                        };
                        if outline_button(ui, pause_label, egui::vec2(78.0, 32.0)).clicked() {
                            self.toggle_pause();
                        }
                        if outline_button(ui, "Restore Defaults", egui::vec2(124.0, 32.0)).clicked()
                        {
                            self.restore_defaults();
                        }
                    });
                });
            });

        // Redesigned Left Navigation Sidebar (~218px)
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(218.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::new(1.0, BORDER_PANEL))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ui, |ui| {
                // Centered Branding Header
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    let (logo_rect, _) =
                        ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
                    let p = ui.painter();
                    // Soft ambient teal glow behind logo
                    p.circle_filled(
                        logo_rect.center(),
                        32.0,
                        egui::Color32::from_rgba_unmultiplied(79, 227, 214, 18),
                    );
                    p.circle_filled(
                        logo_rect.center(),
                        25.0,
                        egui::Color32::from_rgba_unmultiplied(79, 227, 214, 28),
                    );
                    if let Some(tex) = &self.logo_texture {
                        let img_rect = egui::Rect::from_center_size(
                            logo_rect.center(),
                            egui::vec2(48.0, 48.0),
                        );
                        p.image(
                            tex.id(),
                            img_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        icons::draw_stage_icon(p, logo_rect.center(), 28.0, ACCENT);
                    }

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("OREN")
                            .size(18.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(3.0);
                    let pill_rect = ui.allocate_exact_size(egui::vec2(128.0, 20.0), egui::Sense::hover()).0;
                    paint_pill_at(
                        ui.painter(),
                        pill_rect,
                        "WALLPAPER ENGINE",
                        ACCENT,
                        ACCENT_BG,
                        BORDER_ACTIVE,
                        None,
                    );
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new("v1.0.4").size(10.5).color(TEXT_MUTED));
                });

                ui.add_space(18.0);
                ui.label(
                    egui::RichText::new("WORKSPACE")
                        .size(10.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);

                let nav_counts = [
                    (NavTab::Stage, Some(self.config.library.len())),
                    (NavTab::Playlists, Some(self.config.playlists.len())),
                    (NavTab::Preferences, None),
                    (NavTab::DesktopStudio, None),
                    (
                        NavTab::Widgets,
                        if self.config.widgets.enabled {
                            Some(self.config.widgets.widgets.len())
                        } else {
                            None
                        },
                    ),
                ];

                for (tab, label, _) in NavTab::ALL {
                    let active = self.active_tab == tab;
                    let (row_rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 38.0),
                        egui::Sense::click(),
                    );
                    if resp.clicked() {
                        self.active_tab = tab;
                    }
                    let painter = ui.painter();
                    if active {
                        painter.rect(
                            row_rect,
                            egui::CornerRadius::same(10),
                            BG_CARD_SELECTED,
                            egui::Stroke::new(1.0, BORDER_ACTIVE),
                            egui::StrokeKind::Inside,
                        );
                        let bar = egui::Rect::from_min_size(
                            egui::pos2(row_rect.left(), row_rect.top() + 8.0),
                            egui::vec2(2.5, row_rect.height() - 16.0),
                        );
                        painter.rect_filled(bar, egui::CornerRadius::same(2), ACCENT);
                    } else if resp.hovered() {
                        painter.rect_filled(
                            row_rect,
                            egui::CornerRadius::same(10),
                            egui::Color32::from_rgb(0x18, 0x24, 0x2A),
                        );
                    }

                    let icon_col = if active { ACCENT } else { TEXT_MUTED };
                    let text_col = if active { TEXT_PRIMARY } else { TEXT_MUTED };
                    tab.draw_icon(
                        painter,
                        egui::pos2(row_rect.left() + 20.0, row_rect.center().y),
                        15.0,
                        icon_col,
                    );
                    painter.text(
                        egui::pos2(row_rect.left() + 38.0, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(13.0),
                        text_col,
                    );

                    // Right-aligned circular item count badge
                    if let Some((_, Some(count))) = nav_counts.iter().find(|(t, _)| *t == tab) {
                        let br = egui::Rect::from_center_size(
                            egui::pos2(row_rect.right() - 18.0, row_rect.center().y),
                            egui::vec2(22.0, 18.0),
                        );
                        painter.rect_filled(
                            br,
                            egui::CornerRadius::same(9),
                            if active { ACCENT_BG } else { BG_INPUT },
                        );
                        painter.text(
                            br.center(),
                            egui::Align2::CENTER_CENTER,
                            count.to_string(),
                            egui::FontId::proportional(10.0),
                            if active { ACCENT } else { TEXT_MUTED },
                        );
                    }
                    ui.add_space(4.0);
                }

                // Bottom Daemon Status Card
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    egui::Frame::new()
                        .fill(BG_STATUS_CARD)
                        .stroke(egui::Stroke::new(1.0, BORDER_PANEL))
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let dot_col = if self.connected {
                                    STATUS_GREEN
                                } else {
                                    STATUS_AMBER
                                };
                                let (d, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 8.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().circle_filled(d.center(), 4.0, dot_col);
                                let title = if self.connected {
                                    let fps = if self.config.fps_cap == 0 {
                                        "VSync".to_string()
                                    } else {
                                        format!("{} FPS", self.config.fps_cap)
                                    };
                                    format!("Daemon: Running ({fps})")
                                } else {
                                    "Daemon: Offline".to_string()
                                };
                                ui.label(egui::RichText::new(title).size(11.5).strong());
                            });

                            ui.label(
                                egui::RichText::new("RAM: -- MB · CPU: --%")
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(6.0);

                            let btn_w = ui.available_width();
                            if self.connected {
                                if outline_button(ui, "Daemon Settings", egui::vec2(btn_w, 28.0))
                                    .clicked()
                                {
                                    self.active_tab = NavTab::Preferences;
                                }
                                if text_link_button(ui, "Restart Daemon").clicked() {
                                    self.restart_daemon();
                                }
                                if text_link_button(ui, "Stop Daemon").clicked() {
                                    self.stop_daemon();
                                }
                            } else {
                                if primary_button(ui, "Start Daemon", egui::vec2(btn_w, 30.0))
                                    .clicked()
                                {
                                    self.launch_daemon();
                                }
                                if text_link_button(ui, "Refresh Status").clicked() {
                                    self.refresh_status();
                                }
                            }
                        });
                });
            });

        // Two-Row Clean Top Header Bar (Main Area)
        egui::Panel::top("header_bar")
            .resizable(false)
            .exact_size(94.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::new(1.0, BORDER_PANEL))
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                // Row 1: Breadcrumb + action buttons
                ui.horizontal(|ui| {
                    let (tab_name, tab_sub) = self.active_tab.breadcrumb();
                    ui.label(
                        egui::RichText::new(tab_name)
                            .size(18.0)
                            .strong()
                            .color(ACCENT),
                    );
                    ui.label(egui::RichText::new("/").size(17.0).color(TEXT_MUTED));
                    ui.label(
                        egui::RichText::new(tab_sub)
                            .size(18.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(false, |ui| {
                            let _ = outline_button(ui, "+ Browse Workshop", egui::vec2(138.0, 32.0))
                                .on_disabled_hover_text("Workshop browser coming soon.");
                        });
                        if primary_button(ui, "+ Add Wallpaper", egui::vec2(128.0, 32.0)).clicked()
                        {
                            self.add_wallpaper_dialog();
                        }
                    });
                });

                ui.add_space(6.0);

                // Row 2: Wide rounded search bar (Ctrl+K) + filter pill group
                ui.horizontal(|ui| {
                    let search_w = (ui.available_width() - 420.0).clamp(200.0, 380.0);
                    egui::Frame::new()
                        .fill(BG_INPUT)
                        .stroke(egui::Stroke::new(1.0, BORDER_CARD))
                        .corner_radius(egui::CornerRadius::same(14))
                        .inner_margin(egui::Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.set_width(search_w);
                            ui.horizontal(|ui| {
                                let (si, _) = ui.allocate_exact_size(
                                    egui::vec2(14.0, 14.0),
                                    egui::Sense::hover(),
                                );
                                icons::draw_search_icon(ui.painter(), si.center(), 13.0, TEXT_MUTED);
                                let te = ui.add(
                                    egui::TextEdit::singleline(&mut self.search_query)
                                        .id(search_id)
                                        .frame(egui::Frame::NONE)
                                        .hint_text("Search wallpapers, shaders, videos...")
                                        .desired_width((search_w - 72.0).max(100.0)),
                                );
                                if ctrl_k {
                                    te.request_focus();
                                }
                                let k_rect = ui
                                    .allocate_exact_size(
                                        egui::vec2(44.0, 18.0),
                                        egui::Sense::hover(),
                                    )
                                    .0;
                                paint_pill_at(
                                    ui.painter(),
                                    k_rect,
                                    "Ctrl+K",
                                    TEXT_MUTED,
                                    BG_STATUS_CARD,
                                    BORDER_CARD,
                                    None,
                                );
                            });
                        });

                    let all_label = format!("All ({})", self.config.library.len());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (filter, label) in [
                            (LibraryFilter::Local, "Local"),
                            (LibraryFilter::Videos, "Videos"),
                            (LibraryFilter::Shaders, "Shaders"),
                            (LibraryFilter::Pinned, "Pinned"),
                            (LibraryFilter::Favorites, "Favorites"),
                            (LibraryFilter::All, all_label.as_str()),
                        ] {
                            if filter_pill(ui, label, self.library_filter == filter).clicked() {
                                self.library_filter = filter;
                                self.active_tab = NavTab::Stage;
                            }
                        }
                    });
                });
            });

        // Main Tab Area
        match self.active_tab {
            NavTab::Stage => tabs::render_stage_tab(self, ui),
            _ => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(BG_APP)
                            .inner_margin(egui::Margin::same(22)),
                    )
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                            NavTab::Playlists => tabs::render_playlists_tab(self, ui),
                            NavTab::Preferences => tabs::render_preferences_tab(self, ui),
                            NavTab::DesktopStudio => tabs::render_desktop_studio_tab(self, ui),
                            NavTab::Widgets => tabs::render_widgets_tab(self, ui),
                            NavTab::Stage => unreachable!(),
                        });
                    });
            }
        }
    }
}

fn send_command(command: &IpcCommand) -> Result<IpcResponse, String> {
    let mut pipe = None;
    for attempt in 0..5 {
        match OpenOptions::new().read(true).write(true).open(PIPE_NAME) {
            Ok(file) => {
                pipe = Some(file);
                break;
            }
            Err(err) if err.raw_os_error() == Some(ERROR_PIPE_BUSY) && attempt < 4 => {
                thread::sleep(Duration::from_millis(15));
            }
            Err(err) => return Err(err.to_string()),
        }
    }

    let mut file = pipe.ok_or_else(|| "pipe busy".to_string())?;
    let mut payload = serde_json::to_vec(command).map_err(|e| e.to_string())?;
    payload.push(b'\n');

    file.write_all(&payload).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;

    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;

    serde_json::from_str::<IpcResponse>(line.trim()).map_err(|e| e.to_string())
}

fn load_window_icon() -> Option<egui::IconData> {
    let ico = include_bytes!("../../../assets/oren.ico");
    if ico.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if ico.len() < 6 + count * 16 {
        return None;
    }

    let mut best: Option<(usize, usize, usize, usize)> = None;
    for i in 0..count {
        let entry = 6 + i * 16;
        let w = if ico[entry] == 0 {
            256
        } else {
            ico[entry] as usize
        };
        let h = if ico[entry + 1] == 0 {
            256
        } else {
            ico[entry + 1] as usize
        };
        let bpp = u16::from_le_bytes([ico[entry + 6], ico[entry + 7]]);
        let size = u32::from_le_bytes([
            ico[entry + 8],
            ico[entry + 9],
            ico[entry + 10],
            ico[entry + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            ico[entry + 12],
            ico[entry + 13],
            ico[entry + 14],
            ico[entry + 15],
        ]) as usize;

        if bpp != 32 || offset.saturating_add(size) > ico.len() || size < 40 {
            continue;
        }
        let bi_size = u32::from_le_bytes([
            ico[offset],
            ico[offset + 1],
            ico[offset + 2],
            ico[offset + 3],
        ]);
        if bi_size != 40 {
            continue;
        }
        let is_preferred = w == 48 && h == 48;
        if is_preferred || best.is_none() || (best.is_some_and(|b| b.0 < 48 && w >= 32 && w <= 64)) {
            best = Some((w, h, offset + 40, size - 40));
            if is_preferred {
                break;
            }
        }
    }

    let (w, h, pixel_offset, avail) = best?;
    let row_bytes = w * 4;
    if avail < row_bytes * h {
        return None;
    }

    let mut rgba = vec![0u8; row_bytes * h];
    for y in 0..h {
        let src_row = pixel_offset + (h - 1 - y) * row_bytes;
        let dst_row = y * row_bytes;
        for x in 0..w {
            let s = src_row + x * 4;
            let d = dst_row + x * 4;
            rgba[d] = ico[s + 2];
            rgba[d + 1] = ico[s + 1];
            rgba[d + 2] = ico[s];
            rgba[d + 3] = ico[s + 3];
        }
    }

    Some(egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    })
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([1080.0, 660.0])
        .with_title("Oren");

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Oren",
        options,
        Box::new(|cc| Ok(Box::new(OrenUiApp::new(cc)))),
    )
}
