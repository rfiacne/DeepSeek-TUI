use serde::Deserialize;

/// RTK output compression configuration
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RtkConfig {
    /// Enable RTK output compression
    #[serde(default)]
    pub enabled: Option<bool>,
    /// Optional custom TOML filter directory
    #[serde(default)]
    pub filters_dir: Option<String>,
    /// Optional SQLite tracking database path
    #[serde(default)]
    pub tracking_db: Option<String>,
    /// Commands that skip compression even if matched
    #[serde(default)]
    pub passthrough: Option<Vec<String>>,
}
