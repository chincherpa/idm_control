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
