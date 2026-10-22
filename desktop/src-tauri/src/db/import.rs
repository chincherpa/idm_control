//! Einmaliger, idempotenter Import der Streamlit-CSV-Logs (`logs/wp_*.csv`,
//! `logs/writes_*.csv`). Liest nur — unter `logs/` wird nie etwas geändert.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone};
use serde::Serialize;
use ts_rs::TS;

use crate::db::Db;
use crate::error::AppError;
use crate::registers::by_key;
use crate::value::RegValue;

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FileReport {
    pub file: String,
    /// "samples" oder "audit"
    pub kind: String,
    pub rows_read: u32,
    /// Neu eingefügte DB-Zeilen (Samples bzw. Audit-Einträge).
    pub inserted: u32,
    /// Unlesbare Zeilen (falsche Spaltenzahl, kaputter Zeitstempel).
    pub skipped: u32,
    pub previously_imported: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImportReport {
    pub dry_run: bool,
    pub files: Vec<FileReport>,
    pub warnings: Vec<String>,
}

impl ImportReport {
    pub fn rows_read(&self) -> u32 {
        self.files.iter().map(|f| f.rows_read).sum()
    }
    pub fn inserted(&self) -> u32 {
        self.files.iter().map(|f| f.inserted).sum()
    }
    pub fn skipped(&self) -> u32 {
        self.files.iter().map(|f| f.skipped).sum()
    }
}

/// Python schrieb `datetime.now().isoformat(timespec="seconds")` — naive Ortszeit.
pub fn parse_local_ts(s: &str) -> Option<i64> {
    let s = s.trim();
    let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S"))
        .ok()?;
    // Bei der Zeitumstellung mehrdeutige Zeiten: früheste nehmen.
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|dt| dt.timestamp())
}

fn list(dir: &Path, prefix: &str) -> Result<Vec<PathBuf>, AppError> {
    let rd =
        std::fs::read_dir(dir).map_err(|e| AppError::Config(format!("{}: {e}", dir.display())))?;
    let mut out: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".csv"))
        })
        .collect();
    out.sort();
    Ok(out)
}

