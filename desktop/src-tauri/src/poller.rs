//! Hintergrund-Polling und das Verbuchen von Snapshots (Cache, DB, Event).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use tokio_util::sync::CancellationToken;

use crate::db::{SharedDb, samples};
use crate::error::AppError;
use crate::events::{AppEvent, EventSink};
use crate::modbus::Snapshot;
use crate::modbus::actor::ModbusHandle;

/// Nimmt jeden Snapshot entgegen — egal ob vom Poller oder von „Jetzt abfragen".
pub struct Recorder {
    db: SharedDb,
    latest: Mutex<Option<Snapshot>>,
    sink: EventSink,
}

impl Recorder {
    pub fn new(db: SharedDb, sink: EventSink) -> Self {
        Self {
            db,
            latest: Mutex::new(None),
            sink,
        }
    }

    /// Letzter Snapshot mit mindestens einem gelesenen Wert.
    pub fn latest(&self) -> Option<Snapshot> {
        self.latest.lock().unwrap().clone()
    }

    pub async fn record(&self, snap: Snapshot) -> Result<(), AppError> {
        let db = self.db.clone();
        let s = snap.clone();
        tokio::task::spawn_blocking(move || samples::insert_snapshot(&mut db.lock().unwrap(), &s))
            .await
            .map_err(|e| AppError::Db(e.to_string()))??;
        if snap.ok_count() > 0 {
            *self.latest.lock().unwrap() = Some(snap.clone());
            (self.sink)(AppEvent::LiveUpdate(snap));
        }
        Ok(())
    }
}

pub struct Poller {
    cancel: CancellationToken,
    join: JoinHandle<()>,
}

impl Poller {
    pub fn start(modbus: ModbusHandle, recorder: Arc<Recorder>, interval_s: u64) -> Self {
        let cancel = CancellationToken::new();
        let token = cancel.clone();
        let join = tokio::spawn(async move {
            let mut iv = tokio::time::interval(Duration::from_secs(interval_s.max(1)));
            iv.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = token.cancelled() => break,
                    _ = iv.tick() => {}
                }
                let Some(rx) = modbus.try_read_all() else {
                    log::debug!("Poll übersprungen: Actor beschäftigt");
                    continue;
                };
                let snap = tokio::select! {
                    _ = token.cancelled() => break,
                    r = rx => match r { Ok(s) => s, Err(_) => break },
                };
                if let Err(e) = recorder.record(snap).await {
                    log::error!("Snapshot nicht gespeichert: {e}");
                }
            }
        });
        Self { cancel, join }
    }

    pub async fn stop(self) {
        self.cancel.cancel();
        let _ = self.join.await;
    }
}
