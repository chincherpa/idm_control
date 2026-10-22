//! Go/No-Go-Werkzeug: liest alle Register einmal und gibt JSON `{key: wert}` aus.
//! Nur Lesezugriffe.
//!
//!     cargo run --example probe -- [host] [port]

use std::collections::BTreeMap;

use idm_control_lib::config::AppConfig;
use idm_control_lib::modbus::conn::{ConnParams, ModbusConn};
use idm_control_lib::registers::REGISTERS;
use idm_control_lib::value::RegValue;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut cfg = AppConfig::default();
    let mut args = std::env::args().skip(1);
    if let Some(h) = args.next() {
        cfg.host = h;
    }
    if let Some(p) = args.next() {
        cfg.port = p.parse().expect("Port muss eine Zahl sein");
    }

    let mut conn = match ModbusConn::connect(&ConnParams::from(&cfg)).await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let snap = conn.read_all(REGISTERS.iter()).await;

    let mut out = BTreeMap::new();
    for o in &snap.values {
        let v = match (&o.value, &o.error) {
            (Some(RegValue::Float(f)), _) => serde_json::json!((f * 1000.0).round() / 1000.0),
            (Some(RegValue::Uint(u)), _) => serde_json::json!(u),
            (Some(RegValue::Int(i)), _) => serde_json::json!(i),
            (Some(RegValue::Bool(b)), _) => serde_json::json!(b),
            (None, Some(e)) => serde_json::json!({ "error": e }),
            (None, None) => serde_json::Value::Null,
        };
        out.insert(o.key.clone(), v);
    }
    eprintln!(
        "{} Register in {} ms, {} ok",
        snap.values.len(),
        snap.duration_ms,
        snap.ok_count()
    );
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
