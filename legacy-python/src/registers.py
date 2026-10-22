from __future__ import annotations

from dataclasses import dataclass
from typing import Literal


DType = Literal["float", "uint", "int", "bool"]
Access = Literal["R", "RW"]


@dataclass(frozen=True)
class Register:
    key: str
    addr: int
    dtype: DType
    access: Access
    label: str
    group: str
    unit: str | None = None
    min: float | None = None
    max: float | None = None
    options: dict[int, str] | None = None


_BETRIEBSART_SYSTEM = {
    0: "AUS",
    1: "Automatik",
    2: "Nur Warmwasser",
    3: "Einmalige Brauchwasserladung",
}

_BETRIEBSART_HK = {
    0: "AUS",
    1: "Zeitprogramm",
    2: "Normal",
    3: "ECO",
    4: "Manuell Heizen",
}

_WP_MODUS = {
    0: "Aus",
    1: "Heizen",
    2: "Kühlen",
    4: "Vorrang",
    8: "Abtauen",
}

_SOLAR_MODUS = {
    0: "Automatik",
    1: "TW-Erwärmer",
    2: "Wärmespeicher",
    3: "TW-Erwärmer + Wärmespeicher",
    4: "Wärmequelle/Pool",
}


# ------------------------------------------------------------------ Read-only (Live-Panel)

# Adressen entsprechen dem offiziellen PDF `pdf/Modbus TCP_Navigator 1.7_DE.pdf`
# (Nav 1.7, 2016). Frühere Revision dieser Datei nutzte fiktive Adressen
# (1005, 1050/1052, 1060, 1090, 74, 1350, 1378) — alle hier korrigiert oder entfernt.
_READ_REGISTERS: list[Register] = [
    # Außen & System
    Register("at_aktuell", 1000, "float", "R", "Außentemperatur", "Außen & System", "°C"),
    Register("at_gemittelt", 1060, "float", "R", "Gemittelte Außentemperatur", "Außen & System", "°C"),
    Register("sg_status", 1523, "uint", "R", "Smart-Grid-Status", "PV/SG"),

    # Speicher / Rücklauf (Register 1008 ist laut PDF "WP-Rücklauf / Wärmespeicher")
    Register("puffer", 1008, "float", "R", "WP-Rücklauf / Wärmespeicher", "Speicher", "°C"),
    Register("ww_oben", 1012, "float", "R", "Trinkwassererwärmer", "Speicher", "°C"),

    # Wärmepumpe
    Register("vl_wp", 1002, "float", "R", "Wärmepumpen-Vorlauf", "Wärmepumpe", "°C"),
    Register("luft_ansaug", 1048, "float", "R", "Luftansaugtemperatur", "Wärmepumpe", "°C"),
    Register("luft_wt", 1050, "float", "R", "Luftwärmetauschertemperatur", "Wärmepumpe", "°C"),
    Register("heissgas", 1044, "float", "R", "Heißgastemperatur", "Wärmepumpe", "°C"),
    Register("wp_modus", 1501, "uint", "R", "WP-Betriebsart (aktiv)", "Wärmepumpe", options=_WP_MODUS),
    Register("stoerung", 1500, "uint", "R", "Aktuelle Störungsnummer", "Wärmepumpe"),
    Register("verdichter", 1509, "uint", "R", "Status Verdichter 1 (0=Aus, 1=Ein)", "Wärmepumpe"),

    # Heizkreis A
    Register("hka_vl", 1016, "float", "R", "HKA Vorlauf (Ist)", "Heizkreis A", "°C"),
    Register("hka_raum", 1030, "float", "R", "HKA Raumtemperatur", "Heizkreis A", "°C"),
    Register("hka_status", 1502, "uint", "R", "HKA Status", "Heizkreis A"),

    # Energie
    Register("leistung", 1072, "float", "R", "Momentanleistung", "Energie", "kW"),
    Register("energie_heizen", 1078, "float", "R", "Wärmemenge Heizen gesamt", "Energie", "kWh"),
    Register("energie_kuehlen", 1082, "float", "R", "Wärmemenge Kühlen gesamt", "Energie", "kWh"),
]


# ------------------------------------------------------------------ Read-Write (Settings)

