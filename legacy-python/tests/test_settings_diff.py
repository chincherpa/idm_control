from __future__ import annotations

import pytest
from typing import Any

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
