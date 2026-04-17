# Streamlit Dashboard IDM Terra ML 6 — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Lokales Streamlit-Dashboard für IDM Terra ML 6 mit Live-Monitoring, historischen Charts und Batch-Edit aller per Modbus schreibbaren Parameter.

**Architecture:** Streamlit Single-Page-App (`app.py`) auf modularem Service-Layer (`src/`): Register-Metadaten, Modbus-Client-Wrapper, CSV-History, Pending-Changes-Diff mit Batch-Commit. UI-Widgets werden generisch aus den Register-Metadaten abgeleitet.

**Tech Stack:** Python ≥ 3.11, Streamlit, pymodbus, pandas, plotly, pytest (dev).

**Notes for executor:**
- Repo ist **kein Git-Repo** — alle `git commit`-Schritte im Plan überspringen oder durch "Abschnittsende" ersetzen. Bei Bedarf am Ende einmalig `git init`.
- Spec-Referenz: `docs/superpowers/specs/2026-04-17-streamlit-dashboard-design.md`.
- Maßgebliche Modbus-Doku: `modbus_tcp_navigator.md` (Navigator 1.7).
- Alle User-Texte auf Deutsch (App, Labels, Fehlermeldungen).

---

## Task 1: Projekt-Setup

**Files:**
- Create: `pyproject.toml`
- Create: `.gitignore`
- Create: `.streamlit/config.toml`
- Create: `src/__init__.py`
- Create: `tests/__init__.py`
- Create: `tests/conftest.py`

- [ ] **Step 1: `pyproject.toml` anlegen**

```toml
[project]
name = "idm-wp-dashboard"
version = "0.1.0"
description = "Streamlit-Dashboard für IDM Terra ML 6 Complete (Navigator 1.7)"
requires-python = ">=3.11"
dependencies = [
    "streamlit>=1.37",
    "pymodbus>=3.6,<4.0",
    "pandas>=2.2",
    "plotly>=5.22",
]

[project.optional-dependencies]
dev = ["pytest>=8.0", "pytest-cov>=5.0"]

[build-system]
requires = ["setuptools>=68"]
build-backend = "setuptools.build_meta"

[tool.pytest.ini_options]
testpaths = ["tests"]
addopts = "-v"
```

- [ ] **Step 2: `.gitignore` anlegen**

```
logs/
__pycache__/
*.pyc
.venv/
.streamlit/secrets.toml
.pytest_cache/
.coverage
```

- [ ] **Step 3: `.streamlit/config.toml` anlegen**

```toml
[server]
headless = false
runOnSave = true

[theme]
base = "dark"
primaryColor = "#00A8E8"
```

- [ ] **Step 4: Leere `src/__init__.py` und `tests/__init__.py` erstellen**

Inhalt: jeweils leer.

- [ ] **Step 5: `tests/conftest.py` mit Basis-Fixtures anlegen**

```python
from __future__ import annotations

import pytest
from datetime import datetime


@pytest.fixture
def frozen_now(monkeypatch):
    """Fixiert datetime.now() auf 2026-04-17 12:00:00 für reproduzierbare Tests."""
    fixed = datetime(2026, 4, 17, 12, 0, 0)

    class _FrozenDateTime(datetime):
        @classmethod
        def now(cls, tz=None):
            return fixed if tz is None else fixed.replace(tzinfo=tz)

    monkeypatch.setattr("datetime.datetime", _FrozenDateTime)
    return fixed
```

- [ ] **Step 6: Dependencies installieren**

Run: `pip install -e ".[dev]"`
Expected: Alle Pakete installiert, `pytest --version` gibt Version aus.

- [ ] **Step 7: Smoke-Test**

Run: `pytest tests/ -v`
Expected: `no tests ran` (exit 5 OK) oder 0 tests collected.

---

## Task 2: Register-Metadaten mit Tests

**Files:**
- Create: `src/registers.py`
- Create: `tests/test_registers.py`

- [ ] **Step 1: Test-Datei schreiben**

```python
# tests/test_registers.py
from __future__ import annotations

import pytest
from src.registers import Register, ALL_REGISTERS, by_key, by_group, writable


def test_all_registers_have_unique_keys():
    keys = [r.key for r in ALL_REGISTERS]
    assert len(keys) == len(set(keys)), f"Duplikate in keys: {sorted(keys)}"


def test_all_addresses_unique_per_dtype():
    # Float belegt 2 Adressen (addr, addr+1), darf sich nicht mit anderen überlappen
    occupied: dict[int, str] = {}
    for r in ALL_REGISTERS:
        addrs = [r.addr, r.addr + 1] if r.dtype == "float" else [r.addr]
        for a in addrs:
            if a in occupied:
                pytest.fail(f"Addr {a} doppelt belegt: {occupied[a]} und {r.key}")
            occupied[a] = r.key


def test_min_le_max_where_defined():
    for r in ALL_REGISTERS:
        if r.min is not None and r.max is not None:
            assert r.min <= r.max, f"{r.key}: min {r.min} > max {r.max}"


def test_enum_options_have_int_keys():
    for r in ALL_REGISTERS:
        if r.options is not None:
            for k in r.options:
                assert isinstance(k, int), f"{r.key}: option key {k!r} ist kein int"


def test_access_values_are_R_or_RW():
    for r in ALL_REGISTERS:
        assert r.access in ("R", "RW"), f"{r.key}: access={r.access!r}"


def test_by_key_roundtrip():
    for r in ALL_REGISTERS:
        assert by_key(r.key) is r


def test_by_key_missing_raises():
    with pytest.raises(KeyError):
        by_key("nicht_vorhanden")


def test_by_group_returns_matching():
    groups = {r.group for r in ALL_REGISTERS}
    for g in groups:
        subset = by_group(g)
        assert all(r.group == g for r in subset)
        assert len(subset) > 0


def test_writable_returns_only_rw():
    assert all(r.access == "RW" for r in writable())


def test_system_betriebsart_has_enum_options():
    r = by_key("system_betriebsart")
    assert r.addr == 2000
    assert r.options is not None
    assert r.options[1] == "Automatik"


def test_heizkreis_a_raumsoll_normal():
    r = by_key("hka_raumsoll_normal")
    assert r.addr == 2016
    assert r.dtype == "float"
    assert r.access == "RW"
    assert r.min == 15 and r.max == 30
    assert r.unit == "°C"


def test_pv_ueberschuss_is_int():
    r = by_key("pv_ueberschuss")
    assert r.addr == 74
    assert r.dtype == "int"
    assert r.access == "R"
    assert r.unit == "W"


def test_coil_stoerung_quittieren():
    r = by_key("coil_stoerung_quittieren")
    assert r.addr == 3000
    assert r.dtype == "bool"
    assert r.access == "RW"
```

- [ ] **Step 2: Test laufen lassen — fails erwartet**

Run: `pytest tests/test_registers.py -v`
Expected: `ModuleNotFoundError: No module named 'src.registers'`

- [ ] **Step 3: `src/registers.py` implementieren**

