use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    pub ftp_port: u16,
    pub http_port: u16,
    pub user: String,
    pub pass: String,
    pub timeout_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "ps3.local".to_string(),
            ftp_port: 21,
            http_port: 80,
            user: "anonymous".to_string(),
            pass: "".to_string(),
            timeout_secs: 15,
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ps3")
            .join("config.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = toml::from_str::<Config>(&content) {
                if let Ok(env_host) = std::env::var("PS3_HOST") {
                    cfg.host = env_host;
                }
                return Ok(cfg);
            }
        }

        let default_cfg = Config::default();
        let _ = default_cfg.save();
        Ok(default_cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let toml_str = toml::to_string_pretty(self)?;
        fs::write(path, toml_str)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert_eq!(cfg.host, "ps3.local");
        assert_eq!(cfg.ftp_port, 21);
        assert_eq!(cfg.http_port, 80);
        assert_eq!(cfg.user, "anonymous");
    }

    #[test]
    fn test_toml_serialization() {
        let cfg = Config::default();
        let toml_str = toml::to_string(&cfg).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.host, "ps3.local");
    }
}
