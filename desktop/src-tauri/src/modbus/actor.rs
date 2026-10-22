//! Ein Task besitzt den Socket, alles andere schickt ihm Jobs. Damit sind
//! Poll-Reads und Commits auf derselben Verbindung strukturell serialisiert.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use tokio::sync::{mpsc, oneshot};

use crate::error::AppError;
use crate::events::{AppEvent, ConnState, ConnStatus, EventSink};
use crate::modbus::Snapshot;
use crate::modbus::conn::ConnParams;
use crate::modbus::link::{DeviceIo, Link};
use crate::registers::Register;
use crate::value::RegValue;

/// Arbeit, die exklusiven Zugriff auf die Verbindung braucht (z. B. ein Commit).
/// Die Aufgabe bekommt den `Link` geliehen (per Move) und gibt ihn zurück.
pub type LinkTask = Box<dyn FnOnce(Link) -> Pin<Box<dyn Future<Output = Link> + Send>> + Send>;

pub enum Job {
    ReadAll {
        resp: oneshot::Sender<Snapshot>,
    },
    ReadOne {
        reg: &'static Register,
        resp: oneshot::Sender<Result<RegValue, AppError>>,
    },
    Reconfigure(ConnParams),
    WithLink(LinkTask),
}

#[derive(Clone)]
pub struct ModbusHandle {
    tx: mpsc::Sender<Job>,
    status: Arc<Mutex<ConnStatus>>,
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn gone() -> AppError {
    AppError::Transport("Modbus-Actor beendet".into())
}

impl ModbusHandle {
    pub fn spawn(params: ConnParams, sink: EventSink) -> Self {
        let (tx, rx) = mpsc::channel(8);
        let status = Arc::new(Mutex::new(ConnStatus {
            state: ConnState::Unknown,
            message: None,
            ts: now(),
        }));
        tokio::spawn(run(Link::new(params), rx, status.clone(), sink));
        Self { tx, status }
    }

    pub fn status(&self) -> ConnStatus {
        self.status.lock().unwrap().clone()
    }

    pub async fn read_all(&self) -> Result<Snapshot, AppError> {
        let (resp, rx) = oneshot::channel();
        self.tx
            .send(Job::ReadAll { resp })
            .await
            .map_err(|_| gone())?;
        rx.await.map_err(|_| gone())
    }

    /// Nicht-blockierend: `None`, wenn die Queue voll ist (es läuft schon etwas).
    pub fn try_read_all(&self) -> Option<oneshot::Receiver<Snapshot>> {
        let (resp, rx) = oneshot::channel();
        self.tx.try_send(Job::ReadAll { resp }).ok().map(|_| rx)
    }

    pub async fn read_one(&self, reg: &'static Register) -> Result<RegValue, AppError> {
        let (resp, rx) = oneshot::channel();
        self.tx
            .send(Job::ReadOne { reg, resp })
            .await
            .map_err(|_| gone())?;
        rx.await.map_err(|_| gone())?
    }

    pub async fn reconfigure(&self, params: ConnParams) -> Result<(), AppError> {
        self.tx
            .send(Job::Reconfigure(params))
            .await
            .map_err(|_| gone())
    }

    /// Führt `task` mit exklusivem Zugriff auf die Verbindung aus.
    pub async fn with_link(&self, task: LinkTask) -> Result<(), AppError> {
        self.tx.send(Job::WithLink(task)).await.map_err(|_| gone())
    }
}

async fn run(
    mut link: Link,
    mut rx: mpsc::Receiver<Job>,
    status: Arc<Mutex<ConnStatus>>,
    sink: EventSink,
) {
    let set = |state: ConnState, message: Option<String>| {
        let mut s = status.lock().unwrap();
        let changed = s.state != state;
        *s = ConnStatus {
            state,
            message,
            ts: now(),
        };
        if changed {
            sink(AppEvent::ConnStatus(s.clone()));
        }
    };

    while let Some(job) = rx.recv().await {
        match job {
            Job::ReadAll { resp } => {
                let (snap, fatal) = link.read_all().await;
                match fatal {
                    Some(e) => {
                        log::warn!("Poll fehlgeschlagen: {e}");
                        set(ConnState::Error, Some(e.to_string()));
                    }
                    None => set(ConnState::Connected, None),
                }
                let _ = resp.send(snap);
            }
            Job::ReadOne { reg, resp } => {
                let _ = resp.send(link.read_one(reg).await);
            }
            Job::Reconfigure(params) => {
                link.reconfigure(params);
                set(ConnState::Unknown, None);
            }
            Job::WithLink(task) => link = task(link).await,
        }
    }
}