```python
# src/registers.py
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Literal, Any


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
    4: "Warmwasser",
    8: "Abtauung",
}

_SYS_MODUS = {
    0: "Standby",
    1: "Automatik",
    2: "Abwesend",
    4: "Nur WW",
    5: "Nur HK",
}

_SOLAR_MODUS = {
    0: "Automatik",
    1: "TW-Erwärmer",
    2: "Wärmespeicher",
    3: "TW-Erwärmer + Wärmespeicher",
    4: "Wärmequelle/Pool",
}


# ------------------------------------------------------------------ Read-only (Live-Panel)

_READ_REGISTERS: list[Register] = [
    # Außen & System
    Register("at_aktuell", 1000, "float", "R", "Außentemperatur aktuell", "Außen & System", "°C"),
    Register("at_gemittelt", 1002, "float", "R", "Außentemperatur gemittelt", "Außen & System", "°C"),
    Register("sys_modus", 1005, "uint", "R", "System-Betriebsart (aktiv)", "Außen & System", options=_SYS_MODUS),
    Register("sg_status", 1006, "uint", "R", "Smart-Grid-Status", "PV/SG"),

    # Speicher
    Register("puffer", 1008, "float", "R", "Pufferspeicher", "Speicher", "°C"),
    Register("ww_unten", 1012, "float", "R", "WW Speicher unten", "Speicher", "°C"),
    Register("ww_oben", 1014, "float", "R", "WW Speicher oben", "Speicher", "°C"),

    # Wärmepumpe
    Register("vl_wp", 1050, "float", "R", "WP Vorlauf", "Wärmepumpe", "°C"),
    Register("rl_wp", 1052, "float", "R", "WP Rücklauf", "Wärmepumpe", "°C"),
    Register("luft_ansaug", 1060, "float", "R", "Luftansaugtemperatur", "Wärmepumpe", "°C"),
    Register("wp_modus", 1090, "uint", "R", "WP-Betriebsart (aktiv)", "Wärmepumpe", options=_WP_MODUS),
    Register("evu_sperre", 1098, "uint", "R", "EVU-Sperrkontakt", "Wärmepumpe"),
    Register("stoerung", 1099, "uint", "R", "Summenstörung", "Wärmepumpe"),
    Register("verdichter", 1100, "uint", "R", "Status Verdichter 1", "Wärmepumpe"),

    # Heizkreis A
    Register("hka_vl", 1350, "float", "R", "HKA Vorlauf (Ist)", "Heizkreis A", "°C"),
    Register("hka_raum", 1364, "float", "R", "HKA Raumtemperatur", "Heizkreis A", "°C"),
    Register("hka_soll_vl", 1378, "float", "R", "HKA Soll-Vorlauf", "Heizkreis A", "°C"),

    # PV
    Register("pv_ueberschuss", 74, "int", "R", "PV-Überschuss", "PV/SG", "W"),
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
```

- [ ] **Step 4: Test laufen lassen — alles grün**

Run: `pytest tests/test_registers.py -v`
Expected: alle Tests passen.

---

## Task 3: Modbus-Client — Read-Pfad

**Files:**
- Create: `src/modbus_client.py`
- Create: `tests/test_modbus_client.py`

- [ ] **Step 1: Test-Datei schreiben (Read-Pfad)**

```python
# tests/test_modbus_client.py
from __future__ import annotations

import struct
from unittest.mock import MagicMock

import pytest

from src.modbus_client import ModbusClient, ModbusError
from src.registers import by_key


def _float_registers(value: float) -> list[int]:
    """Pack float in zwei 16-bit Register (big-endian IEEE-754)."""
    b = struct.pack(">f", value)
    hi = (b[0] << 8) | b[1]
    lo = (b[2] << 8) | b[3]
    return [hi, lo]


class _FakeResponse:
    def __init__(self, registers=None, bits=None, is_error=False):
        self.registers = registers or []
        self.bits = bits or []
        self._error = is_error

    def isError(self):
        return self._error


@pytest.fixture
def fake_tcp_client():
    """Ersetzt pymodbus.client.ModbusTcpClient durch ein Mock."""
    client = MagicMock()
    client.connect.return_value = True
    client.connected = True
    return client


@pytest.fixture
def modbus(monkeypatch, fake_tcp_client):
    monkeypatch.setattr(
        "src.modbus_client._make_tcp_client",
        lambda host, port, timeout: fake_tcp_client,
    )
    c = ModbusClient(host="127.0.0.1", port=502, unit=1, timeout=1.0)
    c.connect()
    yield c, fake_tcp_client
    c.close()


def test_read_float(modbus):
    c, fake = modbus
    fake.read_holding_registers.return_value = _FakeResponse(
        registers=_float_registers(12.5)
    )
    reg = by_key("at_aktuell")  # addr 1000
    value = c.read(reg)
    assert value == pytest.approx(12.5)
    fake.read_holding_registers.assert_called_once()
    call = fake.read_holding_registers.call_args
    assert call.kwargs.get("address", call.args[0] if call.args else None) == 1000


def test_read_uint(modbus):
    c, fake = modbus
    fake.read_holding_registers.return_value = _FakeResponse(registers=[1])
    reg = by_key("sys_modus")
    assert c.read(reg) == 1


def test_read_int_negative(modbus):
    c, fake = modbus
    fake.read_holding_registers.return_value = _FakeResponse(registers=[0xFFFF - 100 + 1])
    reg = by_key("pv_ueberschuss")  # dtype=int
    assert c.read(reg) == -100


def test_read_coil(modbus):
    c, fake = modbus
    fake.read_coils.return_value = _FakeResponse(bits=[True])
    reg = by_key("coil_stoerung_quittieren")
    assert c.read(reg) is True


def test_read_error_raises(modbus):
    c, fake = modbus
    fake.read_holding_registers.return_value = _FakeResponse(is_error=True)
    with pytest.raises(ModbusError):
        c.read(by_key("at_aktuell"))


def test_read_many_batches(modbus):
    c, fake = modbus
    # Verschiedene Register → unterschiedliche Response-Sets
    responses = {
        1000: _FakeResponse(registers=_float_registers(5.0)),
        1005: _FakeResponse(registers=[1]),
    }

    def side_effect(address, count=1, slave=1):
        return responses[address]

    fake.read_holding_registers.side_effect = side_effect
    regs = [by_key("at_aktuell"), by_key("sys_modus")]
    result = c.read_many(regs)
    assert result["at_aktuell"] == pytest.approx(5.0)
    assert result["sys_modus"] == 1


def test_connect_failure_raises(monkeypatch):
    fake = MagicMock()
    fake.connect.return_value = False
    monkeypatch.setattr("src.modbus_client._make_tcp_client", lambda *a, **kw: fake)
    c = ModbusClient(host="127.0.0.1")
    with pytest.raises(ModbusError, match="Verbindung"):
        c.connect()
```

- [ ] **Step 2: Test laufen lassen — fails erwartet**

