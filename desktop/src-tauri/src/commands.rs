//! Tauri-Commands. Dünn: Validierung und Logik liegen in den Fachmodulen.

use tauri::State;

use crate::config::AppConfig;
use crate::db::samples::{self, Series};
use crate::error::AppError;
use crate::events::{ConnStatus, PollConfig};
use crate::modbus::Snapshot;
use crate::modbus::conn::ConnParams;
use crate::modbus::probe::{self, ProbeResult};
use crate::registers::{self, GroupLayout, REGISTERS, Register};
use crate::state::AppState;

fn join_err(e: tokio::task::JoinError) -> AppError {
    AppError::Db(e.to_string())
}

// ------------------------------------------------------------ Registry

#[tauri::command]
pub fn get_registers() -> &'static [Register] {
    REGISTERS
}

#[tauri::command]
pub fn get_group_layout() -> GroupLayout {
    registers::group_layout()
}

// ------------------------------------------------------------ Config

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config()
}

#[tauri::command]
pub async fn set_config(cfg: AppConfig, state: State<'_, AppState>) -> Result<AppConfig, AppError> {
    state.update_config(cfg).await
}

#[tauri::command]
pub async fn test_connection(cfg: AppConfig) -> Result<ProbeResult, AppError> {
    probe::probe(&ConnParams::from(&cfg)).await
}

// ------------------------------------------------------------ Live

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Option<Snapshot> {
    state.recorder.latest()
}

#[tauri::command]
pub fn get_conn_status(state: State<'_, AppState>) -> ConnStatus {
    state.modbus.status()
}

#[tauri::command]
pub async fn refresh_now(state: State<'_, AppState>) -> Result<Snapshot, AppError> {
    let snap = state.modbus.read_all().await?;
    state.recorder.record(snap.clone()).await?;
    Ok(snap)
}

#[tauri::command]
pub fn get_poll_config(state: State<'_, AppState>) -> PollConfig {
    state.poll_config()
}

#[tauri::command]
pub async fn set_polling(
    enabled: bool,
    interval_s: Option<u64>,
    state: State<'_, AppState>,
) -> Result<PollConfig, AppError> {
    let mut cfg = state.config();
    cfg.poll_enabled = enabled;
    if let Some(i) = interval_s {
        cfg.poll_interval_s = i;
    }
    state.update_config(cfg).await?;
    Ok(state.poll_config())
}

// ------------------------------------------------------------ Historie / Wartung

#[tauri::command]
pub async fn query_series(
    keys: Vec<String>,
    from: i64,
    to: i64,
    bucket_s: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<Series>, AppError> {
    let gap_s = match bucket_s {
        Some(b) => b as i64 * 3 / 2,
        None => (state.config().poll_interval_s as i64 * 3).max(90),
    };
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || {
        samples::query_series(&db.lock().unwrap(), &keys, from, to, bucket_s, gap_s)
    })
    .await
    .map_err(join_err)?
}

#[tauri::command]
pub async fn prune_samples(
    older_than_days: u32,
    state: State<'_, AppState>,
) -> Result<u64, AppError> {
    let before = chrono::Utc::now().timestamp() - older_than_days as i64 * 86_400;
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || samples::prune(&mut db.lock().unwrap(), before))
        .await
        .map_err(join_err)?
}

#[tauri::command]
pub async fn import_legacy_csv(
    dir: String,
    dry_run: bool,
    state: State<'_, AppState>,
) -> Result<crate::db::import::ImportReport, AppError> {
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || {
        crate::db::import::import_legacy_csv(
            &mut db.lock().unwrap(),
            std::path::Path::new(&dir),
            dry_run,
        )
    })
    .await
    .map_err(join_err)?
}
