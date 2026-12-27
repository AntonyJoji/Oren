use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Windows named-pipe endpoint used for IPC between `oren-ui` and `oren-daemon`.
pub const PIPE_NAME: &str = r"\\.\pipe\oren";

/// Active wallpaper mode persisted in config and sent over IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WallpaperMode {
    Shader,
    Video { path: String },
}

impl Default for WallpaperMode {
    fn default() -> Self {
        Self::Shader
    }
}

/// How video/wallpaper frames are fitted onto the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FramingMode {
    Fill,
    Fit,
    Stretch,
    Center,
}

impl Default for FramingMode {
    fn default() -> Self {
        Self::Fill
    }
}

impl FramingMode {
    pub const ALL: [FramingMode; 4] = [Self::Fill, Self::Fit, Self::Stretch, Self::Center];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fill => "Fill (Cover)",
            Self::Fit => "Fit (Contain)",
            Self::Stretch => "Stretch",
            Self::Center => "Center",
        }
    }

    pub fn as_shader_id(self) -> u32 {
        match self {
            Self::Fill => 0,
            Self::Fit => 1,
            Self::Stretch => 2,
            Self::Center => 3,
        }
    }
}

/// Output rotation applied by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rotation {
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Default for Rotation {
    fn default() -> Self {
        Self::Deg0
    }
}

impl Rotation {
    pub const ALL: [Rotation; 4] = [Self::Deg0, Self::Deg90, Self::Deg180, Self::Deg270];

    pub fn label(self) -> &'static str {
        match self {
            Self::Deg0 => "0°",
            Self::Deg90 => "90°",
            Self::Deg180 => "180°",
            Self::Deg270 => "270°",
        }
    }

    pub fn as_shader_id(self) -> u32 {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 1,
            Self::Deg180 => 2,
            Self::Deg270 => 3,
        }
    }
}

/// Power/performance preset governing default pause behavior and FPS cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerformanceProfile {
    Adaptive,
    Eco,
    Cinema,
}

impl Default for PerformanceProfile {
    fn default() -> Self {
        Self::Adaptive
    }
}

impl PerformanceProfile {
    pub const ALL: [PerformanceProfile; 3] = [Self::Adaptive, Self::Eco, Self::Cinema];

    pub fn label(self) -> &'static str {
        match self {
            Self::Adaptive => "Adaptive",
            Self::Eco => "Eco",
            Self::Cinema => "Cinema",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Adaptive => "Balanced smoothness; pauses when fullscreen or covered.",
            Self::Eco => "30 FPS cap; pauses aggressively to save battery and GPU.",
            Self::Cinema => "60 FPS fluid playback; keeps running unless minimized.",
        }
    }
}

/// Action taken when a smart auto-pause condition triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseRule {
    KeepRunning,
    Pause,
    Mute,
}

impl Default for PauseRule {
    fn default() -> Self {
        Self::Pause
    }
}

impl PauseRule {
    pub const ALL: [PauseRule; 3] = [Self::KeepRunning, Self::Pause, Self::Mute];

    pub fn label(self) -> &'static str {
        match self {
            Self::KeepRunning => "Keep Running",
            Self::Pause => "Pause",
            Self::Mute => "Mute",
        }
    }
}

/// Wallpaper item stored in the user's library inside `OrenConfig`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperEntry {
    pub id: String,
    pub title: String,
    pub path: String,
    pub mode: WallpaperMode,
    pub favorite: bool,
    pub pinned: bool,
}

impl Default for WallpaperEntry {
    fn default() -> Self {
        Self {
            id: "builtin-aurora".to_string(),
            title: "Aurora (Built-in Shader)".to_string(),
            path: String::new(),
            mode: WallpaperMode::Shader,
            favorite: true,
            pinned: false,
        }
    }
}

/// Ordered playlist of wallpaper library IDs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub item_ids: Vec<String>,
    pub interval_secs: u64,
    pub shuffle: bool,
    pub looping: bool,
}

impl Default for Playlist {
    fn default() -> Self {
        Self {
            id: "default-playlist".to_string(),
            name: "Daily Rotation".to_string(),
            item_ids: vec!["builtin-aurora".to_string()],
            interval_secs: 300,
            shuffle: false,
            looping: true,
        }
    }
}

/// Taskbar appearance preset for Desktop Studio (placeholder for upcoming phase).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskbarStyle {
    Default,
    Transparent,
    Blur,
    Floating,
}

impl Default for TaskbarStyle {
    fn default() -> Self {
        Self::Default
    }
}

impl TaskbarStyle {
    pub const ALL: [TaskbarStyle; 4] = [Self::Default, Self::Transparent, Self::Blur, Self::Floating];

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "System Default",
            Self::Transparent => "Transparent",
            Self::Blur => "Translucent Blur",
            Self::Floating => "Floating Dock",
        }
    }
}

/// Desktop Studio settings persisted to `config.toml` (rendering planned in next phase).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopStudioConfig {
    pub taskbar_style: TaskbarStyle,
    pub taskbar_opacity: f32,
    pub floating_bar: bool,
    pub auto_hide_border: bool,
}

impl Default for DesktopStudioConfig {
    fn default() -> Self {
        Self {
            taskbar_style: TaskbarStyle::Default,
            taskbar_opacity: 0.78,
            floating_bar: false,
            auto_hide_border: true,
        }
    }
}

