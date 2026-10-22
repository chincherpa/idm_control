//! Events vom Backend an das Frontend. Die Rust-Seite kennt nur [`EventSink`];
//! `lib.rs` verdrahtet ihn mit `AppHandle::emit`, Tests mit einem Vec.

use std::sync::{Arc, Mutex};

use serde::Serialize;
use ts_rs::TS;

use crate::modbus::Snapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ConnState {
    /// Noch kein Abruf seit Start/Rekonfiguration.
    Unknown,
    Connected,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConnStatus {
    pub state: ConnState,
    pub message: Option<String>,
    #[ts(type = "number")]
    pub ts: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PollConfig {
    pub enabled: bool,
    #[ts(type = "number")]
    pub interval_s: u64,
}

#[derive(Debug, Clone)]
pub enum AppEvent {
    LiveUpdate(Snapshot),
    ConnStatus(ConnStatus),
    PollConfig(PollConfig),
    /// Beliebiges weiteres Event mit fertigem Payload.
    Other(&'static str, serde_json::Value),
}

impl AppEvent {
    pub fn name(&self) -> &'static str {
        match self {
            AppEvent::LiveUpdate(_) => "live:update",
            AppEvent::ConnStatus(_) => "conn:status",
            AppEvent::PollConfig(_) => "poll:config",
            AppEvent::Other(n, _) => n,
        }
    }

    pub fn payload(&self) -> serde_json::Value {
        let v = match self {
            AppEvent::LiveUpdate(s) => serde_json::to_value(s),
            AppEvent::ConnStatus(s) => serde_json::to_value(s),
            AppEvent::PollConfig(p) => serde_json::to_value(p),
            AppEvent::Other(_, v) => Ok(v.clone()),
        };
        v.unwrap_or(serde_json::Value::Null)
    }
}

pub type EventSink = Arc<dyn Fn(AppEvent) + Send + Sync>;

/// Sink, der Events sammelt — für Tests.
pub fn collecting_sink() -> (EventSink, Arc<Mutex<Vec<AppEvent>>>) {
    let store = Arc::new(Mutex::new(Vec::new()));
    let s = store.clone();
    (Arc::new(move |ev| s.lock().unwrap().push(ev)), store)
}

pub fn null_sink() -> EventSink {
    Arc::new(|_| {})
}
