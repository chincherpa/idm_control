//! Modbus-Schicht: Drahtebene (`conn`), später Actor und Device-I/O-Trait.

pub mod actor;
pub mod conn;
pub mod link;
pub mod probe;

use serde::Serialize;
use ts_rs::TS;

use crate::value::RegValue;

/// Ergebnis eines einzelnen Register-Reads. Genau eines von `value`/`error` ist gesetzt.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ReadOutcome {
    pub key: String,
    pub value: Option<RegValue>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Snapshot {
    /// Unix-Epoch-Sekunden (UTC) zu Beginn des Abrufs.
    #[ts(type = "number")]
    pub ts: i64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub values: Vec<ReadOutcome>,
}

impl Snapshot {
    pub fn get(&self, key: &str) -> Option<&ReadOutcome> {
        self.values.iter().find(|o| o.key == key)
    }

    pub fn ok_count(&self) -> usize {
        self.values.iter().filter(|o| o.value.is_some()).count()
    }
}
