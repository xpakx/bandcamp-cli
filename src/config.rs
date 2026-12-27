use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::env;

use crate::{FromContext, MyContext};

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfigJson {
    pub music_dir: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub debug: Option<bool>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AppConfig {
    pub music_dir: String,
    pub debug: bool,
    pub credentials: Option<Credentials>,
}

impl From<AppConfigJson> for AppConfig {
    fn from(raw: AppConfigJson) -> Self {
        Self {
            music_dir: raw.music_dir.unwrap_or_else(|| ".".to_string()),
            debug: raw.debug.unwrap_or(false),
            credentials: match (raw.username, raw.password) {
                (Some(username), Some(password)) => Some(Credentials { username, password }),
                _ => None
            }
        }
    }
}

impl FromContext<MyContext> for AppConfig {
    fn extract(ctx: &crate::CmdContext<MyContext>) -> Self {
        ctx.state.config.clone()
    }
}

pub struct MusicDir(pub String);
impl FromContext<MyContext> for MusicDir {
    fn extract(ctx: &crate::CmdContext<MyContext>) -> Self {
        MusicDir(ctx.state.config.music_dir.clone())
    }
}

#[allow(dead_code)]
pub struct DebugFlag(pub bool);
impl FromContext<MyContext> for DebugFlag {
    fn extract(ctx: &crate::CmdContext<MyContext>) -> Self {
        DebugFlag(ctx.state.config.debug)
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

#[allow(dead_code)]
fn xdg_data_dir() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("bandcamp"));
        }
    }
    env::var("HOME")
        .ok()
        .map(|home| PathBuf::from(home).join(".local/share/bandcamp"))
}

fn default_config() -> AppConfig {
    AppConfig {
        music_dir: String::from("."),
        debug: false,
        credentials: None 
    }
}

pub fn load_config() -> AppConfig {
    let local_path = Path::new("config.json");
    let path = if local_path.exists() {
        local_path.to_path_buf()
    } else if let Some(xdg_path) = xdg_config_path() {
        xdg_path
    } else {
        return default_config();
    };

    let Ok(raw) = fs::read_to_string(path) else {
        return default_config();
    };
    let Ok(config) = serde_json::from_str::<AppConfigJson>(&raw) else {
        return default_config();
    };
    AppConfig::from(config)
}
