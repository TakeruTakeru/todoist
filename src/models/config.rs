use crate::error::{Result, TodoError};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_db_path")]
    pub db_path: PathBuf,

    #[serde(default)]
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OutputConfig {
    #[serde(default)]
    pub format: OutputFormat,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Compact,
    Json,
    Table,
}

fn global_app_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".todoist")
}

fn local_app_dir() -> PathBuf {
    PathBuf::from(".todoist")
}

fn default_db_path() -> PathBuf {
    global_app_dir().join("todos.db")
}

impl Default for Config {
    fn default() -> Self {
        Self {
            db_path: default_db_path(),
            output: OutputConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path();

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str(&content).map_err(|e| TodoError::Config(e.to_string()))
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::config_path())
    }

    pub fn save_to(&self, config_path: &PathBuf) -> Result<()> {
        config_path.parent().map(std::fs::create_dir_all);

        toml::to_string_pretty(self)
            .map_err(|e| TodoError::Config(e.to_string()))
            .and_then(|content: String| Ok(std::fs::write(config_path, content)?))
    }

    pub fn config_path() -> PathBuf {
        // Priority: TD_CONFIG env var > local (./.todoist/) > global (~/.todoist/)
        if let Ok(path) = std::env::var("TD_CONFIG") {
            return PathBuf::from(path);
        }

        let local_config = local_app_dir().join("config.toml");
        if local_config.exists() {
            return local_config;
        }

        global_app_dir().join("config.toml")
    }

    pub fn local_config_path() -> PathBuf {
        local_app_dir().join("config.toml")
    }

    pub fn global_config_path() -> PathBuf {
        global_app_dir().join("config.toml")
    }

    pub fn local_db_path() -> PathBuf {
        local_app_dir().join("todos.db")
    }

    pub fn global_db_path() -> PathBuf {
        global_app_dir().join("todos.db")
    }

    pub fn expanded_db_path(&self) -> PathBuf {
        let path_str: std::borrow::Cow<'_, str> = self.db_path.to_string_lossy();
        if path_str.starts_with("~") {
            if let Some(home) = dirs::home_dir() {
                return home.join(&path_str[2..]);
            }
        }
        self.db_path.clone()
    }
}
