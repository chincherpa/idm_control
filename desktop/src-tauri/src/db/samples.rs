use serde::Serialize;
use ts_rs::TS;

use crate::db::Db;
use crate::error::AppError;
use crate::modbus::Snapshot;

/// Register, deren Buckets summiert statt gemittelt werden
/// (entspricht `history.aggregate()`).
const SUMMED: &[&str] = &["verdichter"];

/// Zeiträume über dieser Länge dürfen nicht roh abgefragt werden.
pub const MAX_RAW_SPAN_S: i64 = 2 * 86_400;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Series {
    pub key: String,
    /// `[ts, wert]`; `null` markiert eine Lücke (fehlende Messungen).
    #[ts(type = "Array<[number, number | null]>")]
    pub points: Vec<(i64, Option<f64>)>,
}

/// Schreibt alle erfolgreich gelesenen Werte plus eine `poll_run`-Zeile.
/// Liefert die Anzahl eingefügter Samples.
pub fn insert_snapshot(db: &mut Db, snap: &Snapshot) -> Result<usize, AppError> {
    let rows: Vec<(i64, f64)> = snap
        .values
        .iter()
        .filter_map(|o| Some((db.register_id(&o.key)?, o.value?.as_f64())))
        .collect();
    let err_count = snap.values.len() - snap.ok_count();
    let tx = db.conn.transaction()?;
    let mut inserted = 0;
    {
        let mut st = tx.prepare_cached(
            "INSERT OR IGNORE INTO sample (register_id, ts, value) VALUES (?1, ?2, ?3)",
        )?;
        for (rid, v) in rows {
            inserted += st.execute((rid, snap.ts, v))?;
        }
    }
    tx.execute(
        "INSERT OR REPLACE INTO poll_run (ts, ok_count, err_count, duration_ms) VALUES (?1, ?2, ?3, ?4)",
        (snap.ts, snap.ok_count() as i64, err_count as i64, snap.duration_ms as i64),
    )?;
    tx.commit()?;
    Ok(inserted)
}

