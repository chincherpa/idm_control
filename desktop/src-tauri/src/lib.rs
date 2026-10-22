pub mod codec;
pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod events;
pub mod modbus;
pub mod pending;
pub mod poller;
pub mod registers;
pub mod state;
pub mod value;

use std::sync::{Arc, Mutex};

use tauri::{Emitter, Manager};

use crate::config::AppConfig;
use crate::db::Db;
use crate::events::EventSink;
use crate::state::AppState;

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    registers::validate()?;

    let config_path = app.path().app_config_dir()?.join("config.json");
    let config = AppConfig::load(&config_path).unwrap_or_else(|e| {
        log::error!("Config unlesbar, nutze Defaults: {e}");
        AppConfig::default()
    });

    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    let db_path = data_dir.join("idm.sqlite3");
    log::info!("Datenbank: {}", db_path.display());
    let mut db = Db::open(&db_path)?;

    let cutoff = chrono::Utc::now().timestamp() - config.retention_days as i64 * 86_400;
    match db::samples::prune(&mut db, cutoff) {
        Ok(n) if n > 0 => log::info!("{n} alte Samples entfernt"),
        Ok(_) => {}
        Err(e) => log::error!("Pruning fehlgeschlagen: {e}"),
    }

    let handle = app.handle().clone();
    let sink: EventSink = Arc::new(move |ev| {
        if let Err(e) = handle.emit(ev.name(), ev.payload()) {
            log::error!("Event {} nicht gesendet: {e}", ev.name());
        }
    });

    // Actor und Poller brauchen den Tokio-Kontext der Tauri-Runtime.
    let state = tauri::async_runtime::block_on(async {
        let state = AppState::new(Arc::new(Mutex::new(db)), config, config_path, sink);
        state.apply_polling().await;
        state
    });
    app.manage(state);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .level(log::LevelFilter::Info)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::LogDir { file_name: None },
                ))
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ))
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(5))
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            commands::get_registers,
            commands::get_group_layout,
            commands::get_config,
            commands::set_config,
            commands::test_connection,
            commands::get_snapshot,
            commands::get_conn_status,
            commands::refresh_now,
            commands::get_poll_config,
            commands::set_polling,
            commands::query_series,
            commands::prune_samples,
            commands::import_legacy_csv,
            commands::get_pending,
            commands::stage_change,
            commands::discard_change,
            commands::discard_all,
            commands::commit_all,
            commands::query_audit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
