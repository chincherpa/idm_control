//! Pending-Änderungen und Commit-Zustandsmaschine — Port von `src/settings_diff.py`.
//!
//! Pro Änderung: re-read → vergleichen → höchstens ein Write → Audit-Zeile.
//! Erfolgreiche und übersprungene Änderungen verlassen den Store; extern
//! geänderte und fehlerhafte bleiben stehen, bis der Nutzer entscheidet.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use indexmap::IndexMap;
use serde::Serialize;
use ts_rs::TS;

use crate::error::AppError;
use crate::modbus::conn::validate_write;
use crate::modbus::link::DeviceIo;
use crate::registers::{Register, by_key};
use crate::value::RegValue;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PendingChange {
    pub key: String,
    pub label: String,
    pub old_value: RegValue,
    pub new_value: RegValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CommitStatus {
    Ok,
    SkippedEqual,
    ExternalChange,
    Error,
}

impl CommitStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            CommitStatus::Ok => "ok",
            CommitStatus::SkippedEqual => "skipped_equal",
            CommitStatus::ExternalChange => "external_change",
            CommitStatus::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommitResult {
    pub key: String,
    pub label: String,
    pub old_value: RegValue,
    pub new_value: RegValue,
    pub status: CommitStatus,
    pub message: String,
}

/// Eine Zeile für die `audit`-Tabelle (Spalten wie `writes_*.csv`).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AuditEntry {
    #[ts(type = "number")]
    pub ts: i64,
    pub reg_key: String,
    pub addr: u16,
    pub dtype: String,
    pub old_value: String,
    pub new_value: String,
    pub status: String,
    pub message: String,
}

