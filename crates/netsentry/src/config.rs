use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub traffic: Traffic,
    pub ui: Ui,
    pub devices: Devices,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Devices {
    pub oui_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct General {
    pub tick_rate_ms: u64,
    pub history_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Traffic {
    pub ignored_interfaces: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Ui {
    pub theme: String,
}

impl Default for General {
    fn default() -> Self {
        Self {
            tick_rate_ms: 1000,
            history_size: 120,
        }
    }
}

impl Default for Traffic {
    fn default() -> Self {
        Self {
            ignored_interfaces: vec!["lo".into()],
        }
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            theme: "btop".into(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        for path in candidate_paths() {
            match std::fs::read_to_string(&path) {
                Ok(content) => match toml::from_str(&content) {
                    Ok(config) => return config,
                    Err(e) => eprintln!("netsentry: ignoring {}: {e}", path.display()),
                },
                Err(_) => continue,
            }
        }
        Self::default()
    }

    pub fn tick_rate(&self) -> Duration {
        Duration::from_millis(self.general.tick_rate_ms)
    }
}

pub fn state_path(file: &str) -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config/netsentry").join(file);
    }
    PathBuf::from(file)
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        paths.push(PathBuf::from(home).join(".config/netsentry/config.toml"));
    }
    paths.push(PathBuf::from("config/default.toml"));
    paths
}
