//! Registertabelle — wortgetreuer Port von `src/registers.py`.
//!
//! Adressen entsprechen dem offiziellen PDF `pdf/Modbus TCP_Navigator 1.7_DE.pdf`
//! (Nav 1.7) und sind gegen das Gerät verifiziert. `frischwasser_zapf` (1014) ist neu.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DType {
    Float,
    Uint,
    Int,
    Bool,
}

impl DType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DType::Float => "float",
            DType::Uint => "uint",
            DType::Int => "int",
            DType::Bool => "bool",
        }
    }

    /// Anzahl 16-Bit-Register, die ein Wert belegt.
    pub fn word_count(&self) -> u16 {
        if *self == DType::Float { 2 } else { 1 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub enum Access {
    R,
    RW,
}

pub type EnumOptions = &'static [(u16, &'static str)];

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Register {
    pub key: &'static str,
    pub addr: u16,
    pub dtype: DType,
    pub access: Access,
    pub label: &'static str,
    pub group: &'static str,
    pub unit: Option<&'static str>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    #[ts(type = "Array<[number, string]> | null")]
    pub options: Option<EnumOptions>,
}

const BETRIEBSART_SYSTEM: EnumOptions = &[
    (0, "AUS"),
    (1, "Automatik"),
    (2, "Nur Warmwasser"),
    (3, "Einmalige Brauchwasserladung"),
];

const BETRIEBSART_HK: EnumOptions = &[
    (0, "AUS"),
    (1, "Zeitprogramm"),
    (2, "Normal"),
    (3, "ECO"),
    (4, "Manuell Heizen"),
];

const WP_MODUS: EnumOptions = &[
    (0, "Aus"),
    (1, "Heizen"),
    (2, "Kühlen"),
    (4, "Vorrang"),
    (8, "Abtauen"),
];

const SOLAR_MODUS: EnumOptions = &[
    (0, "Automatik"),
    (1, "TW-Erwärmer"),
    (2, "Wärmespeicher"),
    (3, "TW-Erwärmer + Wärmespeicher"),
    (4, "Wärmequelle/Pool"),
];

const fn r(
    key: &'static str,
    addr: u16,
    dtype: DType,
    label: &'static str,
    group: &'static str,
    unit: Option<&'static str>,
) -> Register {
    Register {
        key,
        addr,
        dtype,
        access: Access::R,
        label,
        group,
        unit,
        min: None,
        max: None,
        options: None,
    }
}

#[allow(clippy::too_many_arguments)]
const fn rw(
    key: &'static str,
    addr: u16,
    dtype: DType,
    label: &'static str,
    group: &'static str,
    unit: Option<&'static str>,
    min: Option<f64>,
    max: Option<f64>,
) -> Register {
    Register {
        key,
        addr,
        dtype,
        access: Access::RW,
        label,
        group,
        unit,
        min,
        max,
        options: None,
    }
}

const fn with_options(mut reg: Register, options: EnumOptions) -> Register {
    reg.options = Some(options);
    reg
}

use DType::{Bool, Float, Int, Uint};

const C: Option<&str> = Some("°C");

