use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

use eframe::egui;
use oren_shared::{load_config, save_config, IpcCommand, IpcResponse, WallpaperMode, PIPE_NAME};

const ERROR_PIPE_BUSY: i32 = 231;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectedMode {
    Shader,
    Video,
}

struct OrenUiApp {
    connected: bool,
    paused: bool,
    selected_mode: SelectedMode,
    video_path: String,
    feedback: String,
}

impl OrenUiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_dark_theme(&cc.egui_ctx);

        let cfg = load_config();
        let (selected_mode, video_path) = match cfg.mode {
            WallpaperMode::Shader => (SelectedMode::Shader, String::new()),
            WallpaperMode::Video { path } => (SelectedMode::Video, path),
        };

        let mut app = Self {
            connected: false,
            paused: cfg.paused,
            selected_mode,
            video_path,
            feedback: String::new(),
        };
        app.refresh_status();
        app
    }

    fn desired_mode(&self) -> Result<WallpaperMode, String> {
        match self.selected_mode {
            SelectedMode::Shader => Ok(WallpaperMode::Shader),
            SelectedMode::Video => {
                let trimmed = self.video_path.trim();
                if trimmed.is_empty() {
                    Err("Select an MP4 file first.".to_string())
                } else {
                    Ok(WallpaperMode::Video {
                        path: trimmed.to_string(),
                    })
                }
            }
        }
    }

    fn refresh_status(&mut self) {
        match send_command(&IpcCommand::GetStatus) {
            Ok(IpcResponse::Status { mode, paused }) => {
                self.connected = true;
                self.paused = paused;
                match mode {
                    WallpaperMode::Shader => self.selected_mode = SelectedMode::Shader,
                    WallpaperMode::Video { path } => {
                        self.selected_mode = SelectedMode::Video;
                        self.video_path = path;
                    }
                }
                self.feedback = "Connected to oren-daemon.".to_string();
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
                self.feedback = "Daemon is not running.".to_string();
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
                // Give the daemon a brief moment to initialize WorkerW and open \\.\pipe\oren.
                for _ in 0..20 {
                    thread::sleep(Duration::from_millis(100));
                    if send_command(&IpcCommand::GetStatus).is_ok() {
                        self.refresh_status();
                        self.feedback = "Started oren-daemon.".to_string();
                        return;
                    }
                }
                self.feedback = "Launched daemon; click Refresh once ready.".to_string();
            }
            Err(err) => {
                self.feedback = format!("Failed to start daemon: {err}");
            }
        }
    }

    fn apply_changes(&mut self) {
        let mode = match self.desired_mode() {
            Ok(m) => m,
            Err(err) => {
                self.feedback = err;
                return;
            }
        };

        if self.connected {
            match send_command(&IpcCommand::SetMode(mode)) {
                Ok(IpcResponse::Ok) => {
                    self.feedback = "Wallpaper applied.".to_string();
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
            let mut cfg = load_config();
            cfg.mode = mode;
            cfg.paused = self.paused;
            match save_config(&cfg) {
                Ok(()) => {
                    self.feedback = "Saved to config.toml (will apply on next launch).".to_string();
                }
                Err(err) => {
                    self.feedback = format!("Failed to save config: {err}");
                }
            }
        }
    }

    fn toggle_pause(&mut self) {
        let next = !self.paused;
        if self.connected {
            match send_command(&IpcCommand::SetPaused(next)) {
                Ok(IpcResponse::Ok) => {
                    self.paused = next;
                    self.feedback = if next {
                        "Playback paused.".to_string()
                    } else {
                        "Playback resumed.".to_string()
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
        } else {
            self.paused = next;
            let mut cfg = load_config();
            cfg.paused = next;
            let _ = save_config(&cfg);
        }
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
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Oren");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        self.refresh_status();
                    }
                    let (label, color) = if self.connected {
                        ("● Connected", egui::Color32::from_rgb(56, 211, 159))
                    } else {
                        ("● Daemon not running", egui::Color32::from_rgb(245, 166, 35))
                    };
                    ui.colored_label(color, label);
                });
            });

            ui.separator();
            ui.add_space(8.0);

            if !self.connected {
                ui.horizontal(|ui| {
                    ui.label("Background host is offline.");
                    if ui.button("Start Daemon").clicked() {
                        self.launch_daemon();
                    }
                });
                ui.add_space(10.0);
            }

            ui.label(egui::RichText::new("Wallpaper Mode").strong());
            ui.add_space(4.0);

            ui.radio_value(&mut self.selected_mode, SelectedMode::Shader, "Animated Shader (Aurora)");
            ui.radio_value(&mut self.selected_mode, SelectedMode::Video, "Video (MP4)");

            ui.add_space(6.0);
            ui.add_enabled_ui(self.selected_mode == SelectedMode::Video, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.video_path)
                            .hint_text("Path to .mp4 wallpaper...")
                            .desired_width(300.0),
                    );
                    if ui.button("Browse MP4...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Video", &["mp4", "m4v", "mov"])
                            .pick_file()
                        {
                            self.video_path = path.to_string_lossy().into_owned();
                            self.selected_mode = SelectedMode::Video;
                        }
                    }
                });
            });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    self.apply_changes();
                }

                let pause_label = if self.paused { "Resume" } else { "Pause" };
                if ui.button(pause_label).clicked() {
                    self.toggle_pause();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(self.connected, egui::Button::new("Stop Daemon"))
                        .clicked()
                    {
                        self.stop_daemon();
                    }
                });
            });

            ui.add_space(12.0);
            if !self.feedback.is_empty() {
                ui.label(
                    egui::RichText::new(&self.feedback)
                        .small()
                        .color(egui::Color32::from_gray(170)),
                );
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Closing this window exits the UI while Oren stays running.")
                    .small()
                    .color(egui::Color32::from_gray(120)),
            );
        });
    }
}

fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(18, 22, 27);
    visuals.window_fill = egui::Color32::from_rgb(18, 22, 27);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(24, 128, 142);
    visuals.selection.bg_fill = egui::Color32::from_rgb(24, 128, 142);
    ctx.set_visuals(visuals);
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

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 290.0])
            .with_min_inner_size([420.0, 260.0])
            .with_resizable(false)
            .with_title("Oren Settings"),
        ..Default::default()
    };

    eframe::run_native(
        "Oren Settings",
        options,
        Box::new(|cc| Ok(Box::new(OrenUiApp::new(cc)))),
    )
}
