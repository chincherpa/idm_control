use rusqlite::Connection;

use crate::error::AppError;
use crate::registers::REGISTERS;

const MIGRATIONS: &[&str] = &[
    // v1
    r#"
    CREATE TABLE register (
      id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, addr INTEGER NOT NULL, dtype TEXT NOT NULL);

    CREATE TABLE sample (
      register_id INTEGER NOT NULL REFERENCES register(id),
      ts          INTEGER NOT NULL,
      value       REAL    NOT NULL,
      PRIMARY KEY (register_id, ts)
    ) WITHOUT ROWID;
    CREATE INDEX sample_ts ON sample(ts);

    CREATE TABLE poll_run (ts INTEGER PRIMARY KEY, ok_count INTEGER, err_count INTEGER, duration_ms INTEGER);

    CREATE TABLE audit (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      ts INTEGER NOT NULL, reg_key TEXT NOT NULL, addr INTEGER NOT NULL, dtype TEXT NOT NULL,
      old_value TEXT, new_value TEXT, status TEXT NOT NULL, message TEXT NOT NULL DEFAULT '');
    CREATE UNIQUE INDEX audit_dedup ON audit(ts, reg_key, status, new_value);

    CREATE TABLE import_log (id INTEGER PRIMARY KEY, file TEXT UNIQUE, rows INTEGER, imported_at INTEGER);
    "#,
    // v2: Dedup nur noch für importierte Audit-Zeilen — Live-Commits verlieren nie eine Zeile.
    r#"
    ALTER TABLE audit ADD COLUMN imported INTEGER NOT NULL DEFAULT 0;
    DROP INDEX audit_dedup;
    CREATE UNIQUE INDEX audit_import_dedup ON audit(ts, reg_key, status, new_value) WHERE imported = 1;
    "#,
];

pub fn migrate(conn: &mut Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);",
    )?;
    let current: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_version",
        [],
        |r| r.get(0),
    )?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute("DELETE FROM schema_version", [])?;
        tx.execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            [i as i64 + 1],
        )?;
        tx.commit()?;
    }
    upsert_registers(conn)
}

/// Spiegelt die const-Tabelle in `register`. Bestehende IDs bleiben stabil.
fn upsert_registers(conn: &mut Connection) -> Result<(), AppError> {
    let tx = conn.transaction()?;
    {
        let mut st = tx.prepare(
            "INSERT INTO register (key, addr, dtype) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET addr = excluded.addr, dtype = excluded.dtype",
        )?;
        for r in REGISTERS {
            st.execute((r.key, r.addr, r.dtype.as_str()))?;
        }
    }
    tx.commit()?;
    Ok(())
}