pub static REGISTERS: &[Register] = &[
    // ---------------------------------------------------------- Read-only (Live)
    // Außen & System
    r(
        "at_aktuell",
        1000,
        Float,
        "Außentemperatur",
        "Außen & System",
        C,
    ),
    r(
        "at_gemittelt",
        1060,
        Float,
        "Gemittelte Außentemperatur",
        "Außen & System",
        C,
    ),
    r("sg_status", 1523, Uint, "Smart-Grid-Status", "PV/SG", None),
    // Speicher / Rücklauf (1008 ist laut PDF "WP-Rücklauf / Wärmespeicher")
    r(
        "puffer",
        1008,
        Float,
        "WP-Rücklauf / Wärmespeicher",
        "Speicher",
        C,
    ),
    r("ww_oben", 1012, Float, "Trinkwassererwärmer", "Speicher", C),
    r(
        "frischwasser_zapf",
        1014,
        Float,
        "Frischwasserzapftemperatur",
        "Speicher",
        C,
    ),
    // Wärmepumpe
    r("vl_wp", 1002, Float, "Wärmepumpen-Vorlauf", "Wärmepumpe", C),
    r(
        "luft_ansaug",
        1048,
        Float,
        "Luftansaugtemperatur",
        "Wärmepumpe",
        C,
    ),
    r(
        "luft_wt",
        1050,
        Float,
        "Luftwärmetauschertemperatur",
        "Wärmepumpe",
        C,
    ),
    r(
        "heissgas",
        1044,
        Float,
        "Heißgastemperatur",
        "Wärmepumpe",
        C,
    ),
    with_options(
        r(
            "wp_modus",
            1501,
            Uint,
            "WP-Betriebsart (aktiv)",
            "Wärmepumpe",
            None,
        ),
        WP_MODUS,
    ),
    r(
        "stoerung",
        1500,
        Uint,
        "Aktuelle Störungsnummer",
        "Wärmepumpe",
        None,
    ),
    r(
        "verdichter",
        1509,
        Uint,
        "Status Verdichter 1 (0=Aus, 1=Ein)",
        "Wärmepumpe",
        None,
    ),
    // Heizkreis A
    r("hka_vl", 1016, Float, "HKA Vorlauf (Ist)", "Heizkreis A", C),
    r(
        "hka_raum",
        1030,
        Float,
        "HKA Raumtemperatur",
        "Heizkreis A",
        C,
    ),
    r("hka_status", 1502, Uint, "HKA Status", "Heizkreis A", None),
    // Energie
    r(
        "leistung",
        1072,
        Float,
        "Momentanleistung",
        "Energie",
        Some("kW"),
    ),
    r(
        "energie_heizen",
        1078,
        Float,
        "Wärmemenge Heizen gesamt",
        "Energie",
        Some("kWh"),
    ),
    r(
        "energie_kuehlen",
        1082,
        Float,
        "Wärmemenge Kühlen gesamt",
        "Energie",
        Some("kWh"),
    ),
    // ---------------------------------------------------------- Read-Write (Settings)
    // System
    with_options(
        rw(
            "system_betriebsart",
            2000,
            Uint,
            "Betriebsart System",
            "System",
            None,
            Some(0.0),
            Some(3.0),
        ),
        BETRIEBSART_SYSTEM,
    ),
    // Heizkreis A
    with_options(
        rw(
            "hka_betriebsart",
            2002,
            Uint,
            "Betriebsart Heizkreis A",
            "Heizkreis A",
            None,
            Some(0.0),
            Some(4.0),
        ),
        BETRIEBSART_HK,
    ),
    rw(
        "hka_raumsoll_normal",
        2016,
        Float,
        "Raumsoll Heizen Normal HK A",
        "Heizkreis A",
        C,
        Some(15.0),
        Some(30.0),
    ),
    rw(
        "hka_raumsoll_eco",
        2030,
        Float,
        "Raumsoll Heizen ECO HK A",
        "Heizkreis A",
        C,
        Some(10.0),
        Some(25.0),
    ),
    rw(
        "hka_heizkurve",
        2044,
        Float,
        "Heizkurve HK A",
        "Heizkreis A",
        None,
        Some(0.1),
        Some(3.5),
    ),
    rw(
        "hka_heizgrenze",
        2058,
        Uint,
        "Heizgrenze HK A",
        "Heizkreis A",
        C,
        Some(0.0),
        Some(50.0),
    ),
    rw(
        "hka_sollvorlauf_heizen",
        2072,
        Uint,
        "Sollvorlauf Heizen HK A (nur Konstantheizkreis)",
        "Heizkreis A",
        C,
        Some(20.0),
        Some(90.0),
    ),
    // Kühlen HK A
    rw(
        "hka_raumsoll_kuehlen_normal",
        2086,
        Float,
        "Raumsoll Kühlen Normal HK A",
        "Kühlen HK A",
        C,
        Some(15.0),
        Some(30.0),
    ),
    rw(
        "hka_raumsoll_kuehlen_eco",
        2100,
        Float,
        "Raumsoll Kühlen ECO HK A",
        "Kühlen HK A",
        C,
        Some(15.0),
        Some(30.0),
    ),
    rw(
        "hka_kuehlgrenze",
        2114,
        Uint,
        "Kühlgrenze HK A",
        "Kühlen HK A",
        C,
        Some(0.0),
        Some(36.0),
    ),
    rw(
        "hka_sollvorlauf_kuehlen",
        2128,
        Uint,
        "Sollvorlauf Kühlen HK A",
        "Kühlen HK A",
        C,
        Some(8.0),
        Some(30.0),
    ),
    // Bivalenz / Solar / Frischwasser
    rw(
        "ext_anforderung_heizen",
        2142,
        Uint,
        "Externe Anforderungstemperatur Heizen",
        "Bivalenz/Solar",
        C,
        Some(20.0),
        Some(65.0),
    ),
    rw(
        "ext_anforderung_kuehlen",
        2144,
        Uint,
        "Externe Anforderungstemperatur Kühlen",
        "Bivalenz/Solar",
        C,
        Some(10.0),
        Some(25.0),
    ),
    rw(
        "bivalenzpunkt_1",
        2146,
        Int,
        "Bivalenzpunkt 1",
        "Bivalenz/Solar",
        C,
        Some(-20.0),
        Some(20.0),
    ),
    rw(
        "bivalenzpunkt_2",
        2148,
        Int,
        "Bivalenzpunkt 2",
        "Bivalenz/Solar",
        C,
        Some(-20.0),
        Some(20.0),
    ),
    with_options(
        rw(
            "solar_betriebsart",
            2150,
            Uint,
            "Betriebsart Solar",
            "Bivalenz/Solar",
            None,
            Some(0.0),
            Some(4.0),
        ),
        SOLAR_MODUS,
    ),
    rw(
        "frischwasser_soll",
        2152,
        Float,
        "Frischwasser-Solltemperatur",
        "Bivalenz/Solar",
        C,
        Some(35.0),
        Some(60.0),
    ),
    // Coils (Aktionen)
    rw(
        "coil_stoerung_quittieren",
        3000,
        Bool,
        "Störungsmeldung quittieren",
        "Coils",
        None,
        None,
        None,
    ),
    rw(
        "coil_anforderung_heizen",
        3001,
        Bool,
        "Anforderung Heizen",
        "Coils",
        None,
        None,
        None,
    ),
    rw(
        "coil_anforderung_kuehlen",
        3002,
        Bool,
        "Anforderung Kühlen",
        "Coils",
        None,
        None,
        None,
    ),
    rw(
        "coil_vorrangladung",
        3003,
        Bool,
        "Anforderung Vorrangladung",
        "Coils",
        None,
        None,
        None,
    ),
];

