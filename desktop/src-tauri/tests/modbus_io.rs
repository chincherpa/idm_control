//! Port von tests/test_modbus_client.py gegen ein echtes Modbus-TCP-Mock-Gerät.

mod common;

use std::time::{Duration, Instant};

use common::MockDevice;
use idm_control_lib::codec::{f32_to_words, i16_to_word};
use idm_control_lib::error::AppError;
use idm_control_lib::modbus::conn::{ConnParams, ModbusConn};
use idm_control_lib::registers::{REGISTERS, by_key};
use idm_control_lib::value::RegValue;

const FC_READ_COILS: u8 = 0x01;
const FC_READ_HOLDING: u8 = 0x03;
const FC_READ_INPUT: u8 = 0x04;
const FC_WRITE_COIL: u8 = 0x05;
const FC_WRITE_SINGLE: u8 = 0x06;
const FC_WRITE_MULTI: u8 = 0x10;

fn params(addr: std::net::SocketAddr) -> ConnParams {
    ConnParams {
        host: addr.ip().to_string(),
        port: addr.port(),
        unit: 1,
        timeout_ms: 1000,
    }
}

async fn setup() -> (MockDevice, ModbusConn) {
    let dev = MockDevice::default();
    let addr = common::spawn(dev.clone()).await;
    let conn = ModbusConn::connect(&params(addr)).await.unwrap();
    (dev, conn)
}

#[tokio::test]
async fn read_float_uses_fc04_for_readonly() {
    let (dev, mut c) = setup().await;
    dev.set_input_words(1000, &f32_to_words(12.5));
    let v = c.read(by_key("at_aktuell").unwrap()).await.unwrap();
    assert_eq!(v, RegValue::Float(12.5));
    let log = dev.log();
    assert_eq!(
        (log[0].fc, log[0].addr, log[0].unit),
        (FC_READ_INPUT, 1000, 1)
    );
}

#[tokio::test]
async fn read_float_low_word_first_from_raw_words() {
    let (dev, mut c) = setup().await;
    // 19.6f32 = 0x419CCCCD; Gerät liefert [lo, hi]
    dev.set_holding_words(2016, &[0xCCCD, 0x419C]);
    let v = c
        .read(by_key("hka_raumsoll_normal").unwrap())
        .await
        .unwrap();
    assert_eq!(v, RegValue::Float(19.6_f32 as f64));
    assert_eq!(dev.log()[0].fc, FC_READ_HOLDING);
}

#[tokio::test]
async fn read_uint() {
    let (dev, mut c) = setup().await;
    dev.set_holding_words(2000, &[1]);
    let v = c.read(by_key("system_betriebsart").unwrap()).await.unwrap();
    assert_eq!(v, RegValue::Uint(1));
    assert_eq!(dev.log()[0].fc, FC_READ_HOLDING);
}

#[tokio::test]
async fn read_int_negative() {
    let (dev, mut c) = setup().await;
    dev.set_holding_words(2146, &[0xFFF6]);
    let v = c.read(by_key("bivalenzpunkt_1").unwrap()).await.unwrap();
    assert_eq!(v, RegValue::Int(-10));
}

#[tokio::test]
async fn read_coil() {
    let (dev, mut c) = setup().await;
    dev.set_coil(3000, true);
    let v = c
        .read(by_key("coil_stoerung_quittieren").unwrap())
        .await
        .unwrap();
    assert_eq!(v, RegValue::Bool(true));
    assert_eq!(dev.log()[0].fc, FC_READ_COILS);
}

#[tokio::test]
async fn read_error_illegal_address_is_nonfatal() {
    let (dev, mut c) = setup().await;
    // sg_status (1523) ist im Mock nicht belegt → IllegalDataAddress
    let err = c.read(by_key("sg_status").unwrap()).await.unwrap_err();
    assert!(matches!(err, AppError::Exception { .. }), "{err:?}");
    assert!(!err.poisons_connection());
    // Verbindung bleibt nutzbar
    dev.set_input_words(1000, &f32_to_words(1.0));
    assert!(c.read(by_key("at_aktuell").unwrap()).await.is_ok());
}

#[tokio::test]
async fn read_all_reports_per_register_outcomes() {
    let (dev, mut c) = setup().await;
    dev.set_input_words(1000, &f32_to_words(9.394));
    dev.set_holding_words(2000, &[1]);
    let regs: Vec<_> = ["at_aktuell", "sg_status", "system_betriebsart"]
        .iter()
        .map(|k| by_key(k).unwrap())
        .collect();
    let snap = c.read_all(regs.iter().copied()).await;
    assert_eq!(snap.values.len(), 3);
    assert_eq!(
        snap.values[0].value,
        Some(RegValue::Float(9.394_f32 as f64))
    );
    assert!(snap.values[1].value.is_none() && snap.values[1].error.is_some());
    assert_eq!(snap.values[2].value, Some(RegValue::Uint(1)));
    assert!(!c.is_poisoned());
}

