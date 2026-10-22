use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::AppError;

/// Untergrenze für das Poll-Intervall: ein voller Abruf dauert 1–4 s.
pub const MIN_POLL_INTERVAL_S: u64 = 5;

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

impl AppConfig {
    /// Lädt `path`; fehlende Datei ergibt die Defaults.
    pub fn load(path: &std::path::Path) -> Result<Self, AppError> {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| AppError::Config(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(AppError::Config(format!("{}: {e}", path.display()))),
        }
    }

    /// Schreibt atomar (temp + rename).
    pub fn save(&self, path: &std::path::Path) -> Result<(), AppError> {
        let io = |e: std::io::Error| AppError::Config(format!("{}: {e}", path.display()));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let tmp = path.with_extension("json.tmp");
        let text =
            serde_json::to_string_pretty(self).map_err(|e| AppError::Config(e.to_string()))?;
        std::fs::write(&tmp, text).map_err(io)?;
        std::fs::rename(&tmp, path).map_err(io)
    }

    pub fn validate(&self) -> Result<(), AppError> {
        let bad = |m: &str| Err(AppError::Config(m.into()));
        if self.host.trim().is_empty() {
            return bad("Host darf nicht leer sein");
        }
        if !(1..=247).contains(&self.unit) {
            return bad("Unit-ID muss zwischen 1 und 247 liegen (0 = Broadcast ist nicht erlaubt)");
        }
        if self.port == 0 {
            return bad("Port muss zwischen 1 und 65535 liegen");
        }
        if !(200..=60_000).contains(&self.timeout_ms) {
            return bad("Timeout muss zwischen 200 und 60000 ms liegen");
        }
        if !(MIN_POLL_INTERVAL_S..=86_400).contains(&self.poll_interval_s) {
            return bad("Poll-Intervall muss zwischen 5 s und 24 h liegen");
        }
        if self.retention_days == 0 {
            return bad("Aufbewahrung muss mindestens 1 Tag betragen");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            AppConfig::load(&dir.path().join("config.json")).unwrap(),
            AppConfig::default()
        );
    }

    #[test]
    fn save_then_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sub").join("config.json");
        let cfg = AppConfig {
            host: "10.0.0.5".into(),
            poll_interval_s: 60,
            ..Default::default()
        };
        cfg.save(&p).unwrap();
        assert_eq!(AppConfig::load(&p).unwrap(), cfg);
    }

    #[test]
    fn partial_file_fills_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.json");
        std::fs::write(&p, r#"{"host":"1.2.3.4"}"#).unwrap();
        let c = AppConfig::load(&p).unwrap();
        assert_eq!((c.host.as_str(), c.port), ("1.2.3.4", 502));
    }

    #[test]
    fn validate_rejects_broadcast_and_invalid_unit() {
        // Unit 0 = Broadcast: Writes ohne Antwort, App würde "Fehler" melden und wiederholen
        for unit in [0u8, 248, 255] {
            assert!(
                AppConfig {
                    unit,
                    ..Default::default()
                }
                .validate()
                .is_err(),
                "unit {unit}"
            );
        }
        assert!(
            AppConfig {
                unit: 247,
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn validate_rejects_nonsense() {
        assert!(AppConfig::default().validate().is_ok());
        assert!(
            AppConfig {
                host: " ".into(),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            AppConfig {
                poll_interval_s: 2,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            AppConfig {
                timeout_ms: 50,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            AppConfig {
                port: 0,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }
}