/// Reihenfolge der Gruppen in der Live-Übersicht und im Settings-Panel
/// (entspricht app.py, plus "Energie" in der Live-Ansicht).
pub const LIVE_GROUPS: &[&str] = &[
    "Außen & System",
    "Wärmepumpe",
    "Speicher",
    "Heizkreis A",
    "PV/SG",
    "Energie",
];
pub const SETTINGS_GROUPS: &[&str] = &[
    "System",
    "Heizkreis A",
    "Kühlen HK A",
    "Bivalenz/Solar",
    "Coils",
];

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GroupLayout {
    pub live: Vec<&'static str>,
    pub settings: Vec<&'static str>,
}

pub fn group_layout() -> GroupLayout {
    GroupLayout {
        live: LIVE_GROUPS.to_vec(),
        settings: SETTINGS_GROUPS.to_vec(),
    }
}

static BY_KEY: LazyLock<HashMap<&'static str, &'static Register>> =
    LazyLock::new(|| REGISTERS.iter().map(|r| (r.key, r)).collect());

pub fn by_key(key: &str) -> Option<&'static Register> {
    BY_KEY.get(key).copied()
}

pub fn by_group(group: &str) -> impl Iterator<Item = &'static Register> + '_ {
    REGISTERS.iter().filter(move |r| r.group == group)
}

pub fn writable() -> impl Iterator<Item = &'static Register> {
    REGISTERS.iter().filter(|r| r.access == Access::RW)
}

impl Register {
    pub fn option_label(&self, code: u16) -> Option<&'static str> {
        self.options?
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, l)| *l)
    }
}

