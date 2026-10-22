//! "Verbindung testen": eigener Wegwerf-Socket, stört die Live-Verbindung nicht.

use std::time::Instant;

use serde::Serialize;
use ts_rs::TS;

use crate::error::AppError;
use crate::modbus::conn::{ConnParams, ModbusConn};
use crate::registers::by_key;
use crate::value::RegValue;

/// Register, das beim Verbindungstest gelesen wird.
const PROBE_KEY: &str = "at_aktuell";

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProbeResult {
    #[ts(type = "number")]
    pub latency_ms: u64,
    pub key: String,
    pub value: RegValue,
}

pub async fn probe(params: &ConnParams) -> Result<ProbeResult, AppError> {
    let t0 = Instant::now();
    let reg = by_key(PROBE_KEY).expect("Probe-Register existiert");
    let mut conn = ModbusConn::connect(params).await?;
    let value = conn.read(reg).await?;
    Ok(ProbeResult {
        latency_ms: t0.elapsed().as_millis() as u64,
        key: PROBE_KEY.into(),
        value,
    })
}
