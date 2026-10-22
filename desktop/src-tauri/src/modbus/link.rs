//! Selbstheilende Verbindung: verbindet bei Bedarf und verwirft einen
//! vergifteten `Context` vor dem nächsten Job (Pendant zu `get_client.clear()`).

use std::future::Future;

use crate::error::AppError;
use crate::modbus::conn::{ConnParams, ModbusConn};
use crate::modbus::{ReadOutcome, Snapshot};
use crate::registers::{REGISTERS, Register};
use crate::value::RegValue;

/// Gerätezugriff, gegen den die Commit-Maschine geschrieben ist.
pub trait DeviceIo {
    fn read_one(
        &mut self,
        reg: &'static Register,
    ) -> impl Future<Output = Result<RegValue, AppError>> + Send;
    fn write_one(
        &mut self,
        reg: &'static Register,
        value: RegValue,
    ) -> impl Future<Output = Result<(), AppError>> + Send;
}

pub struct Link {
    params: ConnParams,
    conn: Option<ModbusConn>,
}

impl Link {
    pub fn new(params: ConnParams) -> Self {
        Self { params, conn: None }
    }

    pub fn params(&self) -> &ConnParams {
        &self.params
    }

    /// Neue Parameter; die bestehende Verbindung wird geschlossen.
    pub fn reconfigure(&mut self, params: ConnParams) {
        self.params = params;
        self.conn = None;
    }

    async fn ensure(&mut self) -> Result<&mut ModbusConn, AppError> {
        if self.conn.as_ref().is_some_and(|c| c.is_poisoned()) {
            log::warn!("Modbus-Verbindung vergiftet, baue neu auf");
            self.conn = None;
        }
        if self.conn.is_none() {
            self.conn = Some(ModbusConn::connect(&self.params).await?);
        }
        Ok(self.conn.as_mut().expect("eben gesetzt"))
    }

    fn drop_if_poisoned(&mut self) -> Option<String> {
        if self.conn.as_ref().is_some_and(|c| c.is_poisoned()) {
            self.conn = None;
            return Some("Verbindung unterbrochen".into());
        }
        None
    }

    /// Liest die komplette Tabelle. Der zweite Wert ist `Some`, wenn die
    /// Verbindung als Ganzes gestört ist (Connect-Fehler oder Transport/Timeout).
    pub async fn read_all(&mut self) -> (Snapshot, Option<AppError>) {
        let ts = chrono::Utc::now().timestamp();
        let conn = match self.ensure().await {
            Ok(c) => c,
            Err(e) => {
                let msg = e.to_string();
                let values = REGISTERS
                    .iter()
                    .map(|r| ReadOutcome {
                        key: r.key.into(),
                        value: None,
                        error: Some(msg.clone()),
                    })
                    .collect();
                return (
                    Snapshot {
                        ts,
                        duration_ms: 0,
                        values,
                    },
                    Some(e),
                );
            }
        };
        let snap = conn.read_all(REGISTERS.iter()).await;
        let fatal = self.drop_if_poisoned().map(|_| {
            let first = snap
                .values
                .iter()
                .find_map(|o| o.error.clone())
                .unwrap_or_default();
            AppError::Transport(first)
        });
        (snap, fatal)
    }
}

impl DeviceIo for Link {
    async fn read_one(&mut self, reg: &'static Register) -> Result<RegValue, AppError> {
        let r = self.ensure().await?.read(reg).await;
        self.drop_if_poisoned();
        r
    }

    async fn write_one(&mut self, reg: &'static Register, value: RegValue) -> Result<(), AppError> {
        let r = self.ensure().await?.write(reg, value).await;
        self.drop_if_poisoned();
        r
    }
}