#[derive(Default)]
pub struct PendingStore(Mutex<IndexMap<&'static str, PendingChange>>);

impl PendingStore {
    /// Merkt eine Änderung vor. `old == new` entfernt einen bestehenden Eintrag
    /// (Python-Semantik). Typ und Wertebereich werden sofort geprüft.
    pub fn stage(
        &self,
        reg: &'static Register,
        old: RegValue,
        new: RegValue,
    ) -> Result<(), AppError> {
        validate_write(reg, &new)?;
        let mut map = self.0.lock().unwrap();
        if old.eq_for_commit(&new) {
            // Nicht wirklich eine Änderung → evtl. bestehenden Eintrag entfernen
            map.shift_remove(reg.key);
        } else {
            let change = PendingChange {
                key: reg.key.into(),
                label: reg.label.into(),
                old_value: old,
                new_value: new,
            };
            map.insert(reg.key, change);
        }
        Ok(())
    }

    pub fn discard(&self, key: &str) {
        self.0.lock().unwrap().shift_remove(key);
    }

    /// Entfernt den Eintrag nur, wenn er noch auf `new_value` steht — ein während
    /// des Commits neu vorgemerkter Wert bleibt erhalten.
    pub fn discard_if_unchanged(&self, key: &str, new_value: &RegValue) {
        let mut map = self.0.lock().unwrap();
        if map.get(key).is_some_and(|p| p.new_value == *new_value) {
            map.shift_remove(key);
        }
    }

    pub fn discard_all(&self) {
        self.0.lock().unwrap().clear();
    }

    pub fn list(&self) -> Vec<PendingChange> {
        self.0.lock().unwrap().values().cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.0.lock().unwrap().is_empty()
    }
}

/// Schutz gegen EEPROM-Verschleiß durch Bugs: höchstens `max_per_hour`
/// Writes pro Register und Stunde.
pub struct RateGuard {
    max_per_hour: usize,
    writes: HashMap<&'static str, VecDeque<i64>>,
}

impl RateGuard {
    pub fn new(max_per_hour: usize) -> Self {
        Self {
            max_per_hour,
            writes: HashMap::new(),
        }
    }

    /// `Err`, wenn das Limit erreicht ist; sonst wird der Write vermerkt.
    pub fn admit(&mut self, key: &'static str, now: i64) -> Result<(), AppError> {
        let q = self.writes.entry(key).or_default();
        while q.front().is_some_and(|t| now - *t >= 3600) {
            q.pop_front();
        }
        if q.len() >= self.max_per_hour {
            log::warn!(
                "Schreiblimit für {key} erreicht ({} pro Stunde)",
                self.max_per_hour
            );
            return Err(AppError::Config(format!(
                "Schreiblimit erreicht: {key} wurde in der letzten Stunde bereits {}× geschrieben",
                q.len()
            )));
        }
        q.push_back(now);
        Ok(())
    }
}

pub const DEFAULT_MAX_WRITES_PER_HOUR: usize = 10;

pub async fn commit_all(
    io: &mut impl DeviceIo,
    store: &PendingStore,
    force_external: bool,
    guard: &mut RateGuard,
    now: impl Fn() -> i64,
    mut progress: impl FnMut(usize, usize, &str),
) -> (Vec<CommitResult>, Vec<AuditEntry>) {
    let changes = store.list();
    let total = changes.len();
    let mut results = Vec::with_capacity(total);
    let mut audit = Vec::with_capacity(total);

    for (i, pc) in changes.into_iter().enumerate() {
        progress(i, total, &pc.key);
        let Some(reg) = by_key(&pc.key) else { continue };
        let mut decide = |status: CommitStatus, message: String, audit_message: String| {
            audit.push(AuditEntry {
                ts: now(),
                reg_key: reg.key.into(),
                addr: reg.addr,
                dtype: reg.dtype.as_str().into(),
                old_value: pc.old_value.to_string(),
                new_value: pc.new_value.to_string(),
                status: status.as_str().into(),
                message: audit_message,
            });
            if matches!(status, CommitStatus::Ok | CommitStatus::SkippedEqual) {
                store.discard_if_unchanged(reg.key, &pc.new_value);
            }
            results.push(CommitResult {
                key: pc.key.clone(),
                label: pc.label.clone(),
                old_value: pc.old_value,
                new_value: pc.new_value,
                status,
                message,
            });
        };

        // Bereichsprüfung vor jedem Roundtrip
        if let Err(e) = validate_write(reg, &pc.new_value) {
            decide(CommitStatus::Error, e.to_string(), e.to_string());
            continue;
        }

        let current = match io.read_one(reg).await {
            Ok(v) => v,
            Err(e) => {
                let msg = format!("Re-Read fehlgeschlagen: {e}");
                decide(CommitStatus::Error, msg.clone(), msg);
                continue;
            }
        };

        if current.eq_for_commit(&pc.new_value) {
            decide(
                CommitStatus::SkippedEqual,
                "Wert entspricht bereits Ziel".into(),
                "current==new".into(),
            );
            continue;
        }

        if !current.eq_for_commit(&pc.old_value) && !force_external {
            decide(
                CommitStatus::ExternalChange,
                format!("Wert wurde extern geändert: {current}"),
                format!("current={current}"),
            );
            continue;
        }

        if let Err(e) = guard.admit(reg.key, now()) {
            decide(CommitStatus::Error, e.to_string(), e.to_string());
            continue;
        }

        match io.write_one(reg, pc.new_value).await {
            Ok(()) => decide(CommitStatus::Ok, String::new(), String::new()),
            Err(e) => decide(CommitStatus::Error, e.to_string(), e.to_string()),
        }
    }
    (results, audit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(key: &str) -> &'static Register {
        by_key(key).unwrap()
    }

    #[test]
    fn stage_new_change() {
        let s = PendingStore::default();
        s.stage(
            reg("hka_raumsoll_normal"),
            RegValue::Float(21.0),
            RegValue::Float(22.0),
        )
        .unwrap();
        let all = s.list();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].key, "hka_raumsoll_normal");
        assert_eq!(all[0].label, "Raumsoll Heizen Normal HK A");
        assert_eq!(
            (all[0].old_value, all[0].new_value),
            (RegValue::Float(21.0), RegValue::Float(22.0))
        );
    }

    #[test]
    fn stage_overwrites_existing_keeps_order() {
        let s = PendingStore::default();
        s.stage(
            reg("hka_raumsoll_normal"),
            RegValue::Float(21.0),
            RegValue::Float(22.0),
        )
        .unwrap();
        s.stage(
            reg("hka_raumsoll_eco"),
            RegValue::Float(19.0),
            RegValue::Float(18.0),
        )
        .unwrap();
        s.stage(
            reg("hka_raumsoll_normal"),
            RegValue::Float(21.0),
            RegValue::Float(22.5),
        )
        .unwrap();
        let all = s.list();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].key, "hka_raumsoll_normal");
        assert_eq!(all[0].new_value, RegValue::Float(22.5));
    }

    #[test]
    fn stage_new_equals_old_removes_entry() {
        let s = PendingStore::default();
        let r = reg("hka_raumsoll_normal");
        s.stage(r, RegValue::Float(21.0), RegValue::Float(22.0))
            .unwrap();
        s.stage(r, RegValue::Float(21.0), RegValue::Float(21.0))
            .unwrap();
        assert!(s.is_empty());
    }

    #[test]
    fn stage_validates_type_and_range() {
        let s = PendingStore::default();
        let r = reg("hka_raumsoll_normal");
        assert!(
            s.stage(r, RegValue::Float(21.0), RegValue::Uint(22))
                .is_err()
        );
        assert!(
            s.stage(r, RegValue::Float(21.0), RegValue::Float(99.0))
                .is_err()
        );
        assert!(
            s.stage(
                reg("at_aktuell"),
                RegValue::Float(1.0),
                RegValue::Float(2.0)
            )
            .is_err()
        );
        assert!(s.is_empty());
    }

    #[test]
    fn discard_and_discard_all() {
        let s = PendingStore::default();
        s.stage(
            reg("hka_raumsoll_normal"),
            RegValue::Float(21.0),
            RegValue::Float(22.0),
        )
        .unwrap();
        s.stage(
            reg("hka_raumsoll_eco"),
            RegValue::Float(19.0),
            RegValue::Float(18.0),
        )
        .unwrap();
        s.discard("hka_raumsoll_normal");
        assert_eq!(s.list().len(), 1);
        s.discard_all();
        assert!(s.is_empty());
    }

    #[test]
    fn rate_guard_limits_per_register_per_hour() {
        let mut g = RateGuard::new(2);
        g.admit("a", 0).unwrap();
        g.admit("a", 10).unwrap();
        assert!(g.admit("a", 20).is_err());
        g.admit("b", 20).unwrap();
        // eine Stunde nach dem ersten Write ist wieder Platz
        g.admit("a", 3600).unwrap();
    }
}