/// Prüft die Tabellen-Invarianten. Wird beim App-Start aufgerufen, damit ein
/// kaputter Tabellen-Edit sofort auffällt.
pub fn validate() -> Result<(), String> {
    let mut keys = HashMap::new();
    for reg in REGISTERS {
        if keys.insert(reg.key, ()).is_some() {
            return Err(format!("Key doppelt: {}", reg.key));
        }
    }
    // Coils liegen in einem eigenen Adressraum (FC01/05).
    let mut occupied: HashMap<(bool, u16), &str> = HashMap::new();
    for reg in REGISTERS {
        let coil = reg.dtype == DType::Bool;
        for a in reg.addr..reg.addr + reg.dtype.word_count() {
            if let Some(other) = occupied.insert((coil, a), reg.key) {
                return Err(format!("Addr {a} doppelt belegt: {other} und {}", reg.key));
            }
        }
    }
    for reg in REGISTERS {
        if let (Some(lo), Some(hi)) = (reg.min, reg.max)
            && lo > hi
        {
            return Err(format!("{}: min {lo} > max {hi}", reg.key));
        }
        if reg.options.is_some() && reg.dtype != DType::Uint {
            return Err(format!("{}: Enum-Optionen nur bei uint", reg.key));
        }
        if !LIVE_GROUPS.contains(&reg.group) && !SETTINGS_GROUPS.contains(&reg.group) {
            return Err(format!(
                "{}: Gruppe '{}' nicht im Layout",
                reg.key, reg.group
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_valid() {
        validate().unwrap();
    }

    #[test]
    fn counts_match_python_plus_new() {
        assert_eq!(
            REGISTERS.iter().filter(|r| r.access == Access::R).count(),
            19
        );
        assert_eq!(writable().count(), 21);
    }

    #[test]
    fn all_registers_have_unique_keys() {
        let mut keys: Vec<_> = REGISTERS.iter().map(|r| r.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), REGISTERS.len());
    }

    #[test]
    fn min_le_max_where_defined() {
        for r in REGISTERS {
            if let (Some(lo), Some(hi)) = (r.min, r.max) {
                assert!(lo <= hi, "{}", r.key);
            }
        }
    }

    #[test]
    fn by_key_roundtrip() {
        for r in REGISTERS {
            assert!(std::ptr::eq(by_key(r.key).unwrap(), r));
        }
    }

    #[test]
    fn by_key_missing_is_none() {
        assert!(by_key("nicht_vorhanden").is_none());
    }

    #[test]
    fn by_group_returns_matching() {
        for g in LIVE_GROUPS.iter().chain(SETTINGS_GROUPS) {
            assert!(by_group(g).all(|r| r.group == *g));
            assert!(by_group(g).count() > 0, "{g} leer");
        }
    }

    #[test]
    fn writable_returns_only_rw() {
        assert!(writable().all(|r| r.access == Access::RW));
    }

    #[test]
    fn system_betriebsart_has_enum_options() {
        let r = by_key("system_betriebsart").unwrap();
        assert_eq!(r.addr, 2000);
        assert_eq!(r.option_label(1), Some("Automatik"));
    }

    #[test]
    fn heizkreis_a_raumsoll_normal() {
        let r = by_key("hka_raumsoll_normal").unwrap();
        assert_eq!(r.addr, 2016);
        assert_eq!(r.dtype, DType::Float);
        assert_eq!(r.access, Access::RW);
        assert_eq!((r.min, r.max), (Some(15.0), Some(30.0)));
        assert_eq!(r.unit, Some("°C"));
    }

    #[test]
    fn coil_stoerung_quittieren() {
        let r = by_key("coil_stoerung_quittieren").unwrap();
        assert_eq!(r.addr, 3000);
        assert_eq!(r.dtype, DType::Bool);
        assert_eq!(r.access, Access::RW);
    }

    #[test]
    fn frischwasser_zapf_replaces_ww_unten() {
        let r = by_key("frischwasser_zapf").unwrap();
        assert_eq!(
            (r.addr, r.dtype, r.access, r.group),
            (1014, DType::Float, Access::R, "Speicher")
        );
        assert!(by_key("ww_unten").is_none());
    }

    #[test]
    fn options_serialize_as_pairs() {
        let j = serde_json::to_value(by_key("wp_modus").unwrap()).unwrap();
        assert_eq!(j["options"][1], serde_json::json!([1, "Heizen"]));
        assert_eq!(j["access"], "R");
        assert_eq!(j["dtype"], "uint");
    }
}