/// Desktop Widgets settings persisted to `config.toml` (rendering planned in next phase).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetConfig {
    pub enabled: bool,
    pub widgets: Vec<String>,
    pub scale: f32,
    pub opacity: f32,
    pub accent_color: String,
    pub use_24h_format: bool,
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            widgets: vec!["clock".to_string(), "date".to_string()],
            scale: 1.0,
            opacity: 0.9,
            accent_color: "#1E98A8".to_string(),
            use_24h_format: true,
        }
    }
}

fn default_speed() -> f32 {
    1.0
}

fn default_fps_cap() -> u32 {
    60
}

fn default_crossfade_ms() -> u32 {
    400
}

fn default_vsync() -> bool {
    true
}

fn default_shader_preset() -> String {
    "aurora".to_string()
}

fn default_library() -> Vec<WallpaperEntry> {
    vec![WallpaperEntry::default()]
}

fn default_selected_id() -> Option<String> {
    Some("builtin-aurora".to_string())
}

fn default_battery_rule() -> PauseRule {
    PauseRule::Pause
}

/// Persistent user configuration stored at `%APPDATA%\Oren\config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrenConfig {
    pub mode: WallpaperMode,
    pub paused: bool,
    #[serde(default = "default_vsync")]
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    #[serde(default = "default_shader_preset")]
    pub shader_preset: String,

    // Display & Motion
    pub framing: FramingMode,
    pub rotation: Rotation,
    #[serde(default = "default_speed")]
    pub speed: f32,
    #[serde(default = "default_fps_cap")]
    pub fps_cap: u32,
    #[serde(default = "default_crossfade_ms")]
    pub crossfade_ms: u32,

    // Library & Playlists
    #[serde(default = "default_library")]
    pub library: Vec<WallpaperEntry>,
    #[serde(default = "default_selected_id")]
    pub selected_wallpaper_id: Option<String>,
    pub playlists: Vec<Playlist>,
    pub active_playlist_id: Option<String>,

    // Preferences / Smart Performance
    pub performance_profile: PerformanceProfile,
    pub start_with_windows: bool,
    pub fullscreen_rule: PauseRule,
    pub covered_rule: PauseRule,
    #[serde(default = "default_battery_rule")]
    pub battery_rule: PauseRule,

    // Future-phase UI tabs
    pub desktop_studio: DesktopStudioConfig,
    pub widgets: WidgetConfig,
}

impl Default for OrenConfig {
    fn default() -> Self {
        Self {
            mode: WallpaperMode::Shader,
            paused: false,
            vsync: true,
            fps_limit: None,
            shader_preset: default_shader_preset(),
            framing: FramingMode::Fill,
            rotation: Rotation::Deg0,
            speed: default_speed(),
            fps_cap: default_fps_cap(),
            crossfade_ms: default_crossfade_ms(),
            library: default_library(),
            selected_wallpaper_id: default_selected_id(),
            playlists: vec![Playlist::default()],
            active_playlist_id: None,
            performance_profile: PerformanceProfile::Adaptive,
            start_with_windows: false,
            fullscreen_rule: PauseRule::Pause,
            covered_rule: PauseRule::Pause,
            battery_rule: PauseRule::Pause,
            desktop_studio: DesktopStudioConfig::default(),
            widgets: WidgetConfig::default(),
        }
    }
}

/// Commands sent from `oren-ui` (or CLI tools) to `oren-daemon`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", content = "data", rename_all = "snake_case")]
pub enum IpcCommand {
    SetMode(WallpaperMode),
    SetPaused(bool),
    ApplyDisplay {
        framing: FramingMode,
        rotation: Rotation,
        speed: f32,
        fps_cap: u32,
    },
    GetStatus,
    ReloadConfig,
    Shutdown,
}

/// Responses returned by `oren-daemon` over the named pipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "data", rename_all = "snake_case")]
pub enum IpcResponse {
    Ok,
    Status { mode: WallpaperMode, paused: bool },
    Error(String),
}

impl IpcCommand {
    /// Serializes a command as a newline-delimited JSON payload.
    pub fn to_json_line(&self) -> Result<Vec<u8>, serde_json::Error> {
        let mut buf = serde_json::to_vec(self)?;
        buf.push(b'\n');
        Ok(buf)
    }

    /// Parses a command from a JSON line.
    pub fn from_json_line(line: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(line.trim())
    }
}

impl IpcResponse {
    /// Serializes a response as a newline-delimited JSON payload.
    pub fn to_json_line(&self) -> Result<Vec<u8>, serde_json::Error> {
        let mut buf = serde_json::to_vec(self)?;
        buf.push(b'\n');
        Ok(buf)
    }

    /// Parses a response from a JSON line.
    pub fn from_json_line(line: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(line.trim())
    }
}

/// Resolves `%APPDATA%\Oren\config.toml`.
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Oren").join("config.toml"))
}

/// Loads `OrenConfig` from `%APPDATA%\Oren\config.toml`, returning defaults if missing or invalid.
pub fn load_config() -> OrenConfig {
    let Some(path) = config_path() else {
        return OrenConfig::default();
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        return OrenConfig::default();
    };
    let mut cfg: OrenConfig = toml::from_str(&contents).unwrap_or_default();
    // Ensure the built-in shader entry is always present if a legacy config had an empty library.
    if cfg.library.is_empty() {
        cfg.library = default_library();
        cfg.selected_wallpaper_id = default_selected_id();
    }
    cfg
}

/// Saves `OrenConfig` to `%APPDATA%\Oren\config.toml`, creating parent directories if needed.
pub fn save_config(config: &OrenConfig) -> io::Result<()> {
    let path = config_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "APPDATA environment variable is not set",
        )
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let contents = toml::to_string_pretty(config)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, contents)
}