#[tokio::test]
async fn read_all_full_table_against_populated_device() {
    let (dev, mut c) = setup().await;
    for r in REGISTERS {
        match (r.dtype, r.access) {
            (idm_control_lib::registers::DType::Bool, _) => dev.set_coil(r.addr, false),
            (_, idm_control_lib::registers::Access::R) => {
                dev.set_input_words(r.addr, &vec![0; r.dtype.word_count() as usize])
            }
            _ => dev.set_holding_words(r.addr, &vec![0; r.dtype.word_count() as usize]),
        }
    }
    let snap = c.read_all(REGISTERS.iter()).await;
    assert!(snap.values.iter().all(|o| o.error.is_none()));
    assert_eq!(dev.log().len(), REGISTERS.len());
}

#[tokio::test]
async fn connect_failure() {
    // Port eines eben geschlossenen Listeners → Connection refused
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    let err = ModbusConn::connect(&params(addr)).await.err().unwrap();
    assert!(matches!(err, AppError::Connect { .. }), "{err:?}");
}

#[tokio::test]
async fn request_timeout_fires() {
    let addr = common::spawn_black_hole().await;
    let mut p = params(addr);
    p.timeout_ms = 300;
    let mut c = ModbusConn::connect(&p).await.unwrap();
    let t0 = Instant::now();
    let err = c.read(by_key("at_aktuell").unwrap()).await.unwrap_err();
    assert!(matches!(err, AppError::Timeout(300)), "{err:?}");
    assert!(t0.elapsed() < Duration::from_millis(1500));
    assert!(c.is_poisoned());
}

#[tokio::test]
async fn poisoned_connection_short_circuits_read_all() {
    let addr = common::spawn_black_hole().await;
    let mut p = params(addr);
    p.timeout_ms = 200;
    let mut c = ModbusConn::connect(&p).await.unwrap();
    let t0 = Instant::now();
    let snap = c.read_all(REGISTERS.iter().take(5)).await;
    assert!(snap.values.iter().all(|o| o.error.is_some()));
    // nur der erste Read darf auf den Timeout warten
    assert!(
        t0.elapsed() < Duration::from_millis(800),
        "{:?}",
        t0.elapsed()
    );
}

#[tokio::test]
async fn write_float_sends_low_word_first() {
    let (dev, mut c) = setup().await;
    dev.set_holding_words(2016, &[0, 0]);
    c.write(
        by_key("hka_raumsoll_normal").unwrap(),
        RegValue::Float(19.6),
    )
    .await
    .unwrap();
    let log = dev.log();
    assert_eq!(log[0].fc, FC_WRITE_MULTI);
    assert_eq!(log[0].words, vec![0xCCCD, 0x419C]);
}

#[tokio::test]
async fn write_uint() {
    let (dev, mut c) = setup().await;
    dev.set_holding_words(2000, &[0]);
    c.write(by_key("system_betriebsart").unwrap(), RegValue::Uint(2))
        .await
        .unwrap();
    assert_eq!(dev.log()[0].fc, FC_WRITE_SINGLE);
    assert_eq!(dev.holding(2000), Some(2));
}

#[tokio::test]
async fn write_int_negative() {
    let (dev, mut c) = setup().await;
    dev.set_holding_words(2146, &[0]);
    c.write(by_key("bivalenzpunkt_1").unwrap(), RegValue::Int(-5))
        .await
        .unwrap();
    assert_eq!(dev.holding(2146), Some(i16_to_word(-5)));
}

#[tokio::test]
async fn write_coil() {
    let (dev, mut c) = setup().await;
    dev.set_coil(3000, false);
    c.write(
        by_key("coil_stoerung_quittieren").unwrap(),
        RegValue::Bool(true),
    )
    .await
    .unwrap();
    assert_eq!(dev.log()[0].fc, FC_WRITE_COIL);
    assert_eq!(dev.coil(3000), Some(true));
}

#[tokio::test]
async fn write_error() {
    let (_dev, mut c) = setup().await;
    // 2000 nicht belegt → IllegalDataAddress
    let err = c
        .write(by_key("system_betriebsart").unwrap(), RegValue::Uint(1))
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::Exception { .. }), "{err:?}");
}

#[tokio::test]
async fn invalid_write_never_reaches_device() {
    let (dev, mut c) = setup().await;
    let err = c
        .write(
            by_key("hka_raumsoll_normal").unwrap(),
            RegValue::Float(14.0),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::OutOfRange { .. }));
    assert!(dev.log().is_empty());
}

#[tokio::test]
async fn probe_reads_outdoor_temperature_on_own_socket() {
    let dev = MockDevice::default();
    dev.set_input_words(1000, &f32_to_words(4.5));
    let addr = common::spawn(dev).await;
    let r = idm_control_lib::modbus::probe::probe(&params(addr))
        .await
        .unwrap();
    assert_eq!(r.value, RegValue::Float(4.5));
}

#[tokio::test]
async fn probe_reports_unreachable_host() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    let err = idm_control_lib::modbus::probe::probe(&params(addr))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "connect");
}