Run: `pytest tests/test_modbus_client.py -v`
Expected: `ModuleNotFoundError` oder Fehler bei `src.modbus_client`.

- [ ] **Step 3: `src/modbus_client.py` — Read-Pfad implementieren**

```python
# src/modbus_client.py
from __future__ import annotations

import struct
from typing import Any, Iterable

from pymodbus.client import ModbusTcpClient

from src.registers import Register


class ModbusError(Exception):
    """Fehler in der Modbus-Kommunikation."""


def _make_tcp_client(host: str, port: int, timeout: float):
    """Indirektion für Mocking in Tests."""
    return ModbusTcpClient(host=host, port=port, timeout=timeout)


def _registers_to_float(regs: list[int]) -> float:
    if len(regs) != 2:
        raise ModbusError(f"FLOAT braucht 2 Register, got {len(regs)}")
    packed = struct.pack(">HH", regs[0], regs[1])
    return struct.unpack(">f", packed)[0]


def _float_to_registers(value: float) -> list[int]:
    packed = struct.pack(">f", value)
    hi, lo = struct.unpack(">HH", packed)
    return [hi, lo]


def _word_to_int(value: int) -> int:
    return value - 0x10000 if value >= 0x8000 else value


def _int_to_word(value: int) -> int:
    if value < 0:
        return value + 0x10000
    return value


class ModbusClient:
    def __init__(
        self,
        host: str = "192.168.178.29",
        port: int = 502,
        unit: int = 1,
        timeout: float = 5.0,
    ):
        self.host = host
        self.port = port
        self.unit = unit
        self.timeout = timeout
        self._client = None

    # -- Lifecycle -------------------------------------------------

    def connect(self) -> None:
        self._client = _make_tcp_client(self.host, self.port, self.timeout)
        ok = self._client.connect()
        if not ok:
            raise ModbusError(f"Verbindung zu {self.host}:{self.port} fehlgeschlagen")

    def close(self) -> None:
        if self._client is not None:
            try:
                self._client.close()
            except Exception:
                pass
            self._client = None

    def __enter__(self):
        self.connect()
        return self

    def __exit__(self, exc_type, exc, tb):
        self.close()

    # -- Read ------------------------------------------------------

    def read(self, reg: Register) -> Any:
        if self._client is None:
            raise ModbusError("Nicht verbunden — erst connect() aufrufen")

        if reg.dtype == "bool":
            resp = self._client.read_coils(address=reg.addr, count=1, slave=self.unit)
            if resp.isError():
                raise ModbusError(f"Read-Coil Fehler bei {reg.key}@{reg.addr}")
            return bool(resp.bits[0])

        count = 2 if reg.dtype == "float" else 1
        resp = self._client.read_holding_registers(
            address=reg.addr, count=count, slave=self.unit
        )
        if resp.isError():
            raise ModbusError(f"Read Fehler bei {reg.key}@{reg.addr}")

        if reg.dtype == "float":
            return _registers_to_float(resp.registers)
        if reg.dtype == "uint":
            return int(resp.registers[0])
        if reg.dtype == "int":
            return _word_to_int(int(resp.registers[0]))

        raise ModbusError(f"Unbekannter dtype: {reg.dtype}")

    def read_many(self, regs: Iterable[Register]) -> dict[str, Any]:
        return {r.key: self.read(r) for r in regs}
```

- [ ] **Step 4: Tests laufen lassen**

Run: `pytest tests/test_modbus_client.py -v`
Expected: alle Read-Tests passen.

---

## Task 4: Modbus-Client — Write-Pfad mit Range-Check

**Files:**
- Modify: `src/modbus_client.py` (write-Methode ergänzen)
- Modify: `tests/test_modbus_client.py` (Write-Tests ergänzen)

- [ ] **Step 1: Write-Tests ergänzen**

An `tests/test_modbus_client.py` anhängen:

```python
def test_write_float(modbus):
    c, fake = modbus
    fake.write_registers.return_value = _FakeResponse()
    reg = by_key("hka_raumsoll_normal")  # addr 2016, min 15, max 30
    c.write(reg, 21.5)
    call = fake.write_registers.call_args
    addr = call.kwargs.get("address", call.args[0])
    values = call.kwargs.get("values", call.args[1])
    assert addr == 2016
    assert values == _float_registers(21.5)


def test_write_uint(modbus):
    c, fake = modbus
    fake.write_register.return_value = _FakeResponse()
    reg = by_key("hka_heizgrenze")  # addr 2058, min 0, max 50
    c.write(reg, 18)
    call = fake.write_register.call_args
    assert call.kwargs.get("address", call.args[0]) == 2058
    assert call.kwargs.get("value", call.args[1]) == 18


def test_write_int_negative(modbus):
    c, fake = modbus
    fake.write_register.return_value = _FakeResponse()
    reg = by_key("bivalenzpunkt_1")  # int, min -20, max 20
    c.write(reg, -5)
    call = fake.write_register.call_args
    written = call.kwargs.get("value", call.args[1])
    # -5 als WORD signed = 0xFFFB
    assert written == 0x10000 - 5


def test_write_coil(modbus):
    c, fake = modbus
    fake.write_coil.return_value = _FakeResponse()
    reg = by_key("coil_anforderung_heizen")
    c.write(reg, True)
    call = fake.write_coil.call_args
    assert call.kwargs.get("address", call.args[0]) == 3001
    assert call.kwargs.get("value", call.args[1]) is True


def test_write_below_min_raises(modbus):
    c, _ = modbus
    reg = by_key("hka_raumsoll_normal")  # min=15
    with pytest.raises(ValueError, match="min"):
        c.write(reg, 10.0)


def test_write_above_max_raises(modbus):
    c, _ = modbus
    reg = by_key("hka_heizkurve")  # max=3.5
    with pytest.raises(ValueError, match="max"):
        c.write(reg, 4.0)


def test_write_error_raises(modbus):
    c, fake = modbus
    fake.write_registers.return_value = _FakeResponse(is_error=True)
    with pytest.raises(ModbusError):
        c.write(by_key("hka_raumsoll_normal"), 20.0)


def test_write_readonly_raises(modbus):
    c, _ = modbus
    reg = by_key("at_aktuell")  # access R
    with pytest.raises(ValueError, match="nicht beschreibbar"):
        c.write(reg, 10.0)
```

- [ ] **Step 2: Tests laufen lassen — fails erwartet**

Run: `pytest tests/test_modbus_client.py -v`
Expected: Write-Tests schlagen fehl (`AttributeError: 'ModbusClient' object has no attribute 'write'`).

- [ ] **Step 3: `write`-Methode in `src/modbus_client.py` ergänzen**

Am Ende der `ModbusClient`-Klasse ergänzen:

