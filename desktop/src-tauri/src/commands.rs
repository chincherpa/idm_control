//! Tauri-Commands. Dünn: Validierung und Logik liegen in den Fachmodulen.

use tauri::State;

use crate::config::AppConfig;
use crate::db::samples::{self, Series};
use crate::error::AppError;
use crate::events::{AppEvent, ConnStatus, PollConfig};
use crate::modbus::Snapshot;
use crate::modbus::conn::ConnParams;
use crate::modbus::probe::{self, ProbeResult};
use crate::pending::{self, AuditEntry, CommitResult, PendingChange};
use crate::registers::{self, GroupLayout, REGISTERS, Register};
use crate::state::AppState;
use crate::value::RegValue;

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

// ------------------------------------------------------------ Pending / Commit

fn emit_pending(state: &AppState) -> Vec<PendingChange> {
    let list = state.pending.list();
    (state.sink)(AppEvent::Other(
        "pending:changed",
        serde_json::to_value(&list).unwrap_or_default(),
    ));
    list
}

#[tauri::command]
pub fn get_pending(state: State<'_, AppState>) -> Vec<PendingChange> {
    state.pending.list()
}

/// Der Ausgangswert kommt aus dem letzten Snapshot — nie aus der UI.
#[tauri::command]
pub fn stage_change(
    key: String,
    new_value: RegValue,
    state: State<'_, AppState>,
) -> Result<Vec<PendingChange>, AppError> {
    let reg = registers::by_key(&key).ok_or_else(|| AppError::UnknownRegister(key.clone()))?;
    let old = state
        .recorder
        .latest()
        .and_then(|s| s.get(&key).and_then(|o| o.value))
        .ok_or_else(|| {
            AppError::Config(format!(
                "{}: kein Live-Wert verfügbar — erst abfragen",
                reg.label
            ))
        })?;
    state.pending.stage(reg, old, new_value)?;
    Ok(emit_pending(&state))
}

#[tauri::command]
pub fn discard_change(key: String, state: State<'_, AppState>) -> Vec<PendingChange> {
    state.pending.discard(&key);
    emit_pending(&state)
}

#[tauri::command]
pub fn discard_all(state: State<'_, AppState>) -> Vec<PendingChange> {
    state.pending.discard_all();
    emit_pending(&state)
}

#[tauri::command]
pub async fn commit_all(
    force_external: bool,
    state: State<'_, AppState>,
) -> Result<Vec<CommitResult>, AppError> {
    let store = state.pending.clone();
    let guard = state.write_guard.clone();
    let sink = state.sink.clone();
    let (tx, rx) = tokio::sync::oneshot::channel();

    // Läuft im Modbus-Actor: kein Poll kann sich zwischen Re-Read und Write schieben.
    state
        .modbus
        .with_link(Box::new(move |mut link| {
            Box::pin(async move {
                let mut guard = guard.lock().await;
                let out = pending::commit_all(
                    &mut link,
                    &store,
                    force_external,
                    &mut guard,
                    || chrono::Utc::now().timestamp(),
                    |index, total, key| {
                        sink(AppEvent::Other(
                            "commit:progress",
                            serde_json::json!({ "index": index, "total": total, "key": key }),
                        ))
                    },
                )
                .await;
                let _ = tx.send(out);
                link
            })
        }))
        .await?;
    let (results, audit_rows) = rx
        .await
        .map_err(|_| AppError::Transport("Commit abgebrochen".into()))?;

    let db = state.db.clone();
    let written = tokio::task::spawn_blocking(move || {
        crate::db::audit::insert(&mut db.lock().unwrap(), &audit_rows)
    })
    .await
    .map_err(join_err)?;
    if let Err(e) = written {
        log::error!("Audit nicht geschrieben: {e}");
    }

    emit_pending(&state);
    (state.sink)(AppEvent::Other(
        "commit:finished",
        serde_json::to_value(&results).unwrap_or_default(),
    ));

    // Live-Werte nach dem Write auffrischen (wie refresh_live() in app.py).
    if let Ok(snap) = state.modbus.read_all().await {
        let _ = state.recorder.record(snap).await;
    }
    Ok(results)
}

#[tauri::command]
pub async fn query_audit(
    from: i64,
    to: i64,
    limit: u32,
    state: State<'_, AppState>,
) -> Result<Vec<AuditEntry>, AppError> {
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || {
        crate::db::audit::query(&db.lock().unwrap(), from, to, limit)
    })
    .await
    .map_err(join_err)?
}
