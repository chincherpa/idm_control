from __future__ import annotations

import csv
from datetime import date, datetime
from pathlib import Path
from typing import Any, Mapping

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


def _fmt_csv(v: Any) -> str:
    if v is None:
        return ""
    if isinstance(v, bool):
        return "1" if v else "0"
    if isinstance(v, float):
        return f"{v:.3f}"
    return str(v)


def append_row(values: Mapping[str, Any], ts: datetime | None = None) -> Path:
    """Hängt eine Messzeile an die Monats-CSV an. Legt Verzeichnis + Header an,
    richtet sich bei vorhandener Datei nach deren Spaltenreihenfolge."""
    ts = ts or datetime.now()
    path = _month_file(ts.date())
    path.parent.mkdir(parents=True, exist_ok=True)

    row = {"timestamp": ts.isoformat(timespec="seconds")}
    row.update({k: _fmt_csv(v) for k, v in values.items()})

    if path.exists() and path.stat().st_size > 0:
        with path.open("r", encoding="utf-8") as f:
            header = f.readline().strip()
        cols = header.split(",") if header else ["timestamp", *sorted(values.keys())]
        with path.open("a", encoding="utf-8", newline="") as f:
            w = csv.DictWriter(f, fieldnames=cols, extrasaction="ignore")
            w.writerow({c: row.get(c, "") for c in cols})
    else:
        cols = ["timestamp", *sorted(values.keys())]
        with path.open("w", encoding="utf-8", newline="") as f:
            w = csv.DictWriter(f, fieldnames=cols)
            w.writeheader()
            w.writerow(row)

    print(f'{path = }')
    return path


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