```python
    # -- Write -----------------------------------------------------

    def write(self, reg: Register, value: Any) -> None:
        if self._client is None:
            raise ModbusError("Nicht verbunden — erst connect() aufrufen")
        if reg.access != "RW":
            raise ValueError(f"Register {reg.key} ist nicht beschreibbar (access={reg.access})")

        # Range-Check
        if reg.dtype != "bool" and reg.min is not None and value < reg.min:
            raise ValueError(f"{reg.key}: Wert {value} unter min ({reg.min})")
        if reg.dtype != "bool" and reg.max is not None and value > reg.max:
            raise ValueError(f"{reg.key}: Wert {value} über max ({reg.max})")

        if reg.dtype == "float":
            regs = _float_to_registers(float(value))
            resp = self._client.write_registers(
                address=reg.addr, values=regs, slave=self.unit
            )
        elif reg.dtype == "uint":
            resp = self._client.write_register(
                address=reg.addr, value=int(value), slave=self.unit
            )
        elif reg.dtype == "int":
            resp = self._client.write_register(
                address=reg.addr, value=_int_to_word(int(value)), slave=self.unit
            )
        elif reg.dtype == "bool":
            resp = self._client.write_coil(
                address=reg.addr, value=bool(value), slave=self.unit
            )
        else:
            raise ModbusError(f"Unbekannter dtype: {reg.dtype}")

        if resp.isError():
            raise ModbusError(f"Write Fehler bei {reg.key}@{reg.addr}")
```

- [ ] **Step 4: Tests laufen lassen**

Run: `pytest tests/test_modbus_client.py -v`
Expected: alle Tests passen.

---

## Task 5: History-Modul (CSV-Loader)

**Files:**
- Create: `src/history.py`
- Create: `tests/test_history.py`
- Create: `tests/fixtures/wp_2026-04.csv`

- [ ] **Step 1: Fixture-CSV anlegen**

`tests/fixtures/wp_2026-04.csv`:

```csv
timestamp,at_aktuell,puffer,ww_oben,ww_unten,vl_wp,rl_wp,hka_vl,pv_ueberschuss,verdichter
2026-04-15 08:00:00,5.2,32.1,48.5,42.1,35.0,30.2,33.4,0,1
2026-04-15 08:30:00,5.8,33.0,48.3,42.0,35.1,30.8,33.8,150,1
2026-04-15 09:00:00,6.5,33.5,48.1,41.9,34.8,30.5,33.2,320,0
2026-04-16 08:00:00,4.5,31.0,47.5,41.5,35.5,30.9,33.9,0,1
2026-04-17 08:00:00,3.2,30.5,46.9,41.0,36.0,31.2,34.1,0,1
```

- [ ] **Step 2: Test-Datei schreiben**

```python
# tests/test_history.py
from __future__ import annotations

from datetime import date
from pathlib import Path

import pandas as pd
import pytest

from src.history import load_month, load_range, aggregate


FIXTURE_DIR = Path(__file__).parent / "fixtures"


def test_load_month_returns_dataframe(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    df = load_month(date(2026, 4, 1))
    assert not df.empty
    assert "at_aktuell" in df.columns
    assert pd.api.types.is_datetime64_any_dtype(df.index)
    assert len(df) == 5


def test_load_month_missing_returns_empty(monkeypatch, tmp_path):
    monkeypatch.setattr("src.history.LOG_DIR", tmp_path)
    df = load_month(date(2026, 1, 1))
    assert df.empty


def test_load_range_across_single_month(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    df = load_range(date(2026, 4, 16), date(2026, 4, 17))
    assert len(df) == 2
    assert df.index.min().date() == date(2026, 4, 16)
    assert df.index.max().date() == date(2026, 4, 17)


def test_aggregate_daily_mean(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    df = load_month(date(2026, 4, 1))
    daily = aggregate(df, freq="D")
    # 3 verschiedene Tage: 15., 16., 17.
    assert len(daily) == 3
    assert daily.loc["2026-04-15", "at_aktuell"] == pytest.approx(
        (5.2 + 5.8 + 6.5) / 3, rel=1e-3
    )


def test_load_skips_corrupted_lines(tmp_path, monkeypatch):
    corrupt = tmp_path / "wp_2026-05.csv"
    corrupt.write_text(
        "timestamp,at_aktuell\n"
        "2026-05-01 10:00:00,10.5\n"
        "this is a bad line with wrong columns\n"
        "2026-05-01 11:00:00,11.2\n",
        encoding="utf-8",
    )
    monkeypatch.setattr("src.history.LOG_DIR", tmp_path)
    df = load_month(date(2026, 5, 1))
    assert len(df) == 2
```

- [ ] **Step 3: Tests laufen lassen — fails erwartet**

Run: `pytest tests/test_history.py -v`
Expected: `ModuleNotFoundError: src.history`.

- [ ] **Step 4: `src/history.py` implementieren**

```python
# src/history.py
from __future__ import annotations

from datetime import date, timedelta
from pathlib import Path

import pandas as pd


LOG_DIR = Path("logs")


def _month_file(d: date) -> Path:
    return LOG_DIR / f"wp_{d.year:04d}-{d.month:02d}.csv"


def _read_csv(path: Path) -> pd.DataFrame:
    if not path.exists():
        return pd.DataFrame()
    df = pd.read_csv(
        path,
        parse_dates=["timestamp"],
        on_bad_lines="skip",
        engine="python",
    )
    if df.empty:
        return df
    df = df.set_index("timestamp").sort_index()
    return df


def load_month(d: date) -> pd.DataFrame:
    """Liest eine Monats-CSV, gibt leeren DataFrame zurück wenn Datei fehlt."""
    return _read_csv(_month_file(d))


def load_range(frm: date, to: date) -> pd.DataFrame:
    """Liest alle Monatsdateien im Zeitraum [frm, to] und filtert auf die Tage."""
    if frm > to:
        frm, to = to, frm
    frames: list[pd.DataFrame] = []
    # Iteriere Monate
    cur = date(frm.year, frm.month, 1)
    end = date(to.year, to.month, 1)
    while cur <= end:
        df = load_month(cur)
        if not df.empty:
            frames.append(df)
        # Nächster Monat
        if cur.month == 12:
            cur = date(cur.year + 1, 1, 1)
        else:
            cur = date(cur.year, cur.month + 1, 1)

    if not frames:
        return pd.DataFrame()

    combined = pd.concat(frames).sort_index()
    mask = (combined.index.date >= frm) & (combined.index.date <= to)
    return combined.loc[mask]


def aggregate(df: pd.DataFrame, freq: str = "H") -> pd.DataFrame:
    """Aggregation über Zeit (Stunde='H', Tag='D'). Mittelwerte, Verdichter als Summe."""
    if df.empty:
        return df
    agg_map: dict[str, str] = {}
    for col in df.columns:
        agg_map[col] = "sum" if col == "verdichter" else "mean"
    return df.resample(freq).agg(agg_map)


# --- Streamlit-Cache-Wrapper (nur wenn Streamlit verfügbar) -----------------

try:
    import streamlit as st  # noqa: F401

    load_month = st.cache_data(ttl=300)(load_month)  # type: ignore[assignment]
    load_range = st.cache_data(ttl=300)(load_range)  # type: ignore[assignment]
except ImportError:
    pass
```

