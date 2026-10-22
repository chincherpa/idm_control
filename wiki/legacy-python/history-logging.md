---
name: History & Logging
description: CSV monthly-file logging, load_month / load_range, Streamlit caching.
---

# History & Logging

File: [src/history.py](../../legacy-python/src/history.py) · Logs dir: `logs/` (gitignored)

## File layout

```
logs/
├── wp_2026-03.csv         # sample data, written by monitor.py
├── wp_2026-04.csv
└── writes_2026-04.csv     # audit trail (from settings_diff)
```

Monthly files keep each file bounded in size and allow cheap range queries.

## API

| Function | Behavior |
|---|---|
| `load_month(d: date)` | Returns DataFrame for that month's file (empty if missing). Cached 300s. |
| `load_range(frm, to)` | Concatenates monthly files, slices to day range. Swaps args if `frm > to`. Cached 300s. |
| `aggregate(df, freq)` | Resample helper. `verdichter` uses `sum`; everything else `mean`. |

## CSV schema (expected by plots)

Produced by the legacy `monitor.py` script. Columns currently consumed in [app.py](../../legacy-python/app.py):

- Always: `timestamp` (parsed to index)
- Temperatures: `at_aktuell`, `puffer`, `vl_wp`, `rl_wp`, `hka_vl`
- Warmwasser: `ww_oben`, `ww_unten`
- Status: `verdichter` (int 0/1, plotted as step)
- PV: `pv_ueberschuss` (Watt)

If the Streamlit app is the only writer going forward, a `refresh_live()` tick could append to the same file — currently it does not (read-only UI, no background logger).

## Caching semantics

`load_month` / `load_range` are decorated with `@st.cache_data(ttl=300)`. This means:

- The second call within 5 min is free.
- Edits to CSVs are **not** seen until TTL expires (or `load_month.clear()` is called).

Fallback `_NoCache` is used when `streamlit` is not importable (CLI / test context).

## Robustness

- `_read_csv` uses `on_bad_lines="skip"` + `engine="python"` — a single corrupt row does not break a whole month.
- `pd.to_datetime(errors="coerce")` + `dropna` drops unparseable timestamps silently.
- Missing files return an empty DataFrame rather than raising.

## Testing

[tests/test_history.py](../../legacy-python/tests/test_history.py) — uses `tmp_path` to materialize CSVs and asserts the range/aggregate behavior.
