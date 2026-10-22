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


def test_coil_stoerung_quittieren():
    r = by_key("coil_stoerung_quittieren")
    assert r.addr == 3000
    assert r.dtype == "bool"
    assert r.access == "RW"