- [ ] **Step 5: Tests laufen lassen**

Run: `pytest tests/test_history.py -v`
Expected: alle Tests passen.

Hinweis: Falls die Streamlit-Cache-Wrapper Tests stören (weil `LOG_DIR`-Patching durch Caching umgangen wird), nutzt `monkeypatch.setattr("src.history.LOG_DIR", ...)` VOR dem ersten Aufruf — das funktioniert, weil der Cache pro Argumentwerte cached und `LOG_DIR` global ist. Wenn doch Probleme: am Anfang jedes Tests `load_month.clear()` aufrufen.

---

## Task 6: Settings-Diff — Stage/Discard

**Files:**
- Create: `src/settings_diff.py`
- Create: `tests/test_settings_diff.py`

- [ ] **Step 1: Test-Datei schreiben (Stage-Pfad)**

```python
# tests/test_settings_diff.py
from __future__ import annotations

import pytest

from src.registers import by_key
from src.settings_diff import (
    PendingChange,
    PendingStore,
)


@pytest.fixture
def store():
    return PendingStore()


def test_stage_new_change(store):
    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, old_value=21.0, new_value=22.0)
    assert len(store.get_all()) == 1
    pc = store.get_all()[0]
    assert pc.register.key == reg.key
    assert pc.old_value == 21.0
    assert pc.new_value == 22.0


def test_stage_overwrites_existing(store):
    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, old_value=21.0, new_value=22.0)
    store.stage(reg, old_value=21.0, new_value=22.5)
    all_ = store.get_all()
    assert len(all_) == 1
    assert all_[0].new_value == 22.5


def test_stage_new_equals_old_removes_entry(store):
    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, old_value=21.0, new_value=22.0)
    store.stage(reg, old_value=21.0, new_value=21.0)  # zurück auf alt
    assert len(store.get_all()) == 0


def test_discard_removes(store):
    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, old_value=21.0, new_value=22.0)
    store.discard(reg.key)
    assert len(store.get_all()) == 0


def test_discard_all(store):
    store.stage(by_key("hka_raumsoll_normal"), 21.0, 22.0)
    store.stage(by_key("hka_heizkurve"), 0.8, 0.9)
    store.discard_all()
    assert len(store.get_all()) == 0


def test_is_empty(store):
    assert store.is_empty()
    store.stage(by_key("hka_heizkurve"), 0.8, 0.9)
    assert not store.is_empty()
```

- [ ] **Step 2: Tests laufen lassen — fails erwartet**

Run: `pytest tests/test_settings_diff.py -v`
Expected: ImportError.

- [ ] **Step 3: `src/settings_diff.py` — Stage-Pfad implementieren**

```python
# src/settings_diff.py
from __future__ import annotations

import csv
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any

from src.registers import Register


AUDIT_DIR = Path("logs")


@dataclass
class PendingChange:
    register: Register
    old_value: Any
    new_value: Any


@dataclass
class CommitResult:
    register: Register
    old_value: Any
    new_value: Any
    status: str  # "ok", "skipped_equal", "external_change", "error"
    message: str = ""


class PendingStore:
    def __init__(self, backing: dict[str, PendingChange] | None = None):
        self._backing: dict[str, PendingChange] = backing if backing is not None else {}

    def stage(self, reg: Register, old_value: Any, new_value: Any) -> None:
        if old_value == new_value:
            # Nicht wirklich eine Änderung → evtl. bestehenden Eintrag entfernen
            self._backing.pop(reg.key, None)
            return
        self._backing[reg.key] = PendingChange(
            register=reg, old_value=old_value, new_value=new_value
        )

    def discard(self, key: str) -> None:
        self._backing.pop(key, None)

    def discard_all(self) -> None:
        self._backing.clear()

    def get_all(self) -> list[PendingChange]:
        return list(self._backing.values())

    def is_empty(self) -> bool:
        return len(self._backing) == 0
```

- [ ] **Step 4: Tests laufen lassen**

Run: `pytest tests/test_settings_diff.py -v`
Expected: alle Stage-Tests passen.

---

## Task 7: Settings-Diff — Commit mit Re-Read und Audit-Log

**Files:**
- Modify: `src/settings_diff.py` (commit_all ergänzen)
- Modify: `tests/test_settings_diff.py` (Commit-Tests ergänzen)

- [ ] **Step 1: Commit-Tests ergänzen**

An `tests/test_settings_diff.py` anhängen:

```python
from unittest.mock import MagicMock
from src.settings_diff import commit_all, CommitResult


def _fake_client_reading(values_by_key: dict[str, Any]):
    """Erzeugt einen Fake-Client, der je nach Register-Key einen Read-Wert liefert."""
    client = MagicMock()

    def read_side_effect(reg):
        return values_by_key[reg.key]

    client.read.side_effect = read_side_effect
    client.write.return_value = None
    return client


def test_commit_writes_each_change(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg_a = by_key("hka_raumsoll_normal")
    reg_b = by_key("hka_heizkurve")
    store.stage(reg_a, 21.0, 22.0)
    store.stage(reg_b, 0.8, 0.9)

    client = _fake_client_reading({
        "hka_raumsoll_normal": 21.0,
        "hka_heizkurve": 0.8,
    })

    results = commit_all(store, client, force_external=False)

    assert [r.status for r in results] == ["ok", "ok"]
    assert client.write.call_count == 2
    assert store.is_empty()


def test_commit_skips_when_current_equals_new(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, 21.0, 22.0)

    # Navigator hat bereits auf 22.0 gestellt → Skip
    client = _fake_client_reading({"hka_raumsoll_normal": 22.0})

    results = commit_all(store, client, force_external=False)

    assert results[0].status == "skipped_equal"
    client.write.assert_not_called()


def test_commit_flags_external_change_without_force(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, 21.0, 22.0)

    # Navigator hat auf 21.5 geändert (weder old noch new) → external_change
    client = _fake_client_reading({"hka_raumsoll_normal": 21.5})

    results = commit_all(store, client, force_external=False)

    assert results[0].status == "external_change"
    client.write.assert_not_called()
    # Pending bleibt, damit User entscheiden kann
    assert not store.is_empty()


def test_commit_with_force_overrides_external(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, 21.0, 22.0)

    client = _fake_client_reading({"hka_raumsoll_normal": 21.5})
    results = commit_all(store, client, force_external=True)

    assert results[0].status == "ok"
    client.write.assert_called_once()


def test_commit_captures_write_error(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, 21.0, 22.0)

    client = _fake_client_reading({"hka_raumsoll_normal": 21.0})
    client.write.side_effect = RuntimeError("Timeout")

    results = commit_all(store, client, force_external=False)

    assert results[0].status == "error"
    assert "Timeout" in results[0].message
    # Pending bleibt bei Fehler
    assert not store.is_empty()


def test_commit_writes_audit_log(store, tmp_path, monkeypatch):
    monkeypatch.setattr("src.settings_diff.AUDIT_DIR", tmp_path)

    reg = by_key("hka_raumsoll_normal")
    store.stage(reg, 21.0, 22.0)

    client = _fake_client_reading({"hka_raumsoll_normal": 21.0})
    commit_all(store, client, force_external=False)

    audit_files = list(tmp_path.glob("writes_*.csv"))
    assert len(audit_files) == 1
    content = audit_files[0].read_text(encoding="utf-8")
    assert "hka_raumsoll_normal" in content
    assert "21.0" in content
    assert "22.0" in content
    assert "ok" in content
```

