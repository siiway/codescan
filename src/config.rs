use crate::suppress::SuppressionDef;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use tracing::{debug, warn};

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub rules: RulesConfig,
    #[serde(default)]
    pub exclude: ExcludeConfig,
    #[serde(default)]
    pub scanner: ScannerConfig,
    /// [[suppress]] entries
    #[serde(default, rename = "suppress")]
    pub suppressions: Vec<SuppressionDef>,
}

#[derive(Debug, Default, Deserialize)]
pub struct RulesConfig {
    /// Rule IDs to disable entirely
    #[serde(default)]
    pub disabled: Vec<String>,
    /// Override severity per rule: { "SECRET001" = "warning" }
    #[serde(default)]
    #[allow(dead_code)]
    pub severity_overrides: HashMap<String, String>,
    /// Paths to JSON files containing additional rules
    #[serde(default)]
    pub extra_files: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ExcludeConfig {
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ScannerConfig {
    #[serde(default = "default_max_file_size")]
    pub max_file_size: u64,
    #[serde(default = "default_true")]
    pub skip_binary: bool,
    #[serde(default = "default_true")]
    pub entropy_scan: bool,
    /// Include suppressed findings in output (tagged, not removed)
    #[serde(default)]
    pub show_suppressed: bool,
}

fn default_max_file_size() -> u64 {
    10 * 1024 * 1024
}
fn default_true() -> bool {
    true
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            max_file_size: default_max_file_size(),
            skip_binary: true,
            entropy_scan: true,
            show_suppressed: false,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        if !path.exists() {
            debug!(path = %path.display(), "no config file found, using defaults");
            return Self::default();
        }
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                warn!(path = %path.display(), err = %e, "could not read config file");
                return Self::default();
            }
        };
        match toml::from_str(&content) {
            Ok(c) => {
                debug!(path = %path.display(), "loaded config file");
                c
            }
            Err(e) => {
                warn!(path = %path.display(), err = %e, "could not parse config file");
                Self::default()
            }
        }
    }
}
