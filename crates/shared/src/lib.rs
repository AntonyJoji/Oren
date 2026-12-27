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

/// Persistent user configuration stored at `%APPDATA%\Oren\config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrenConfig {
    pub mode: WallpaperMode,
    pub paused: bool,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    pub shader_preset: String,
}

impl Default for OrenConfig {
    fn default() -> Self {
        Self {
            mode: WallpaperMode::Shader,
            paused: false,
            vsync: true,
            fps_limit: None,
            shader_preset: "aurora".to_string(),
        }
    }
}

/// Commands sent from `oren-ui` (or CLI tools) to `oren-daemon`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cmd", content = "data", rename_all = "snake_case")]
pub enum IpcCommand {
    SetMode(WallpaperMode),
    SetPaused(bool),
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
    toml::from_str(&contents).unwrap_or_default()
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