- [ ] **Step 2: Tests laufen lassen — fails erwartet**

Run: `pytest tests/test_settings_diff.py -v`
Expected: die neuen Tests schlagen fehl (`commit_all`/`CommitResult` nicht importierbar oder noch nicht implementiert).

- [ ] **Step 3: `commit_all` und Audit-Log in `src/settings_diff.py` ergänzen**

An `src/settings_diff.py` anhängen:

```python
def _audit_path() -> Path:
    today = datetime.now()
    AUDIT_DIR.mkdir(parents=True, exist_ok=True)
    return AUDIT_DIR / f"writes_{today.year:04d}-{today.month:02d}.csv"


def _append_audit(
    ts: datetime,
    reg: Register,
    old: Any,
    new: Any,
    status: str,
    message: str,
) -> None:
    path = _audit_path()
    is_new = not path.exists()
    with path.open("a", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        if is_new:
            w.writerow(
                ["timestamp", "register_key", "addr", "dtype", "old", "new", "status", "message"]
            )
        w.writerow(
            [ts.isoformat(timespec="seconds"), reg.key, reg.addr, reg.dtype, old, new, status, message]
        )


def commit_all(
    store: PendingStore,
    client,
    *,
    force_external: bool = False,
) -> list[CommitResult]:
    """Schreibt alle Pending-Changes. Entfernt erfolgreiche/übersprungene aus dem Store."""
    results: list[CommitResult] = []

    for pc in list(store.get_all()):
        reg = pc.register

        # Re-Read
        try:
            current = client.read(reg)
        except Exception as e:
            msg = f"Re-Read fehlgeschlagen: {e}"
            results.append(CommitResult(reg, pc.old_value, pc.new_value, "error", msg))
            _append_audit(datetime.now(), reg, pc.old_value, pc.new_value, "error", msg)
            continue

        # Skip wenn current == new
        if current == pc.new_value:
            results.append(
                CommitResult(reg, pc.old_value, pc.new_value, "skipped_equal",
                             "Wert entspricht bereits Ziel")
            )
            _append_audit(datetime.now(), reg, pc.old_value, pc.new_value,
                          "skipped_equal", "current==new")
            store.discard(reg.key)
            continue

        # External change erkannt
        if current != pc.old_value and not force_external:
            results.append(
                CommitResult(reg, pc.old_value, pc.new_value, "external_change",
                             f"Wert wurde extern geändert: {current}")
            )
            _append_audit(datetime.now(), reg, pc.old_value, pc.new_value,
                          "external_change", f"current={current}")
            # Pending bleibt stehen, User muss bestätigen
            continue

        # Tatsächlich schreiben
        try:
            client.write(reg, pc.new_value)
            results.append(CommitResult(reg, pc.old_value, pc.new_value, "ok"))
            _append_audit(datetime.now(), reg, pc.old_value, pc.new_value, "ok", "")
            store.discard(reg.key)
        except Exception as e:
            msg = str(e)
            results.append(CommitResult(reg, pc.old_value, pc.new_value, "error", msg))
            _append_audit(datetime.now(), reg, pc.old_value, pc.new_value, "error", msg)

    return results
```

- [ ] **Step 4: Tests laufen lassen**

Run: `pytest tests/test_settings_diff.py -v`
Expected: alle Tests passen.

- [ ] **Step 5: Gesamt-Testlauf**

Run: `pytest -v`
Expected: alle Tests passen.

---

## Task 8: Streamlit-App — Grundgerüst und Live-Panel

**Files:**
- Create: `app.py`

- [ ] **Step 1: Grundgerüst schreiben**

```python
# app.py
from __future__ import annotations

from datetime import datetime

import streamlit as st

from src.modbus_client import ModbusClient, ModbusError
from src.registers import readable, by_group


st.set_page_config(page_title="IDM WP Dashboard", layout="wide")

# --- Session State --------------------------------------------------

if "live_values" not in st.session_state:
    st.session_state.live_values = {}
if "last_live_read_ts" not in st.session_state:
    st.session_state.last_live_read_ts = None
if "connection_error" not in st.session_state:
    st.session_state.connection_error = None


# --- Modbus-Client (cache_resource) ---------------------------------

@st.cache_resource
def get_client() -> ModbusClient:
    return ModbusClient(host="192.168.178.29", port=502, unit=1, timeout=5.0)


def refresh_live() -> None:
    client = get_client()
    try:
        if client._client is None:
            client.connect()
        values = {}
        for reg in readable():
            try:
                values[reg.key] = client.read(reg)
            except ModbusError as e:
                values[reg.key] = None
        st.session_state.live_values = values
        st.session_state.last_live_read_ts = datetime.now()
        st.session_state.connection_error = None
    except ModbusError as e:
        st.session_state.connection_error = str(e)
        # Cache invalidieren, damit beim nächsten Mal neu verbunden wird
        get_client.clear()


# --- Header ---------------------------------------------------------

st.title("🔥 IDM Terra ML 6 Dashboard")

col_btn, col_ts, col_conn = st.columns([1, 2, 2])
with col_btn:
    if st.button("🔄 Jetzt abfragen", use_container_width=True):
        refresh_live()

with col_ts:
    ts = st.session_state.last_live_read_ts
    if ts is None:
        st.caption("Noch keine Abfrage")
    else:
        st.caption(f"Letzte Abfrage: {ts.strftime('%Y-%m-%d %H:%M:%S')}")

with col_conn:
    if st.session_state.connection_error:
        st.error(f"❌ {st.session_state.connection_error}")
    elif st.session_state.last_live_read_ts is not None:
        st.success("✅ Verbunden")

st.divider()


# --- Live-Übersicht -------------------------------------------------

st.header("📊 Live-Übersicht")

def _fmt(value, unit, options):
    if value is None:
        return "—"
    if options is not None and int(value) in options:
        return f"{options[int(value)]} ({int(value)})"
    if isinstance(value, float):
        return f"{value:.1f} {unit or ''}".strip()
    return f"{value} {unit or ''}".strip()


def _render_group(group_name: str):
    regs = [r for r in by_group(group_name) if r.access in ("R", "RW")]
    # Für die Live-Übersicht nur Read-relevante (auch RW darf sichtbar sein)
    if not regs:
        return
    st.subheader(group_name)
    cols = st.columns(min(4, len(regs)))
    values = st.session_state.live_values
    for i, reg in enumerate(regs):
        with cols[i % len(cols)]:
            st.metric(
                label=reg.label,
                value=_fmt(values.get(reg.key), reg.unit, reg.options),
            )


for group in ["Außen & System", "Wärmepumpe", "Speicher", "Heizkreis A", "PV/SG"]:
    _render_group(group)

st.divider()
```

