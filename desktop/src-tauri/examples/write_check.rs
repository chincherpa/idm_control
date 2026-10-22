//! Einzelner, kontrollierter Schreibtest über die echte Commit-Maschine
//! (stage → re-read → vergleichen → höchstens ein Write → Audit).
//!
//!     cargo run --example write_check -- <key> <erwarteter_ist_wert> <neuer_wert> [db-pfad]
//!
//! Bricht ab, ohne zu schreiben, wenn das Gerät nicht den erwarteten Ist-Wert hat.
//! Mit `db-pfad` wird die Audit-Zeile in diese SQLite-DB geschrieben.

use idm_control_lib::config::AppConfig;
use idm_control_lib::db::{Db, audit};
use idm_control_lib::modbus::conn::ConnParams;
use idm_control_lib::modbus::link::{DeviceIo, Link};
use idm_control_lib::pending::{PendingStore, RateGuard, commit_all};
use idm_control_lib::registers::{DType, by_key};
use idm_control_lib::value::RegValue;

fn parse(dtype: DType, s: &str) -> RegValue {
    let v: f64 = s.parse().expect("Zahl erwartet");
    RegValue::from_f64(dtype, v).expect("Wert passt nicht zum dtype")
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [key, expected, new, rest @ ..] = args.as_slice() else {
        eprintln!("Aufruf: write_check <key> <ist> <neu> [db]");
        std::process::exit(2);
    };
    let reg = by_key(key).expect("Register unbekannt");
    let expected = parse(reg.dtype, expected);
    let new = parse(reg.dtype, new);

    let mut link = Link::new(ConnParams::from(&AppConfig::default()));
    let current = link.read_one(reg).await.expect("Lesen fehlgeschlagen");
    println!("Ist vor Commit: {current}");
    if !current.eq_for_commit(&expected) {
        eprintln!("Abbruch: erwartet {expected}, Gerät hat {current} — nichts geschrieben");
        std::process::exit(1);
    }

    let store = PendingStore::default();
    store.stage(reg, current, new).expect("Stage abgelehnt");
    let mut guard = RateGuard::new(1);
    let (results, rows) = commit_all(
        &mut link,
        &store,
        false,
        &mut guard,
        || chrono::Utc::now().timestamp(),
        |i, n, k| println!("commit {}/{n}: {k}", i + 1),
    )
    .await;
    for r in &results {
        println!("Ergebnis: {:?} {} → {} {}", r.status, r.old_value, r.new_value, r.message);
    }
    println!("Ist nach Commit: {}", link.read_one(reg).await.expect("Lesen fehlgeschlagen"));
    println!("Pending übrig: {}", store.list().len());

    if let Some(path) = rest.first() {
        let mut db = Db::open(path.as_ref()).expect("DB");
        audit::insert(&mut db, &rows).expect("Audit");
        println!("Audit geschrieben: {:?}", rows);
    }
}
