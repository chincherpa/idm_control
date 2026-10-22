use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::config::AppConfig;
use crate::db::SharedDb;
use crate::error::AppError;
use crate::events::{AppEvent, EventSink, PollConfig};
use crate::modbus::actor::ModbusHandle;
use crate::modbus::conn::ConnParams;
use crate::pending::{DEFAULT_MAX_WRITES_PER_HOUR, PendingStore, RateGuard};
use crate::poller::{Poller, Recorder};

pub struct AppState {
    pub modbus: ModbusHandle,
    pub recorder: Arc<Recorder>,
    pub db: SharedDb,
    pub config: Mutex<AppConfig>,
    pub config_path: PathBuf,
    pub poller: tokio::sync::Mutex<Option<Poller>>,
    pub sink: EventSink,
    pub pending: Arc<PendingStore>,
    pub write_guard: Arc<tokio::sync::Mutex<RateGuard>>,
}

impl AppState {
    pub fn new(db: SharedDb, config: AppConfig, config_path: PathBuf, sink: EventSink) -> Self {
        let modbus = ModbusHandle::spawn(ConnParams::from(&config), sink.clone());
        let recorder = Arc::new(Recorder::new(db.clone(), sink.clone()));
        Self {
            modbus,
            recorder,
            db,
            config: Mutex::new(config),
            config_path,
            poller: tokio::sync::Mutex::new(None),
            sink,
            pending: Arc::new(PendingStore::default()),
            write_guard: Arc::new(tokio::sync::Mutex::new(RateGuard::new(
                DEFAULT_MAX_WRITES_PER_HOUR,
            ))),
        }
    }

    pub fn config(&self) -> AppConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn poll_config(&self) -> PollConfig {
        let c = self.config();
        PollConfig {
            enabled: c.poll_enabled,
            interval_s: c.poll_interval_s,
        }
    }

    /// Stoppt einen laufenden Poller und startet ihn gemäß Config neu.
    /// Ein laufendes Intervall wird nie mutiert.
    pub async fn apply_polling(&self) {
        let cfg = self.config();
        let mut slot = self.poller.lock().await;
        if let Some(p) = slot.take() {
            p.stop().await;
        }
        if cfg.poll_enabled {
            *slot = Some(Poller::start(
                self.modbus.clone(),
                self.recorder.clone(),
                cfg.poll_interval_s,
            ));
        }
        (self.sink)(AppEvent::PollConfig(self.poll_config()));
    }

    /// Validiert, speichert und wendet eine neue Config an.
    pub async fn update_config(&self, new: AppConfig) -> Result<AppConfig, AppError> {
        new.validate()?;
        new.save(&self.config_path)?;
        let old = std::mem::replace(&mut *self.config.lock().unwrap(), new.clone());
        if ConnParams::from(&old) != ConnParams::from(&new) {
            self.modbus.reconfigure(ConnParams::from(&new)).await?;
        }
        if (old.poll_enabled, old.poll_interval_s) != (new.poll_enabled, new.poll_interval_s) {
            self.apply_polling().await;
        }
        Ok(new)
    }
}