pub fn import_legacy_csv(db: &mut Db, dir: &Path, dry_run: bool) -> Result<ImportReport, AppError> {
    let mut report = ImportReport {
        dry_run,
        ..Default::default()
    };
    let jobs = list(dir, "wp_")?
        .into_iter()
        .map(|p| (p, "samples"))
        .chain(list(dir, "writes_")?.into_iter().map(|p| (p, "audit")));
    for (path, kind) in jobs {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let previously_imported = db.conn.query_row(
            "SELECT COUNT(*) FROM import_log WHERE file = ?1",
            [&name],
            |r| r.get::<_, i64>(0),
        )? > 0;
        let mut file = FileReport {
            file: name.clone(),
            kind: kind.into(),
            previously_imported,
            ..Default::default()
        };

        let mut rdr = csv::ReaderBuilder::new()
            .flexible(true)
            .from_path(&path)
            .map_err(|e| AppError::Config(format!("{name}: {e}")))?;
        let header = rdr
            .headers()
            .map_err(|e| AppError::Config(format!("{name}: {e}")))?
            .clone();

        // Eine Transaktion pro Datei; beim Dry-Run wird sie zurückgerollt.
        let reg_ids = header
            .iter()
            // Nur Keys, die in DB *und* aktueller Tabelle stehen; alte DB-Zeilen gelten als unbekannt.
            .map(|h| db.register_id(h).zip(by_key(h)))
            .collect::<Vec<_>>();
        let tx = db.conn.transaction()?;
        match kind {
            "samples" => {
                for (h, id) in header.iter().zip(&reg_ids).skip(1) {
                    if id.is_none() {
                        report
                            .warnings
                            .push(format!("{name}: Spalte '{h}' unbekannt, übersprungen"));
                    }
                }
                let mut st = tx.prepare_cached(
                    "INSERT OR IGNORE INTO sample (register_id, ts, value) VALUES (?1, ?2, ?3)",
                )?;
                for rec in rdr.records() {
                    file.rows_read += 1;
                    let Ok(rec) = rec else {
                        file.skipped += 1;
                        continue;
                    };
                    let ts = rec.get(0).and_then(parse_local_ts);
                    let (Some(ts), true) = (ts, rec.len() == header.len()) else {
                        file.skipped += 1;
                        continue;
                    };
                    for (cell, id) in rec.iter().zip(&reg_ids).skip(1) {
                        let (Some((rid, reg)), false) = (id, cell.trim().is_empty()) else {
                            continue; // leere Zelle = fehlgeschlagener Read => keine Zeile
                        };
                        let value = cell
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .and_then(|v| RegValue::from_f64(reg.dtype, v));
                        match value {
                            Some(v) => file.inserted += st.execute((rid, ts, v.as_f64()))? as u32,
                            None => report.warnings.push(format!(
                                "{name}: Wert '{cell}' passt nicht zu {} ({})",
                                reg.key,
                                reg.dtype.as_str()
                            )),
                        }
                    }
                }
            }
            _ => {
                let mut st = tx.prepare_cached(
                    "INSERT OR IGNORE INTO audit
                     (ts, reg_key, addr, dtype, old_value, new_value, status, message, imported)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)",
                )?;
                for rec in rdr.records() {
                    file.rows_read += 1;
                    let Ok(rec) = rec else {
                        file.skipped += 1;
                        continue;
                    };
                    let ts = rec.get(0).and_then(parse_local_ts);
                    let addr = rec.get(2).and_then(|a| a.parse::<u16>().ok());
                    let (Some(ts), Some(addr), 8) = (ts, addr, rec.len()) else {
                        file.skipped += 1;
                        continue;
                    };
                    file.inserted += st.execute((
                        ts, &rec[1], addr, &rec[3], &rec[4], &rec[5], &rec[6], &rec[7],
                    ))? as u32;
                }
            }
        }
        if dry_run {
            tx.rollback()?;
        } else {
            tx.execute(
                "INSERT INTO import_log (file, rows, imported_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(file) DO UPDATE SET rows = excluded.rows, imported_at = excluded.imported_at",
                (&name, file.rows_read, chrono::Utc::now().timestamp()),
            )?;
            tx.commit()?;
        }
        report.files.push(file);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
    }

    fn count(db: &Db, table: &str) -> i64 {
        db.conn
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn parses_both_timestamp_styles_as_local_time() {
        let a = parse_local_ts("2026-04-19T23:06:22").unwrap();
        let b = parse_local_ts("2026-04-19 23:06:22").unwrap();
        assert_eq!(a, b);
        let expected = Local
            .with_ymd_and_hms(2026, 4, 19, 23, 6, 22)
            .unwrap()
            .timestamp();
        assert_eq!(a, expected);
        assert!(parse_local_ts("kaputt").is_none());
    }

    #[test]
    fn imports_python_fixture() {
        let mut db = Db::open_in_memory().unwrap();
        let r = import_legacy_csv(&mut db, &fixture_dir(), false).unwrap();
        assert_eq!(r.rows_read(), 5);
        assert_eq!(r.inserted(), 5 * 6);
        assert_eq!(r.skipped(), 0);
        assert_eq!(count(&db, "sample"), 30);
        assert_eq!(count(&db, "import_log"), 1);
    }

    #[test]
    fn reimport_inserts_nothing() {
        let mut db = Db::open_in_memory().unwrap();
        import_legacy_csv(&mut db, &fixture_dir(), false).unwrap();
        let r = import_legacy_csv(&mut db, &fixture_dir(), false).unwrap();
        assert_eq!(r.inserted(), 0);
        assert!(r.files[0].previously_imported);
        assert_eq!(count(&db, "sample"), 30);
    }

    #[test]
    fn dry_run_reports_but_writes_nothing() {
        let mut db = Db::open_in_memory().unwrap();
        let r = import_legacy_csv(&mut db, &fixture_dir(), true).unwrap();
        assert!(r.dry_run);
        assert_eq!(r.inserted(), 30);
        assert_eq!(count(&db, "sample"), 0);
        assert_eq!(count(&db, "import_log"), 0);
    }

    #[test]
    fn skips_corrupted_lines_and_unknown_columns() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("wp_2026-05.csv"),
            "timestamp,at_aktuell,rl_wp,sg_status,coil_vorrangladung\n\
             2026-05-01 10:00:00,10.5,1.0,,1\n\
             this is a bad line with wrong columns\n\
             nicht-datum,1,2,3,0\n\
             2026-05-01 11:00:00,11.2,1.0,,0\n",
        )
        .unwrap();
        let mut db = Db::open_in_memory().unwrap();
        let r = import_legacy_csv(&mut db, dir.path(), false).unwrap();
        let f = &r.files[0];
        assert_eq!((f.rows_read, f.skipped), (4, 2));
        // pro gültiger Zeile: at_aktuell + coil; rl_wp unbekannt, sg_status leer
        assert_eq!(f.inserted, 4);
        assert!(r.warnings.iter().any(|w| w.contains("rl_wp")));
        let coil: f64 = db
            .conn
            .query_row(
                "SELECT value FROM sample s JOIN register r ON r.id = s.register_id
                 WHERE r.key = 'coil_vorrangladung' ORDER BY ts LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(coil, 1.0);
    }

    #[test]
    fn imports_audit_csv() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("writes_2026-04.csv"),
            "timestamp,register_key,addr,dtype,old,new,status,message\n\
             2026-04-20T10:00:00,hka_raumsoll_eco,2030,float,19.0,19.5,ok,\n\
             2026-04-20T10:05:00,hka_raumsoll_eco,2030,float,19.5,19.0,external_change,current=20.0\n",
        )
        .unwrap();
        let mut db = Db::open_in_memory().unwrap();
        let r = import_legacy_csv(&mut db, dir.path(), false).unwrap();
        assert_eq!(r.files[0].kind, "audit");
        assert_eq!(r.inserted(), 2);
        let again = import_legacy_csv(&mut db, dir.path(), false).unwrap();
        assert_eq!(again.inserted(), 0);
        assert_eq!(count(&db, "audit"), 2);
    }

    #[test]
    fn values_that_do_not_fit_dtype_are_warned_not_inserted() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("wp_2026-06.csv"),
            "timestamp,verdichter\n2026-06-01 10:00:00,1.5\n2026-06-01 10:01:00,1\n",
        )
        .unwrap();
        let mut db = Db::open_in_memory().unwrap();
        let r = import_legacy_csv(&mut db, dir.path(), false).unwrap();
        assert_eq!(r.inserted(), 1);
        assert!(!r.warnings.is_empty());
    }

    #[test]
    fn stale_register_row_in_db_does_not_panic() {
        // Key steht noch in der DB-Tabelle `register`, aber nicht mehr in REGISTERS
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("wp_2026-07.csv"),
            "timestamp,alt_register,at_aktuell
2026-07-01 10:00:00,1,2.5
",
        )
        .unwrap();
        let mut conn = rusqlite::Connection::open(dir.path().join("t.sqlite3")).unwrap();
        crate::db::migrate::migrate(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO register (key, addr, dtype) VALUES ('alt_register', 9999, 'uint')",
            [],
        )
        .unwrap();
        drop(conn);
        let mut db = Db::open(&dir.path().join("t.sqlite3")).unwrap();
        let r = import_legacy_csv(&mut db, dir.path(), false).unwrap();
        assert_eq!(r.inserted(), 1);
        assert!(r.warnings.iter().any(|w| w.contains("alt_register")));
    }

    #[test]
    fn missing_dir_is_error() {
        let mut db = Db::open_in_memory().unwrap();
        assert!(import_legacy_csv(&mut db, Path::new("Z:/gibt/es/nicht"), true).is_err());
    }
}
