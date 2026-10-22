use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub unit: u8,
    #[ts(type = "number")]
    pub timeout_ms: u64,
    pub poll_enabled: bool,
    #[ts(type = "number")]
    pub poll_interval_s: u64,
    pub retention_days: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            host: "192.168.178.29".into(),
            port: 502,
            unit: 1,
            timeout_ms: 5000,
            poll_enabled: true,
            poll_interval_s: 30,
            retention_days: 365,
        }
    }
}
