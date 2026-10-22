//! Drahtebene: eine tokio-modbus-Verbindung mit Timeout pro Aufruf.
//!
//! Function-Code-Routing identisch zu `src/modbus_client.py`:
//! bool → FC01/05, access=R → FC04, access=RW → FC03, float schreiben → FC16,
//! uint/int schreiben → FC06.

use std::future::Future;
use std::time::{Duration, Instant};

use tokio::time::timeout;
use tokio_modbus::client::{Context, Reader, Writer, tcp};
use tokio_modbus::{ExceptionCode, Slave};

use crate::codec::{f32_to_words, i16_to_word, word_to_i16, words_to_f32};
use crate::config::AppConfig;
use crate::error::AppError;
use crate::modbus::{ReadOutcome, Snapshot};
use crate::registers::{Access, DType, Register};
use crate::value::RegValue;

#[derive(Debug, Clone, PartialEq)]
pub struct ConnParams {
    pub host: String,
    pub port: u16,
    pub unit: u8,
    pub timeout_ms: u64,
}

impl From<&AppConfig> for ConnParams {
    fn from(c: &AppConfig) -> Self {
        Self {
            host: c.host.clone(),
            port: c.port,
            unit: c.unit,
            timeout_ms: c.timeout_ms,
        }
    }
}

pub struct ModbusConn {
    ctx: Context,
    timeout_ms: u64,
    /// Nach einem Transport-/Timeout-Fehler ist der `Context` unbrauchbar
    /// (tokio-modbus heilt nicht von selbst). Der Besitzer muss neu verbinden.
    poisoned: Option<String>,
}

/// Der einzige Ort, an dem das doppelt verschachtelte tokio-modbus-Result
/// (`Result<Result<T, ExceptionCode>, Error>`) plus Timeout ausgepackt wird.
async fn guarded<T>(
    timeout_ms: u64,
    reg: &Register,
    fut: impl Future<Output = tokio_modbus::Result<T>>,
) -> Result<T, AppError> {
    match timeout(Duration::from_millis(timeout_ms), fut).await {
        Err(_) => Err(AppError::Timeout(timeout_ms)),
        Ok(Err(e)) => Err(AppError::Transport(e.to_string())),
        Ok(Ok(Err(code))) => Err(exception(reg, code)),
        Ok(Ok(Ok(v))) => Ok(v),
    }
}

fn exception(reg: &Register, code: ExceptionCode) -> AppError {
    AppError::Exception {
        key: reg.key.to_string(),
        addr: reg.addr,
        code: format!("{code:?}"),
    }
}

fn short(reg: &Register, want: u16, got: usize) -> AppError {
    AppError::Transport(format!(
        "{}@{}: {want} Register erwartet, {got} erhalten",
        reg.key, reg.addr
    ))
}

/// Prüfungen vor jedem Write — ohne Gerät, entspricht dem Kopf von
/// `ModbusClient.write()`.
pub fn validate_write(reg: &Register, value: &RegValue) -> Result<(), AppError> {
    if reg.access != Access::RW {
        return Err(AppError::NotWritable(reg.key.to_string()));
    }
    if value.dtype() != reg.dtype {
        return Err(AppError::TypeMismatch {
            key: reg.key.to_string(),
            expected: reg.dtype.as_str().into(),
            got: value.dtype().as_str().into(),
        });
    }
    if reg.dtype != DType::Bool {
        let v = value.as_f64();
        if let Some(min) = reg.min
            && v < min
        {
            return Err(AppError::OutOfRange {
                key: reg.key.into(),
                value: value.to_string(),
                bound: format!("unter min ({min})"),
            });
        }
        if let Some(max) = reg.max
            && v > max
        {
            return Err(AppError::OutOfRange {
                key: reg.key.into(),
                value: value.to_string(),
                bound: format!("über max ({max})"),
            });
        }
    }
    Ok(())
}

impl ModbusConn {
    pub async fn connect(p: &ConnParams) -> Result<Self, AppError> {
        let fail = |reason: String| AppError::Connect {
            host: p.host.clone(),
            port: p.port,
            reason,
        };
        let work = async {
            let addr = tokio::net::lookup_host((p.host.as_str(), p.port))
                .await
                .map_err(|e| fail(e.to_string()))?
                .next()
                .ok_or_else(|| fail("Host nicht auflösbar".into()))?;
            tcp::connect_slave(addr, Slave(p.unit))
                .await
                .map_err(|e| fail(e.to_string()))
        };
        let ctx = timeout(Duration::from_millis(p.timeout_ms), work)
            .await
            .map_err(|_| fail(AppError::Timeout(p.timeout_ms).to_string()))??;
        Ok(Self {
            ctx,
            timeout_ms: p.timeout_ms,
            poisoned: None,
        })
    }

    pub fn is_poisoned(&self) -> bool {
        self.poisoned.is_some()
    }

