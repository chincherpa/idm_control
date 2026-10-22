//! Commit-Zustandsmaschine: Port der sechs Python-Tests plus Retention-Invariante,
//! Rate-Guard, und ein Integrationslauf gegen das Mock-Gerät.

mod common;

use std::collections::{HashMap, VecDeque};

use idm_control_lib::codec::f32_to_words;
use idm_control_lib::error::AppError;
use idm_control_lib::modbus::conn::ConnParams;
use idm_control_lib::modbus::link::{DeviceIo, Link};
use idm_control_lib::pending::{CommitStatus, PendingStore, RateGuard, commit_all};
use idm_control_lib::registers::{Register, by_key};
use idm_control_lib::value::RegValue;

/// Geskriptetes Gerät: Reads aus einer Map (oder Fehler), Writes protokolliert.
#[derive(Default)]
struct FakeIo {
    values: HashMap<&'static str, RegValue>,
    read_errors: HashMap<&'static str, String>,
    write_errors: VecDeque<String>,
    writes: Vec<(&'static str, RegValue)>,
}

impl DeviceIo for FakeIo {
    async fn read_one(&mut self, reg: &'static Register) -> Result<RegValue, AppError> {
        if let Some(e) = self.read_errors.get(reg.key) {
            return Err(AppError::Transport(e.clone()));
        }
        Ok(self.values[reg.key])
    }
    async fn write_one(&mut self, reg: &'static Register, value: RegValue) -> Result<(), AppError> {
        if let Some(e) = self.write_errors.pop_front() {
            return Err(AppError::Transport(e));
        }
        self.writes.push((reg.key, value));
        self.values.insert(reg.key, value);
        Ok(())
    }
}

const NORMAL: &str = "hka_raumsoll_normal";
const ECO: &str = "hka_raumsoll_eco";

fn r(k: &str) -> &'static Register {
    by_key(k).unwrap()
}

fn f(v: f64) -> RegValue {
    RegValue::Float(v)
}

async fn run(io: &mut FakeIo, store: &PendingStore, force: bool) -> Vec<CommitStatus> {
    let mut guard = RateGuard::new(10);
    let (results, audit) = commit_all(io, store, force, &mut guard, || 1_000, |_, _, _| {}).await;
    assert_eq!(
        results.len(),
        audit.len(),
        "jede Entscheidung braucht eine Audit-Zeile"
    );
    results.iter().map(|r| r.status).collect()
}

#[tokio::test]
async fn commit_writes_each_change() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(21.0));
    io.values.insert(ECO, f(19.0));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    store.stage(r(ECO), f(19.0), f(18.0)).unwrap();
    assert_eq!(
        run(&mut io, &store, false).await,
        vec![CommitStatus::Ok, CommitStatus::Ok]
    );
    assert_eq!(io.writes.len(), 2);
    assert!(store.is_empty());
}

#[tokio::test]
async fn commit_skips_when_current_equals_new() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, RegValue::Float(22.0_f32 as f64));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    assert_eq!(
        run(&mut io, &store, false).await,
        vec![CommitStatus::SkippedEqual]
    );
    assert!(io.writes.is_empty());
    assert!(store.is_empty());
}

#[tokio::test]
async fn f32_roundtrip_of_old_value_is_not_external_change() {
    // Bugfix gegenüber Python: 19.6 vom Gerät kommt als 19.600000381… zurück.
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, RegValue::Float(19.6_f32 as f64));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(19.6), f(20.0)).unwrap();
    assert_eq!(run(&mut io, &store, false).await, vec![CommitStatus::Ok]);
}

#[tokio::test]
async fn commit_flags_external_change_without_force() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(23.0));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    let mut guard = RateGuard::new(10);
    let (results, audit) =
        commit_all(&mut io, &store, false, &mut guard, || 1_000, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::ExternalChange);
    assert_eq!(results[0].message, "Wert wurde extern geändert: 23.0");
    assert_eq!(audit[0].message, "current=23.0");
    assert!(io.writes.is_empty());
    assert_eq!(store.list().len(), 1, "Pending bleibt stehen");
}

#[tokio::test]
async fn commit_with_force_overrides_external() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(23.0));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    assert_eq!(run(&mut io, &store, true).await, vec![CommitStatus::Ok]);
    assert_eq!(io.writes, vec![(NORMAL, f(22.0))]);
    assert!(store.is_empty());
}

#[tokio::test]
async fn commit_captures_write_error_and_keeps_pending() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(21.0));
    io.write_errors.push_back("Timeout".into());
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    let mut guard = RateGuard::new(10);
    let (results, _) = commit_all(&mut io, &store, false, &mut guard, || 1_000, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::Error);
    assert!(results[0].message.contains("Timeout"));
    assert_eq!(store.list().len(), 1);
}

