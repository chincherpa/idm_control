use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::registers::DType;

/// Float-Toleranz für Commit-Vergleiche. Weder ein f32-Roundtrip (19.6 → 19.600000381…)
/// noch das Rauschen des Navigators (19.0 wird als 19.000019… gelesen) darf als
/// Abweichung gelten. Beschreibbare Floats sind Sollwerte mit Auflösung ≥ 0.01.
pub const FLOAT_EPS: f64 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "v", rename_all = "lowercase")]
#[ts(export)]
pub enum RegValue {
    Float(f64),
    Uint(u16),
    Int(i16),
    Bool(bool),
}

impl RegValue {
    pub fn dtype(&self) -> DType {
        match self {
            RegValue::Float(_) => DType::Float,
            RegValue::Uint(_) => DType::Uint,
            RegValue::Int(_) => DType::Int,
            RegValue::Bool(_) => DType::Bool,
        }
    }

    /// Vergleich für die Commit-Maschine: Float mit Toleranz (f32-Präzision),
    /// alles andere exakt. Unterschiedliche Varianten sind nie gleich.
    pub fn eq_for_commit(&self, other: &RegValue) -> bool {
        match (self, other) {
            (RegValue::Float(a), RegValue::Float(b)) => {
                // f32 hat ~7 signifikante Stellen; relative Toleranz für große Werte.
                let tol = FLOAT_EPS.max(a.abs().max(b.abs()) * f32::EPSILON as f64);
                (a - b).abs() <= tol
            }
            _ => self == other,
        }
    }

    /// Numerische Darstellung für die `sample`-Tabelle (bool → 0.0/1.0).
    pub fn as_f64(&self) -> f64 {
        match *self {
            RegValue::Float(v) => v,
            RegValue::Uint(v) => v as f64,
            RegValue::Int(v) => v as f64,
            RegValue::Bool(v) => {
                if v {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// Umkehrung von [`as_f64`] anhand des Register-dtype. `None`, wenn der Wert
    /// nicht in den Zieltyp passt.
    pub fn from_f64(dtype: DType, v: f64) -> Option<RegValue> {
        if !v.is_finite() {
            return None;
        }
        match dtype {
            DType::Float => Some(RegValue::Float(v)),
            DType::Uint if v.fract() == 0.0 && (0.0..=u16::MAX as f64).contains(&v) => {
                Some(RegValue::Uint(v as u16))
            }
            DType::Int if v.fract() == 0.0 && (i16::MIN as f64..=i16::MAX as f64).contains(&v) => {
                Some(RegValue::Int(v as i16))
            }
            DType::Bool if v == 0.0 || v == 1.0 => Some(RegValue::Bool(v == 1.0)),
            _ => None,
        }
    }
}

/// Textform wie Pythons `str(value)` — für Meldungen und Audit-Spalten.
impl fmt::Display for RegValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegValue::Float(v) if v.fract() == 0.0 && v.abs() < 1e16 => write!(f, "{v:.1}"),
            RegValue::Float(v) => write!(f, "{v}"),
            RegValue::Uint(v) => write!(f, "{v}"),
            RegValue::Int(v) => write!(f, "{v}"),
            RegValue::Bool(true) => f.write_str("True"),
            RegValue::Bool(false) => f.write_str("False"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_is_tagged() {
        let j = serde_json::to_string(&RegValue::Uint(19)).unwrap();
        assert_eq!(j, r#"{"kind":"uint","v":19}"#);
        let back: RegValue = serde_json::from_str(r#"{"kind":"bool","v":true}"#).unwrap();
        assert_eq!(back, RegValue::Bool(true));
    }

    #[test]
    fn float_f32_roundtrip_counts_as_equal() {
        let device = 19.6_f32 as f64; // 19.600000381469727
        assert!(RegValue::Float(device).eq_for_commit(&RegValue::Float(19.6)));
        assert!(!RegValue::Float(19.6).eq_for_commit(&RegValue::Float(19.7)));
    }

    #[test]
    fn real_device_noise_counts_as_equal() {
        // Echter Navigator-Wert für hka_raumsoll_eco = 19.0 (gelesen 2026-10-22)
        assert!(RegValue::Float(19.000019073486328).eq_for_commit(&RegValue::Float(19.0)));
        // Kleinste echte Änderung (Heizkurve-Schritt 0.01) bleibt unterscheidbar
        assert!(!RegValue::Float(0.55).eq_for_commit(&RegValue::Float(0.56)));
    }

    #[test]
    fn large_float_roundtrip_counts_as_equal() {
        let device = 38082.88_f32 as f64;
        assert!(RegValue::Float(device).eq_for_commit(&RegValue::Float(38082.88)));
    }

    #[test]
    fn different_variants_never_equal() {
        assert!(!RegValue::Float(1.0).eq_for_commit(&RegValue::Uint(1)));
        assert!(!RegValue::Uint(1).eq_for_commit(&RegValue::Bool(true)));
    }

    #[test]
    fn display_matches_python_str() {
        assert_eq!(
            RegValue::Float(19.6_f32 as f64).to_string(),
            "19.600000381469727"
        );
        assert_eq!(RegValue::Float(20.0).to_string(), "20.0");
        assert_eq!(RegValue::Int(-10).to_string(), "-10");
        assert_eq!(RegValue::Bool(true).to_string(), "True");
    }

    #[test]
    fn f64_roundtrip_respects_dtype() {
        assert_eq!(
            RegValue::from_f64(DType::Int, -10.0),
            Some(RegValue::Int(-10))
        );
        assert_eq!(
            RegValue::from_f64(DType::Bool, 1.0),
            Some(RegValue::Bool(true))
        );
        assert_eq!(RegValue::from_f64(DType::Uint, 1.5), None);
        assert_eq!(RegValue::from_f64(DType::Uint, -1.0), None);
        assert_eq!(RegValue::Bool(true).as_f64(), 1.0);
    }
}