/// Liefert je Key eine Serie im Bereich `[from, to]`. Mit `bucket_s` wird
/// gemittelt (bzw. summiert); Lücken größer als `gap_s` werden als `null` markiert.
pub fn query_series(
    db: &Db,
    keys: &[String],
    from: i64,
    to: i64,
    bucket_s: Option<u32>,
    gap_s: i64,
) -> Result<Vec<Series>, AppError> {
    if bucket_s.is_none() && to - from > MAX_RAW_SPAN_S {
        return Err(AppError::Config(format!(
            "Zeitraum über {} Tage nur aggregiert abfragbar",
            MAX_RAW_SPAN_S / 86_400
        )));
    }
    let mut out = Vec::with_capacity(keys.len());
    for key in keys {
        let rid = db
            .register_id(key)
            .ok_or_else(|| AppError::UnknownRegister(key.clone()))?;
        let raw: Vec<(i64, f64)> = match bucket_s {
            None => {
                let mut st = db.conn.prepare_cached(
                    "SELECT ts, value FROM sample
                     WHERE register_id = ?1 AND ts BETWEEN ?2 AND ?3 ORDER BY ts",
                )?;
                st.query_map((rid, from, to), |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()?
            }
            Some(b) => {
                let b = b.max(1) as i64;
                let agg = if SUMMED.contains(&key.as_str()) {
                    "SUM"
                } else {
                    "AVG"
                };
                let mut st = db.conn.prepare_cached(&format!(
                    "SELECT (ts / ?4) * ?4 AS bucket, {agg}(value) FROM sample
                     WHERE register_id = ?1 AND ts BETWEEN ?2 AND ?3
                     GROUP BY bucket ORDER BY bucket"
                ))?;
                st.query_map((rid, from, to, b), |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()?
            }
        };
        let mut points = Vec::with_capacity(raw.len());
        let mut prev: Option<i64> = None;
        for (ts, v) in raw {
            if let Some(p) = prev
                && ts - p > gap_s
            {
                points.push((p + 1, None));
            }
            points.push((ts, Some(v)));
            prev = Some(ts);
        }
        out.push(Series {
            key: key.clone(),
            points,
        });
    }
    Ok(out)
}

/// Löscht Samples und Poll-Runs älter als `before_ts`. Liefert gelöschte Samples.
pub fn prune(db: &mut Db, before_ts: i64) -> Result<u64, AppError> {
    let tx = db.conn.transaction()?;
    let n = tx.execute("DELETE FROM sample WHERE ts < ?1", [before_ts])?;
    tx.execute("DELETE FROM poll_run WHERE ts < ?1", [before_ts])?;
    tx.commit()?;
    Ok(n as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modbus::ReadOutcome;
    use crate::value::RegValue;

    fn snap(ts: i64, vals: &[(&str, Option<RegValue>)]) -> Snapshot {
        Snapshot {
            ts,
            duration_ms: 100,
            values: vals
                .iter()
                .map(|(k, v)| ReadOutcome {
                    key: k.to_string(),
                    value: *v,
                    error: v.is_none().then(|| "IllegalDataAddress".to_string()),
                })
                .collect(),
        }
    }

    fn keys(k: &[&str]) -> Vec<String> {
        k.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn migration_is_idempotent_and_registers_seeded() {
        let mut db = Db::open_in_memory().unwrap();
        crate::db::migrate::migrate(&mut db.conn).unwrap();
        let n: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM register", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n as usize, crate::registers::REGISTERS.len());
        assert!(db.register_id("frischwasser_zapf").is_some());
    }

    #[test]
    fn failed_reads_are_absent_rows() {
        let mut db = Db::open_in_memory().unwrap();
        let s = snap(
            1000,
            &[
                ("at_aktuell", Some(RegValue::Float(9.5))),
                ("sg_status", None),
            ],
        );
        assert_eq!(insert_snapshot(&mut db, &s).unwrap(), 1);
        let (ok, err): (i64, i64) = db
            .conn
            .query_row(
                "SELECT ok_count, err_count FROM poll_run WHERE ts = 1000",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((ok, err), (1, 1));
        let series = query_series(&db, &keys(&["sg_status"]), 0, 2000, None, 90).unwrap();
        assert!(series[0].points.is_empty());
    }

    #[test]
    fn duplicate_ts_is_ignored() {
        let mut db = Db::open_in_memory().unwrap();
        let s = snap(1000, &[("at_aktuell", Some(RegValue::Float(1.0)))]);
        insert_snapshot(&mut db, &s).unwrap();
        assert_eq!(insert_snapshot(&mut db, &s).unwrap(), 0);
    }

    #[test]
    fn raw_series_marks_gaps_with_null() {
        let mut db = Db::open_in_memory().unwrap();
        for ts in [0, 30, 60, 300, 330] {
            insert_snapshot(
                &mut db,
                &snap(ts, &[("vl_wp", Some(RegValue::Float(ts as f64)))]),
            )
            .unwrap();
        }
        let s = query_series(&db, &keys(&["vl_wp"]), 0, 400, None, 90).unwrap();
        assert_eq!(
            s[0].points,
            vec![
                (0, Some(0.0)),
                (30, Some(30.0)),
                (60, Some(60.0)),
                (61, None),
                (300, Some(300.0)),
                (330, Some(330.0))
            ]
        );
    }

    #[test]
    fn bucketed_series_averages_and_sums_verdichter() {
        let mut db = Db::open_in_memory().unwrap();
        for (ts, t, v) in [(0, 10.0, 1), (100, 20.0, 1), (300, 30.0, 0), (400, 50.0, 1)] {
            insert_snapshot(
                &mut db,
                &snap(
                    ts,
                    &[
                        ("vl_wp", Some(RegValue::Float(t))),
                        ("verdichter", Some(RegValue::Uint(v))),
                    ],
                ),
            )
            .unwrap();
        }
        let s = query_series(&db, &keys(&["vl_wp", "verdichter"]), 0, 600, Some(300), 450).unwrap();
        assert_eq!(s[0].key, "vl_wp");
        assert_eq!(s[0].points, vec![(0, Some(15.0)), (300, Some(40.0))]);
        assert_eq!(s[1].points, vec![(0, Some(2.0)), (300, Some(1.0))]);
    }

    #[test]
    fn raw_query_over_two_days_rejected() {
        let db = Db::open_in_memory().unwrap();
        assert!(query_series(&db, &keys(&["vl_wp"]), 0, MAX_RAW_SPAN_S + 1, None, 90).is_err());
        assert!(
            query_series(
                &db,
                &keys(&["vl_wp"]),
                0,
                MAX_RAW_SPAN_S + 1,
                Some(300),
                450
            )
            .is_ok()
        );
    }

    #[test]
    fn unknown_key_rejected() {
        let db = Db::open_in_memory().unwrap();
        assert!(query_series(&db, &keys(&["rl_wp"]), 0, 10, None, 90).is_err());
    }

    #[test]
    fn prune_deletes_old_rows_only() {
        let mut db = Db::open_in_memory().unwrap();
        for ts in [100, 200, 300] {
            insert_snapshot(&mut db, &snap(ts, &[("vl_wp", Some(RegValue::Float(1.0)))])).unwrap();
        }
        assert_eq!(prune(&mut db, 250).unwrap(), 2);
        let s = query_series(&db, &keys(&["vl_wp"]), 0, 1000, None, 1000).unwrap();
        assert_eq!(s[0].points, vec![(300, Some(1.0))]);
    }
}
