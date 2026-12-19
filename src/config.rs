use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

use crate::FromContext;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub music_dir: String,
    pub debug: bool,
}

impl FromContext for AppConfig {
    fn extract(ctx: &crate::CmdContext) -> Self {
        ctx.config.clone()
    }
}

pub fn load_config(path: &Path) -> Result<AppConfig, Box<dyn Error>> {
    let raw = fs::read_to_string(path)?;
    let config: AppConfig = serde_json::from_str(&raw)?;
    Ok(config)
}
