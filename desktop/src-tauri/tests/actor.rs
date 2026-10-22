//! Actor, Link-Selbstheilung und Poller gegen das Mock-Gerät.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::MockDevice;
use idm_control_lib::codec::f32_to_words;
use idm_control_lib::db::Db;
use idm_control_lib::events::{AppEvent, ConnState, collecting_sink};
use idm_control_lib::modbus::actor::ModbusHandle;
use idm_control_lib::modbus::conn::ConnParams;
use idm_control_lib::poller::{Poller, Recorder};
use idm_control_lib::registers::REGISTERS;
use idm_control_lib::value::RegValue;

fn params(addr: std::net::SocketAddr, timeout_ms: u64) -> ConnParams {
    ConnParams {
        host: addr.ip().to_string(),
        port: addr.port(),
        unit: 1,
        timeout_ms,
    }
}

fn states(ev: &Arc<Mutex<Vec<AppEvent>>>) -> Vec<ConnState> {
    ev.lock()
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            AppEvent::ConnStatus(s) => Some(s.state),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn read_all_through_actor() {
    let dev = MockDevice::default();
    dev.populate_all();
    dev.set_input_words(1000, &f32_to_words(9.5));
    let addr = common::spawn(dev.clone()).await;
    let (sink, ev) = collecting_sink();
    let h = ModbusHandle::spawn(params(addr, 1000), sink);
    let snap = h.read_all().await.unwrap();
    assert_eq!(snap.values.len(), REGISTERS.len());
    assert_eq!(
        snap.get("at_aktuell").unwrap().value,
        Some(RegValue::Float(9.5))
    );
    assert_eq!(states(&ev), vec![ConnState::Connected]);
    // zweiter Abruf: kein weiteres Status-Event (nur Übergänge)
    h.read_all().await.unwrap();
    assert_eq!(states(&ev).len(), 1);
}

#[tokio::test]
async fn poisoned_connection_heals_on_next_job() {
    let dev = MockDevice::default();
    dev.populate_all();
    let addr = common::spawn(dev.clone()).await;
    let (sink, ev) = collecting_sink();
    let h = ModbusHandle::spawn(params(addr, 200), sink);

    h.read_all().await.unwrap();
    dev.set_hang(true); // "Kabel ziehen"
    let snap = h.read_all().await.unwrap();
    assert_eq!(snap.ok_count(), 0);
    assert_eq!(h.status().state, ConnState::Error);

    dev.set_hang(false); // "Kabel stecken"
    let snap = h.read_all().await.unwrap();
    assert_eq!(snap.ok_count(), REGISTERS.len());
    assert_eq!(
        states(&ev),
        vec![ConnState::Connected, ConnState::Error, ConnState::Connected]
    );
}

#[tokio::test]
async fn reconfigure_switches_device() {
    let closed = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap()
    };
    let dev = MockDevice::default();
    dev.populate_all();
    let addr = common::spawn(dev).await;
    let (sink, ev) = collecting_sink();
    let h = ModbusHandle::spawn(params(closed, 300), sink);

    let snap = h.read_all().await.unwrap();
    assert!(snap.values.iter().all(|o| o.error.is_some()));
    h.reconfigure(params(addr, 1000)).await.unwrap();
    let snap = h.read_all().await.unwrap();
    assert_eq!(snap.ok_count(), REGISTERS.len());
    assert_eq!(
        states(&ev),
        vec![ConnState::Error, ConnState::Unknown, ConnState::Connected]
    );
}

#[tokio::test]
async fn poller_records_into_db_and_emits() {
    let dev = MockDevice::default();
    dev.populate_all();
    let addr = common::spawn(dev).await;
    let (sink, ev) = collecting_sink();
    let h = ModbusHandle::spawn(params(addr, 1000), sink.clone());
    let db = Arc::new(Mutex::new(Db::open_in_memory().unwrap()));
    let rec = Arc::new(Recorder::new(db.clone(), sink));

    let p = Poller::start(h, rec.clone(), 1);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    p.stop().await;

    let runs: i64 = db
        .lock()
        .unwrap()
        .conn
        .query_row("SELECT COUNT(*) FROM poll_run", [], |r| r.get(0))
        .unwrap();
    assert!(runs >= 1, "runs={runs}");
    let samples: i64 = db
        .lock()
        .unwrap()
        .conn
        .query_row("SELECT COUNT(*) FROM sample", [], |r| r.get(0))
        .unwrap();
    assert_eq!(samples as usize % REGISTERS.len(), 0);
    assert!(rec.latest().is_some());
    assert!(
        ev.lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, AppEvent::LiveUpdate(_)))
    );
}

#[tokio::test]
async fn failed_snapshot_not_cached_or_emitted() {
    let (sink, ev) = collecting_sink();
    let db = Arc::new(Mutex::new(Db::open_in_memory().unwrap()));
    let rec = Recorder::new(db.clone(), sink);
    let snap = idm_control_lib::modbus::Snapshot {
        ts: 1,
        duration_ms: 0,
        values: vec![idm_control_lib::modbus::ReadOutcome {
            key: "at_aktuell".into(),
            value: None,
            error: Some("x".into()),
        }],
    };
    rec.record(snap).await.unwrap();
    assert!(rec.latest().is_none());
    assert!(ev.lock().unwrap().is_empty());
    let runs: i64 = db
        .lock()
        .unwrap()
        .conn
        .query_row("SELECT COUNT(*) FROM poll_run", [], |r| r.get(0))
        .unwrap();
    assert_eq!(runs, 1);
}
