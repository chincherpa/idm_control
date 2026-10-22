//! SQLite-Persistenz (rusqlite). Langes/schmales Schema: eine Zeile pro
//! (Register, Zeitpunkt); ein fehlgeschlagener Read ist eine fehlende Zeile.

pub mod audit;
pub mod import;
pub mod migrate;
pub mod samples;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::AppError;

pub struct Db {
    pub conn: Connection,
    reg_ids: HashMap<String, i64>,
}

/// Geteilter Handle; nur innerhalb `spawn_blocking` sperren.
pub type SharedDb = Arc<Mutex<Db>>;

impl Db {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self, AppError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self, AppError> {
        migrate::migrate(&mut conn)?;
        let reg_ids = {
            let mut st = conn.prepare("SELECT key, id FROM register")?;
            st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?
                .collect::<Result<HashMap<_, _>, _>>()?
        };
        Ok(Self { conn, reg_ids })
    }

    pub fn register_id(&self, key: &str) -> Option<i64> {
        self.reg_ids.get(key).copied()
    }
}
