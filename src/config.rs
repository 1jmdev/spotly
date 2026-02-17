use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};

const DEFAULT_CONFIG: &str = "hotkey = \"Alt+Space\"\nmax_results = 8\nwindow_width = 720\nwindow_position = \"top-center\"\n";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_max_results")]
    pub max_results: usize,
    #[serde(default = "default_window_width")]
    pub window_width: u32,
    #[serde(default = "default_window_position")]
    pub window_position: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: default_hotkey(),
            max_results: default_max_results(),
            window_width: default_window_width(),
            window_position: default_window_position(),
        }
    }
}

impl Config {
    pub fn load_or_create() -> Result<Self> {
        let path = config_path()?;
        if !path.exists() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create config directory {}", parent.display())
                })?;
            }
            fs::write(&path, DEFAULT_CONFIG)
                .with_context(|| format!("failed to write default config to {}", path.display()))?;
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read config {}", path.display()))?;
        let cfg: Config = toml::from_str(&content)
            .with_context(|| format!("failed to parse config {}", path.display()))?;
        Ok(cfg)
    }
}

pub fn config_path() -> Result<PathBuf> {
    let base = BaseDirs::new().context("failed to resolve home directory")?;
    Ok(base.home_dir().join(".config/spotly/config"))
}

fn default_hotkey() -> String {
    "Alt+Space".to_string()
}

fn default_max_results() -> usize {
    8
}

fn default_window_width() -> u32 {
    720
}

fn default_window_position() -> String {
    "top-center".to_string()
}
