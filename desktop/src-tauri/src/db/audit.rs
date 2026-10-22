use crate::db::Db;
use crate::error::AppError;
use crate::pending::AuditEntry;

/// Schreibt Audit-Zeilen aus Live-Commits. Jede Zeile wird gespeichert.
pub fn insert(db: &mut Db, entries: &[AuditEntry]) -> Result<usize, AppError> {
    let tx = db.conn.transaction()?;
    let mut n = 0;
    {
        let mut st = tx.prepare_cached(
            "INSERT INTO audit
             (ts, reg_key, addr, dtype, old_value, new_value, status, message)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?;
        for e in entries {
            n += st.execute((
                e.ts,
                &e.reg_key,
                e.addr,
                &e.dtype,
                &e.old_value,
                &e.new_value,
                &e.status,
                &e.message,
            ))?;
        }
    }
    tx.commit()?;
    Ok(n)
}

/// Neueste zuerst.
pub fn query(db: &Db, from: i64, to: i64, limit: u32) -> Result<Vec<AuditEntry>, AppError> {
    let mut st = db.conn.prepare_cached(
        "SELECT ts, reg_key, addr, dtype, COALESCE(old_value, ''), COALESCE(new_value, ''), status, message
         FROM audit WHERE ts BETWEEN ?1 AND ?2 ORDER BY ts DESC, id DESC LIMIT ?3",
    )?;
    let rows = st.query_map((from, to, limit), |r| {
        Ok(AuditEntry {
            ts: r.get(0)?,
            reg_key: r.get(1)?,
            addr: r.get(2)?,
            dtype: r.get(3)?,
            old_value: r.get(4)?,
            new_value: r.get(5)?,
            status: r.get(6)?,
            message: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ts: i64, status: &str) -> AuditEntry {
        AuditEntry {
            ts,
            reg_key: "hka_raumsoll_eco".into(),
            addr: 2030,
            dtype: "float".into(),
            old_value: "19.0".into(),
            new_value: "19.5".into(),
            status: status.into(),
            message: String::new(),
        }
    }

    #[test]
    fn insert_and_query_newest_first() {
        let mut db = Db::open_in_memory().unwrap();
        assert_eq!(
            insert(&mut db, &[entry(10, "ok"), entry(20, "external_change")]).unwrap(),
            2
        );
        let rows = query(&db, 0, 100, 10).unwrap();
        assert_eq!(rows.iter().map(|r| r.ts).collect::<Vec<_>>(), vec![20, 10]);
        assert_eq!(rows[1], entry(10, "ok"));
    }

    #[test]
    fn live_commits_never_lose_rows_even_if_identical() {
        // Jeder Commit-Ausgang braucht eine Zeile — auch zwei gleiche in derselben Sekunde
        let mut db = Db::open_in_memory().unwrap();
        insert(&mut db, &[entry(10, "external_change")]).unwrap();
        assert_eq!(insert(&mut db, &[entry(10, "external_change")]).unwrap(), 1);
        assert_eq!(query(&db, 0, 100, 10).unwrap().len(), 2);
    }

    #[test]
    fn limit_and_range_respected() {
        let mut db = Db::open_in_memory().unwrap();
        insert(
            &mut db,
            &[entry(10, "ok"), entry(11, "ok"), entry(12, "ok")],
        )
        .unwrap();
        assert_eq!(query(&db, 0, 100, 2).unwrap().len(), 2);
        assert_eq!(query(&db, 11, 11, 10).unwrap().len(), 1);
    }
}
