---
name: Streamlit Dashboard
description: Flow of the app.py dashboard — Live, Historie, Einstellungen, Pending-Panel.
---

# Streamlit Dashboard

File: [app.py](../../legacy-python/app.py) · Run: `streamlit run app.py`

## Page layout

```
┌─ Header ──────────────────────────────────────────────┐
│ [🔄 Jetzt abfragen]  Letzte Abfrage: …  ✅ Verbunden │
├─ 📊 Live-Übersicht ───────────────────────────────────┤
│   by_group() → st.metric grid, 4 columns              │
├─ 📈 Historie ─────────────────────────────────────────┤
│   Radio: Heute / 7 Tage / akt. Monat / letzter Monat  │
│   Plotly charts (Temp, WW, Verdichter, PV)            │
├─ ⚙️ Einstellungen ────────────────────────────────────┤
│   Expanders per group → widgets → PendingStore.stage  │
├─ 📝 Anstehende Änderungen ────────────────────────────┤
│   Diff table + [✅ Alle übernehmen] / [✖ Verwerfen]  │
└─ 📤 Commit-Resultate (after write) ───────────────────┘
```

## Session state keys

| Key | Type | Purpose |
|---|---|---|
| `live_values` | `dict[str, Any]` | Last read values per register key |
| `last_live_read_ts` | `datetime \| None` | Timestamp for header |
| `connection_error` | `str \| None` | Header error message |
| `pending_store` | `PendingStore` | Staged writes (session-scoped) |
| `last_commit_results` | `list[CommitResult]` | Shown after a commit rerun |

## Client lifecycle

`get_client()` is `@st.cache_resource` — one `ModbusClient` per Streamlit session.

On error, `get_client.clear()` tears down the cached client so the next refresh reconnects.

## Widget types (settings)

| reg.dtype / options | Widget |
|---|---|
| `bool` | Checkbox + confirm checkbox (two-step) |
| `options is not None` | Selectbox (enum label + code) |
| `float` | Number input, step 0.1 |
| `uint` / `int` | Number input, step 1 |

Float comparison uses `abs(new - current) > 1e-6` to avoid staging changes caused by display rounding.

## Historie data contract

Charts expect these CSV columns (from `monitor.py` legacy logger):

- `at_aktuell`, `puffer`, `vl_wp`, `rl_wp`, `hka_vl`
- `ww_oben`, `ww_unten`
- `verdichter` (0/1, step plot)
- `pv_ueberschuss`

If a column is missing, `_line_chart` shows an info box instead of the chart — no crash.

## Known UX notes

- Settings panel shows a warning until first live-read, because widgets need `current` as their default.
- Pending changes persist across Streamlit reruns (they live in `session_state`) but not across browser reloads.
- After `commit_all`, `refresh_live()` is called automatically to update displayed values.
