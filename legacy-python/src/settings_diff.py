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