_WRITE_REGISTERS: list[Register] = [
    # System
    Register("system_betriebsart", 2000, "uint", "RW", "Betriebsart System", "System",
             min=0, max=3, options=_BETRIEBSART_SYSTEM),

    # Heizkreis A
    Register("hka_betriebsart", 2002, "uint", "RW", "Betriebsart Heizkreis A", "Heizkreis A",
             min=0, max=4, options=_BETRIEBSART_HK),
    Register("hka_raumsoll_normal", 2016, "float", "RW", "Raumsoll Heizen Normal HK A",
             "Heizkreis A", "°C", min=15, max=30),
    Register("hka_raumsoll_eco", 2030, "float", "RW", "Raumsoll Heizen ECO HK A",
             "Heizkreis A", "°C", min=10, max=25),
    Register("hka_heizkurve", 2044, "float", "RW", "Heizkurve HK A",
             "Heizkreis A", None, min=0.1, max=3.5),
    Register("hka_heizgrenze", 2058, "uint", "RW", "Heizgrenze HK A",
             "Heizkreis A", "°C", min=0, max=50),
    Register("hka_sollvorlauf_heizen", 2072, "uint", "RW",
             "Sollvorlauf Heizen HK A (nur Konstantheizkreis)",
             "Heizkreis A", "°C", min=20, max=90),

    # Kühlen HK A
    Register("hka_raumsoll_kuehlen_normal", 2086, "float", "RW",
             "Raumsoll Kühlen Normal HK A", "Kühlen HK A", "°C", min=15, max=30),
    Register("hka_raumsoll_kuehlen_eco", 2100, "float", "RW",
             "Raumsoll Kühlen ECO HK A", "Kühlen HK A", "°C", min=15, max=30),
    Register("hka_kuehlgrenze", 2114, "uint", "RW", "Kühlgrenze HK A",
             "Kühlen HK A", "°C", min=0, max=36),
    Register("hka_sollvorlauf_kuehlen", 2128, "uint", "RW", "Sollvorlauf Kühlen HK A",
             "Kühlen HK A", "°C", min=8, max=30),

    # Bivalenz / Solar / Frischwasser
    Register("ext_anforderung_heizen", 2142, "uint", "RW",
             "Externe Anforderungstemperatur Heizen", "Bivalenz/Solar", "°C", min=20, max=65),
    Register("ext_anforderung_kuehlen", 2144, "uint", "RW",
             "Externe Anforderungstemperatur Kühlen", "Bivalenz/Solar", "°C", min=10, max=25),
    Register("bivalenzpunkt_1", 2146, "int", "RW", "Bivalenzpunkt 1",
             "Bivalenz/Solar", "°C", min=-20, max=20),
    Register("bivalenzpunkt_2", 2148, "int", "RW", "Bivalenzpunkt 2",
             "Bivalenz/Solar", "°C", min=-20, max=20),
    Register("solar_betriebsart", 2150, "uint", "RW", "Betriebsart Solar",
             "Bivalenz/Solar", None, min=0, max=4, options=_SOLAR_MODUS),
    Register("frischwasser_soll", 2152, "float", "RW", "Frischwasser-Solltemperatur",
             "Bivalenz/Solar", "°C", min=35, max=60),

    # Coils (Aktionen)
    Register("coil_stoerung_quittieren", 3000, "bool", "RW",
             "Störungsmeldung quittieren", "Coils"),
    Register("coil_anforderung_heizen", 3001, "bool", "RW",
             "Anforderung Heizen", "Coils"),
    Register("coil_anforderung_kuehlen", 3002, "bool", "RW",
             "Anforderung Kühlen", "Coils"),
    Register("coil_vorrangladung", 3003, "bool", "RW",
             "Anforderung Vorrangladung", "Coils"),
]


ALL_REGISTERS: list[Register] = _READ_REGISTERS + _WRITE_REGISTERS


_BY_KEY: dict[str, Register] = {r.key: r for r in ALL_REGISTERS}


def by_key(key: str) -> Register:
    try:
        return _BY_KEY[key]
    except KeyError:
        raise KeyError(f"Register '{key}' unbekannt") from None


def by_group(group: str) -> list[Register]:
    return [r for r in ALL_REGISTERS if r.group == group]


def writable() -> list[Register]:
    return [r for r in ALL_REGISTERS if r.access == "RW"]


def readable() -> list[Register]:
    return [r for r in ALL_REGISTERS if r.access in ("R", "RW")]