    fn note<T>(&mut self, r: &Result<T, AppError>) {
        if let Err(e) = r
            && e.poisons_connection()
        {
            self.poisoned = Some(e.to_string());
        }
    }

    fn check_poison(&self) -> Result<(), AppError> {
        match &self.poisoned {
            Some(msg) => Err(AppError::Transport(format!(
                "Verbindung unbrauchbar ({msg})"
            ))),
            None => Ok(()),
        }
    }

    pub async fn read(&mut self, reg: &Register) -> Result<RegValue, AppError> {
        self.check_poison()?;
        let r = self.read_inner(reg).await;
        self.note(&r);
        r
    }

    async fn read_inner(&mut self, reg: &Register) -> Result<RegValue, AppError> {
        let t = self.timeout_ms;
        if reg.dtype == DType::Bool {
            let bits = guarded(t, reg, self.ctx.read_coils(reg.addr, 1)).await?;
            let b = *bits.first().ok_or_else(|| short(reg, 1, 0))?;
            return Ok(RegValue::Bool(b));
        }
        let cnt = reg.dtype.word_count();
        let words = match reg.access {
            Access::R => guarded(t, reg, self.ctx.read_input_registers(reg.addr, cnt)).await?,
            Access::RW => guarded(t, reg, self.ctx.read_holding_registers(reg.addr, cnt)).await?,
        };
        if words.len() < cnt as usize {
            return Err(short(reg, cnt, words.len()));
        }
        Ok(match reg.dtype {
            DType::Float => RegValue::Float(words_to_f32(words[0], words[1]) as f64),
            DType::Uint => RegValue::Uint(words[0]),
            DType::Int => RegValue::Int(word_to_i16(words[0])),
            DType::Bool => unreachable!("oben behandelt"),
        })
    }

    /// Liest alle Register nacheinander. Fehler sind pro Register; sobald die
    /// Verbindung vergiftet ist, werden die restlichen ohne Roundtrip als
    /// fehlgeschlagen markiert.
    pub async fn read_all<'a>(&mut self, regs: impl IntoIterator<Item = &'a Register>) -> Snapshot {
        let ts = chrono::Utc::now().timestamp();
        let t0 = Instant::now();
        let mut values = Vec::new();
        for reg in regs {
            values.push(match self.read(reg).await {
                Ok(v) => ReadOutcome {
                    key: reg.key.into(),
                    value: Some(v),
                    error: None,
                },
                Err(e) => ReadOutcome {
                    key: reg.key.into(),
                    value: None,
                    error: Some(e.to_string()),
                },
            });
        }
        Snapshot {
            ts,
            duration_ms: t0.elapsed().as_millis() as u64,
            values,
        }
    }

    pub async fn write(&mut self, reg: &Register, value: RegValue) -> Result<(), AppError> {
        validate_write(reg, &value)?;
        self.check_poison()?;
        let t = self.timeout_ms;
        let r = match value {
            RegValue::Float(v) => {
                let words = f32_to_words(v as f32);
                guarded(t, reg, self.ctx.write_multiple_registers(reg.addr, &words)).await
            }
            RegValue::Uint(v) => guarded(t, reg, self.ctx.write_single_register(reg.addr, v)).await,
            RegValue::Int(v) => {
                guarded(
                    t,
                    reg,
                    self.ctx.write_single_register(reg.addr, i16_to_word(v)),
                )
                .await
            }
            RegValue::Bool(v) => guarded(t, reg, self.ctx.write_single_coil(reg.addr, v)).await,
        };
        self.note(&r);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registers::by_key;

    #[test]
    fn write_below_min() {
        let err = validate_write(
            by_key("hka_raumsoll_normal").unwrap(),
            &RegValue::Float(14.0),
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "hka_raumsoll_normal: Wert 14.0 unter min (15)"
        );
    }

    #[test]
    fn write_above_max() {
        let err = validate_write(
            by_key("hka_raumsoll_normal").unwrap(),
            &RegValue::Float(31.0),
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "hka_raumsoll_normal: Wert 31.0 über max (30)"
        );
    }

    #[test]
    fn write_readonly() {
        let err = validate_write(by_key("at_aktuell").unwrap(), &RegValue::Float(1.0)).unwrap_err();
        assert!(matches!(err, AppError::NotWritable(_)));
    }

    #[test]
    fn write_type_mismatch() {
        let err = validate_write(by_key("system_betriebsart").unwrap(), &RegValue::Float(1.0))
            .unwrap_err();
        assert!(matches!(err, AppError::TypeMismatch { .. }));
    }

    #[test]
    fn bool_has_no_range_check() {
        validate_write(by_key("coil_vorrangladung").unwrap(), &RegValue::Bool(true)).unwrap();
    }

    #[test]
    fn boundaries_inclusive() {
        let r = by_key("bivalenzpunkt_1").unwrap();
        validate_write(r, &RegValue::Int(-20)).unwrap();
        validate_write(r, &RegValue::Int(20)).unwrap();
    }
}