- [ ] **Step 2: App starten — Rauchtest ohne echte WP**

Run: `streamlit run app.py`
Expected: Seite öffnet sich im Browser, Titel + Button sichtbar. Button-Klick versucht Verbindung → rote Error-Box wenn WP nicht erreichbar. Kacheln zeigen „—".

- [ ] **Step 3: Stoppen mit Ctrl+C**

---

## Task 9: Streamlit-App — Historie-Sektion

**Files:**
- Modify: `app.py` (Historie-Block ergänzen)

- [ ] **Step 1: Nach dem Live-Panel-Block in `app.py` ergänzen**

Vor dem letzten `st.divider()` einfügen bzw. nach dem Live-Panel:

```python
# --- Historie -------------------------------------------------------

import pandas as pd
import plotly.graph_objects as go
from datetime import date, timedelta

from src.history import load_month, load_range


st.header("📈 Historie")

zeitraum = st.radio(
    "Zeitraum",
    ["Heute", "Letzte 7 Tage", "Aktueller Monat", "Letzter Monat"],
    horizontal=True,
    key="zeitraum",
)

today = date.today()

if zeitraum == "Heute":
    df = load_range(today, today)
elif zeitraum == "Letzte 7 Tage":
    df = load_range(today - timedelta(days=6), today)
elif zeitraum == "Aktueller Monat":
    df = load_month(today)
else:  # Letzter Monat
    last = today.replace(day=1) - timedelta(days=1)
    df = load_month(last)


def _line_chart(title: str, df: pd.DataFrame, columns: list[tuple[str, str]]):
    """columns: [(spalten_name, legende_label), ...]"""
    available = [(c, l) for c, l in columns if c in df.columns]
    if df.empty or not available:
        st.info(f"{title}: keine Daten im Zeitraum.")
        return
    fig = go.Figure()
    for col, legend in available:
        fig.add_trace(go.Scatter(x=df.index, y=df[col], name=legend, mode="lines"))
    fig.update_layout(
        title=title,
        xaxis_title="Zeit",
        yaxis_title="°C" if "°C" in title or "Temp" in title else "",
        height=320,
        margin=dict(l=20, r=20, t=40, b=20),
    )
    st.plotly_chart(fig, use_container_width=True)


if df.empty:
    st.info("Keine Logs für den gewählten Zeitraum vorhanden.")
else:
    _line_chart(
        "Temperaturen",
        df,
        [
            ("at_aktuell", "Außentemp."),
            ("puffer", "Puffer"),
            ("vl_wp", "WP Vorlauf"),
            ("rl_wp", "WP Rücklauf"),
            ("hka_vl", "HKA Vorlauf"),
        ],
    )
    _line_chart(
        "Warmwasser",
        df,
        [("ww_oben", "WW oben"), ("ww_unten", "WW unten")],
    )

    # Verdichter: Ein/Aus + Tages-Laufzeit
    if "verdichter" in df.columns:
        fig = go.Figure()
        fig.add_trace(
            go.Scatter(
                x=df.index,
                y=df["verdichter"],
                name="Verdichter",
                mode="lines",
                line=dict(shape="hv"),
            )
        )
        fig.update_layout(title="Verdichter", height=260, margin=dict(l=20, r=20, t=40, b=20))
        st.plotly_chart(fig, use_container_width=True)

    _line_chart(
        "PV-Überschuss",
        df,
        [("pv_ueberschuss", "PV [W]")],
    )

st.divider()
```

- [ ] **Step 2: App starten und Historie prüfen**

Run: `streamlit run app.py`

Manuell:
- Zeitraum-Radio durchklicken.
- Wenn `logs/` leer: Info-Box „Keine Logs …" erscheint.
- Wenn `logs/wp_2026-04.csv` existiert: Charts zeigen Daten.

Stoppen mit Ctrl+C.

---

## Task 10: Streamlit-App — Settings-Formulare

**Files:**
- Modify: `app.py` (Settings-Block ergänzen)

- [ ] **Step 1: Helfer für Widget-Rendering oben in `app.py` ergänzen**

Direkt unterhalb der Imports aus `src.registers` einfügen:

```python
from src.registers import writable
from src.settings_diff import PendingStore
```

Und das PendingStore-State initialisieren (nach den anderen Session-State-Keys):

```python
if "pending_store" not in st.session_state:
    st.session_state.pending_store = PendingStore()
```

- [ ] **Step 2: Settings-Block nach dem Historie-Block einfügen**

```python
# --- Einstellungen --------------------------------------------------

st.header("⚙️ Einstellungen (Schreibzugriff)")

if not st.session_state.live_values:
    st.warning("Bitte erst Live-Daten über **🔄 Jetzt abfragen** einlesen, "
               "damit die aktuellen Werte als Basis dienen.")
else:
    store: PendingStore = st.session_state.pending_store
    live = st.session_state.live_values

    def _render_setting(reg):
        current = live.get(reg.key)
        if current is None:
            st.caption(f"{reg.label}: kein Live-Wert verfügbar")
            return

        widget_key = f"set_{reg.key}"

        if reg.dtype == "bool":
            # Coils: zwei Checkboxen (Wert + Bestätigung)
            new_value = st.checkbox(
                f"{reg.label} (aktuell: {current})",
                value=bool(current),
                key=widget_key,
            )
            confirm = st.checkbox(
                f"↳ Ich bin sicher: {reg.label}",
                key=f"{widget_key}_confirm",
            )
            if new_value != bool(current) and confirm:
                store.stage(reg, old_value=bool(current), new_value=new_value)
            elif new_value == bool(current):
                store.discard(reg.key)
            return

        if reg.options is not None:
            labels = {code: f"{code} — {name}" for code, name in reg.options.items()}
            keys_sorted = sorted(reg.options.keys())
            default_idx = keys_sorted.index(int(current)) if int(current) in keys_sorted else 0
            selected = st.selectbox(
                f"{reg.label} (aktuell: {labels.get(int(current), current)})",
                options=keys_sorted,
                format_func=lambda k: labels[k],
                index=default_idx,
                key=widget_key,
            )
            if selected != int(current):
                store.stage(reg, old_value=int(current), new_value=int(selected))
            else:
                store.discard(reg.key)
            return

        # Numerisch (float, uint, int)
        step = 0.1 if reg.dtype == "float" else 1
        fmt = "%.1f" if reg.dtype == "float" else "%d"
        new_value = st.number_input(
            f"{reg.label}{(' [' + reg.unit + ']') if reg.unit else ''} (aktuell: {current})",
            value=float(current) if reg.dtype == "float" else int(current),
            min_value=(float(reg.min) if reg.dtype == "float" else int(reg.min)) if reg.min is not None else None,
            max_value=(float(reg.max) if reg.dtype == "float" else int(reg.max)) if reg.max is not None else None,
            step=step,
            format=fmt,
            key=widget_key,
        )
        # Vergleich robust: numerisches Rundungsverhalten
        if reg.dtype == "float":
            changed = abs(float(new_value) - float(current)) > 1e-6
            typed_new = float(new_value)
        else:
            changed = int(new_value) != int(current)
            typed_new = int(new_value)
        if changed:
            store.stage(reg, old_value=current, new_value=typed_new)
        else:
            store.discard(reg.key)

    groups_ordered = ["System", "Heizkreis A", "Kühlen HK A", "Bivalenz/Solar", "Coils"]
    for group in groups_ordered:
        regs_in_group = [r for r in writable() if r.group == group]
        if not regs_in_group:
            continue
        with st.expander(f"📋 {group}", expanded=(group == "Heizkreis A")):
            for reg in regs_in_group:
                _render_setting(reg)

st.divider()
```

