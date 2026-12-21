use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::env;

use crate::FromContext;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfigJson {
    pub music_dir: Option<String>,
    pub debug: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub music_dir: String,
    pub debug: bool,
}

impl From<AppConfigJson> for AppConfig {
    fn from(raw: AppConfigJson) -> Self {
        Self {
            music_dir: raw.music_dir.unwrap_or_else(|| ".".to_string()),
            debug: raw.debug.unwrap_or(false),
        }
    }
}

impl FromContext for AppConfig {
    fn extract(ctx: &crate::CmdContext) -> Self {
        ctx.config.clone()
    }
}

pub struct MusicDir(pub String);
impl FromContext for MusicDir {
    fn extract(ctx: &crate::CmdContext) -> Self {
        MusicDir(ctx.config.music_dir.clone())
    }
}

#[allow(dead_code)]
pub struct DebugFlag(pub bool);
impl FromContext for DebugFlag {
    fn extract(ctx: &crate::CmdContext) -> Self {
        DebugFlag(ctx.config.debug)
    }
}

fn xdg_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("bandcamp/config.json"));
        }
    }
    env::var("HOME")
        .ok()
        .map(|home| PathBuf::from(home).join(".config/bandcamp/config.json"))
}

pub fn load_config() -> Result<AppConfig, Box<dyn Error>> {
    let local_path = Path::new("config.json");
    let path = if local_path.exists() {
        local_path.to_path_buf()
    } else if let Some(xdg_path) = xdg_config_path() {
        xdg_path
    } else {
        return Ok(AppConfig { music_dir: String::from("."), debug: false });
    };

    let raw = fs::read_to_string(path)?;
    let config: AppConfigJson = serde_json::from_str(&raw)?;
    Ok(AppConfig::from(config))
}