#[tokio::test]
async fn reread_error_keeps_pending_and_never_writes() {
    let mut io = FakeIo::default();
    io.read_errors.insert(NORMAL, "weg".into());
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    let mut guard = RateGuard::new(10);
    let (results, _) = commit_all(&mut io, &store, false, &mut guard, || 1_000, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::Error);
    assert!(results[0].message.starts_with("Re-Read fehlgeschlagen: "));
    assert!(io.writes.is_empty());
    assert_eq!(store.list().len(), 1);
}

#[tokio::test]
async fn commit_writes_audit_rows() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(21.0));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    let mut guard = RateGuard::new(10);
    let (_, audit) = commit_all(&mut io, &store, false, &mut guard, || 1_234, |_, _, _| {}).await;
    let a = &audit[0];
    assert_eq!(
        (a.ts, a.reg_key.as_str(), a.addr, a.dtype.as_str()),
        (1_234, NORMAL, 2016, "float")
    );
    assert_eq!(
        (a.old_value.as_str(), a.new_value.as_str()),
        ("21.0", "22.0")
    );
    assert_eq!((a.status.as_str(), a.message.as_str()), ("ok", ""));
}

#[tokio::test]
async fn rate_guard_blocks_excess_writes_and_keeps_pending() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(21.0));
    let store = PendingStore::default();
    let mut guard = RateGuard::new(1);
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    commit_all(&mut io, &store, false, &mut guard, || 0, |_, _, _| {}).await;
    store.stage(r(NORMAL), f(22.0), f(23.0)).unwrap();
    let (results, _) = commit_all(&mut io, &store, false, &mut guard, || 60, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::Error);
    assert_eq!(io.writes.len(), 1);
    assert_eq!(store.list().len(), 1);
}

#[tokio::test]
async fn progress_reports_each_change() {
    let mut io = FakeIo::default();
    io.values.insert(NORMAL, f(21.0));
    io.values.insert(ECO, f(19.0));
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    store.stage(r(ECO), f(19.0), f(18.0)).unwrap();
    let mut seen = Vec::new();
    let mut guard = RateGuard::new(10);
    commit_all(
        &mut io,
        &store,
        false,
        &mut guard,
        || 0,
        |i, n, k| seen.push((i, n, k.to_string())),
    )
    .await;
    assert_eq!(
        seen,
        vec![(0, 2, NORMAL.to_string()), (1, 2, ECO.to_string())]
    );
}

/// Nutzer merkt während des laufenden Writes einen neuen Wert für denselben Key vor.
struct RestagingIo<'a> {
    inner: FakeIo,
    store: &'a PendingStore,
}

impl DeviceIo for RestagingIo<'_> {
    async fn read_one(&mut self, reg: &'static Register) -> Result<RegValue, AppError> {
        self.inner.read_one(reg).await
    }
    async fn write_one(&mut self, reg: &'static Register, value: RegValue) -> Result<(), AppError> {
        self.store.stage(reg, f(21.0), f(25.0)).unwrap();
        self.inner.write_one(reg, value).await
    }
}

#[tokio::test]
async fn value_restaged_during_commit_is_kept() {
    let store = PendingStore::default();
    let mut io = RestagingIo {
        inner: FakeIo::default(),
        store: &store,
    };
    io.inner.values.insert(NORMAL, f(21.0));
    store.stage(r(NORMAL), f(21.0), f(22.0)).unwrap();
    let mut guard = RateGuard::new(10);
    let (results, _) = commit_all(&mut io, &store, false, &mut guard, || 0, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::Ok);
    let left = store.list();
    assert_eq!(left.len(), 1, "neuer Wert darf nicht verworfen werden");
    assert_eq!(left[0].new_value, f(25.0));
}

#[tokio::test]
async fn commit_against_mock_device_writes_low_word_first() {
    let dev = common::MockDevice::default();
    dev.set_holding_words(2016, &f32_to_words(21.0));
    let addr = common::spawn(dev.clone()).await;
    let mut link = Link::new(ConnParams {
        host: addr.ip().to_string(),
        port: addr.port(),
        unit: 1,
        timeout_ms: 1000,
    });
    let store = PendingStore::default();
    store.stage(r(NORMAL), f(21.0), f(19.6)).unwrap();
    let mut guard = RateGuard::new(10);
    let (results, _) = commit_all(&mut link, &store, false, &mut guard, || 0, |_, _, _| {}).await;
    assert_eq!(results[0].status, CommitStatus::Ok, "{:?}", results[0]);
    assert_eq!(dev.holding(2016), Some(0xCCCD));
    assert_eq!(dev.holding(2017), Some(0x419C));
    // genau ein Re-Read (FC03) und ein Write (FC16)
    let fcs: Vec<u8> = dev.log().iter().map(|l| l.fc).collect();
    assert_eq!(fcs, vec![0x03, 0x10]);
}
