from __future__ import annotations

from datetime import date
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
        on_bad_lines="skip",
        engine="python",
    )
    if df.empty:
        return df
    df["timestamp"] = pd.to_datetime(df["timestamp"], errors="coerce")
    df = df.dropna(subset=["timestamp"])
    df = df.set_index("timestamp").sort_index()
    return df


def _load_month_impl(d: date) -> pd.DataFrame:
    """Liest eine Monats-CSV, gibt leeren DataFrame zurück wenn Datei fehlt."""
    return _read_csv(_month_file(d))


def _load_range_impl(frm: date, to: date) -> pd.DataFrame:
    """Liest alle Monatsdateien im Zeitraum [frm, to] und filtert auf die Tage."""
    if frm > to:
        frm, to = to, frm
    frames: list[pd.DataFrame] = []
    # Iteriere Monate
    cur = date(frm.year, frm.month, 1)
    end = date(to.year, to.month, 1)
    while cur <= end:
        df = _load_month_impl(cur)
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

    load_month = st.cache_data(ttl=300)(_load_month_impl)
    load_range = st.cache_data(ttl=300)(_load_range_impl)
except ImportError:
    # Fallback ohne Streamlit: Funktionen mit .clear() API
    class _NoCache:
        def __init__(self, fn):
            self._fn = fn

        def __call__(self, *args, **kwargs):
            return self._fn(*args, **kwargs)

        def clear(self):
            pass

    load_month = _NoCache(_load_month_impl)
    load_range = _NoCache(_load_range_impl)
