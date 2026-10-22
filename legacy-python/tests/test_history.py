from __future__ import annotations

from datetime import date
from pathlib import Path

import pandas as pd
import pytest

from src.history import load_month, load_range, aggregate


FIXTURE_DIR = Path(__file__).parent / "fixtures"


def test_load_month_returns_dataframe(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    load_month.clear()
    df = load_month(date(2026, 4, 1))
    assert not df.empty
    assert "at_aktuell" in df.columns
    assert pd.api.types.is_datetime64_any_dtype(df.index)
    assert len(df) == 5


def test_load_month_missing_returns_empty(monkeypatch, tmp_path):
    monkeypatch.setattr("src.history.LOG_DIR", tmp_path)
    load_month.clear()
    df = load_month(date(2026, 1, 1))
    assert df.empty


def test_load_range_across_single_month(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    load_month.clear()
    load_range.clear()
    df = load_range(date(2026, 4, 16), date(2026, 4, 17))
    assert len(df) == 2
    assert df.index.min().date() == date(2026, 4, 16)
    assert df.index.max().date() == date(2026, 4, 17)


def test_aggregate_daily_mean(monkeypatch):
    monkeypatch.setattr("src.history.LOG_DIR", FIXTURE_DIR)
    load_month.clear()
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
    load_month.clear()
    df = load_month(date(2026, 5, 1))
    assert len(df) == 2