- [ ] **Step 3: App starten und Settings prüfen**

Run: `streamlit run app.py`

Manuell:
- „Jetzt abfragen" klicken (ggf. ohne WP: Werte bleiben None, Warnung erscheint).
- Expander öffnen/schließen, Werte ändern.
- Wenn WP nicht erreichbar: Werte sind `None`, Widgets werden durch Caption ersetzt.

Stoppen mit Ctrl+C.

---

## Task 11: Streamlit-App — Pending-Panel und Commit-Flow

**Files:**
- Modify: `app.py` (Pending-Panel + Commit-Logik)

- [ ] **Step 1: Am Ende von `app.py` ergänzen**

```python
# --- Pending-Panel --------------------------------------------------

from src.settings_diff import commit_all

store: PendingStore = st.session_state.pending_store

if not store.is_empty():
    st.header("📝 Anstehende Änderungen")

    pending = store.get_all()
    display_rows = [
        {"Parameter": pc.register.label, "Aktuell": pc.old_value, "Neu": pc.new_value}
        for pc in pending
    ]
    st.dataframe(display_rows, hide_index=True, use_container_width=True)

    # Einzelnes Verwerfen (eine Zeile pro Change, kein spaltiges Layout)
    for pc in pending:
        if st.button(f"✕ Verwerfen: {pc.register.label}", key=f"discard_{pc.register.key}"):
            store.discard(pc.register.key)
            st.rerun()

    # Bulk-Actions
    st.markdown("---")
    force_flag = st.checkbox(
        "Auch bei extern geänderten Werten überschreiben",
        key="force_external",
        value=False,
    )
    col_ok, col_cancel = st.columns(2)
    with col_ok:
        if st.button("✅ Alle übernehmen", type="primary", use_container_width=True):
            try:
                client = get_client()
                if client._client is None:
                    client.connect()
                results = commit_all(store, client, force_external=force_flag)
                st.session_state.last_commit_results = results
                # Live-Werte refreshen nach Write
                refresh_live()
                st.rerun()
            except ModbusError as e:
                st.error(f"Verbindungsfehler: {e}")
                get_client.clear()
    with col_cancel:
        if st.button("✖ Alle verwerfen", use_container_width=True):
            store.discard_all()
            st.rerun()


# --- Commit-Resultate (nach rerun sichtbar) ---

if "last_commit_results" in st.session_state and st.session_state.last_commit_results:
    st.header("📤 Commit-Resultate")
    for r in st.session_state.last_commit_results:
        icon = {
            "ok": "✅",
            "skipped_equal": "➖",
            "external_change": "⚠️",
            "error": "❌",
        }.get(r.status, "❓")
        label = f"{icon} **{r.register.label}**: {r.old_value} → {r.new_value}"
        if r.message:
            label += f" — _{r.message}_"
        st.markdown(label)
    if st.button("Resultate schließen"):
        st.session_state.last_commit_results = []
        st.rerun()
```

- [ ] **Step 2: Gesamt-Rauchtest**

Run: `streamlit run app.py`

Manuell (ohne echte WP möglich, mit Mock):
- Wenn WP erreichbar: Live-Werte holen, Raumsoll um 0.5 °C ändern → Pending-Panel erscheint → Übernehmen → Resultat „✅ geschrieben".
- Wenn WP nicht erreichbar: Error-Banner, Commit-Button zeigt Verbindungsfehler.

- [ ] **Step 3: Gesamt-Testlauf**

Run: `pytest -v`
Expected: alle Tests passen.

---

## Task 12: README und manueller Abschluss

**Files:**
- Create: `README_DASHBOARD.md`

- [ ] **Step 1: Kurze Anleitung schreiben**

```markdown
# Streamlit-Dashboard

Lokales Dashboard für IDM Terra ML 6 (Navigator 1.7).

## Setup

    pip install -e ".[dev]"

## Starten

    streamlit run app.py

Öffnet http://localhost:8501 im Browser.

## Bedienung

1. **Live-Daten**: Oben „🔄 Jetzt abfragen" klicken.
2. **Historie**: Zeitraum-Radio wählen; liest aus `logs/wp_YYYY-MM.csv`.
3. **Einstellungen**:
   - Expander öffnen, Werte anpassen.
   - Im Pending-Panel unten „✅ Alle übernehmen" oder „✖ Alle verwerfen".
   - Coils (z.B. Störung quittieren) brauchen zusätzliche Bestätigung.
4. **Audit-Log**: Alle Writes landen in `logs/writes_YYYY-MM.csv`.

## Tests

    pytest -v

## Sicherheit

- **Nur lokal** starten (kein `--server.address 0.0.0.0`).
- Schreibt **nur** Werte, die sich vom aktuellen Ist-Wert unterscheiden (EEPROM-Schutz).
- Warnt, wenn ein Wert zwischendurch extern geändert wurde.
```

- [ ] **Step 2: Manueller End-to-End-Test mit echter WP**

1. WP erreichbar (`192.168.178.29:502`).
2. `streamlit run app.py`
3. Live-Werte laden → prüfen: Außentemp., Puffer, WP-Modus plausibel.
4. Historie: Zeitraum „Aktueller Monat" → Charts erscheinen falls `logs/wp_2026-04.csv` vorhanden.
5. Einstellung: „Raumsoll Heizen Normal HK A" um 0.5 °C ändern → Pending-Panel → Übernehmen → Live-Refresh zeigt neuen Wert → Navigator-UI prüfen, Wert dort identisch.
6. `logs/writes_2026-04.csv` öffnen → Audit-Zeile vorhanden.

- [ ] **Step 3: Plan als erledigt markieren**

Done. Kein Git-Commit nötig (Repo ist kein Git-Repo).

---

## Scope / Out-of-Scope Recap

**Drin:** Live-Read, Historie (4 Charts, 4 Zeiträume), alle RW-Register + Coils (HK A), Batch-Commit, Audit-Log, Range-Check, EEPROM-Skip, Re-Read-Warnung.

**Draußen:** Netzwerk/Auth, Auto-Refresh, WW-Soll, Legionellenschutz, Zeitprogramme, HK B–G, UI-Tests.
