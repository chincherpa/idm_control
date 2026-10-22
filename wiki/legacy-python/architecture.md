---
name: Architecture
description: Component layout, data flow, and module responsibilities for the IDM WP dashboard.
---

# Architecture

## Component map

```
                    ┌─────────────────────┐
                    │     app.py          │   Streamlit UI
                    │  (Live / Historie / │   session_state, cache_resource
                    │   Einstellungen)    │
                    └──────────┬──────────┘
                               │
          ┌────────────────────┼────────────────────┐
          ▼                    ▼                    ▼
  ┌───────────────┐   ┌────────────────┐   ┌───────────────┐
  │ modbus_client │   │   history      │   │ settings_diff │
  │ (pymodbus)    │   │  (pandas CSV)  │   │ PendingStore  │
  └──────┬────────┘   └────────┬───────┘   └──────┬────────┘
         │                     │                  │
         ▼                     ▼                  ▼
  ┌───────────────┐     ┌────────────┐    ┌─────────────────┐
  │  registers.py │     │  logs/*.csv│    │ logs/writes_*.csv│
  │  Register     │     │  (monthly) │    │  (audit trail)  │
  │  dataclass    │     └────────────┘    └─────────────────┘
  └───────┬───────┘
          ▼
  ┌──────────────────┐
  │  Navigator 1.7   │    Modbus TCP
  │ 192.168.178.29   │    Port 502, Unit 1
  └──────────────────┘
```

## Module responsibilities

| Module | Responsibility |
|---|---|
| [src/registers.py](../../legacy-python/src/registers.py) | `Register` dataclass + lookup tables. Single source of truth for addresses, dtypes, limits, enum options. |
| [src/modbus_client.py](../../legacy-python/src/modbus_client.py) | pymodbus wrapper. FLOAT word-swap, UCHAR/WORD signed conversion, range checks on write. |
| [src/history.py](../../legacy-python/src/history.py) | CSV monthly-file loader. Streamlit-cached (ttl=300). Aggregation helper. |
| [src/settings_diff.py](../../legacy-python/src/settings_diff.py) | `PendingStore`, `commit_all`. Re-read before write, detect external changes, append audit CSV. |
| [app.py](../../legacy-python/app.py) | UI composition. Three sections: Live-Übersicht, Historie, Einstellungen + Pending-Panel. |
| `monitor.py` (nicht mehr im Repo) | Terminal dashboard (legacy / alternate UI), writes `logs/wp_YYYY-MM.csv`. |

## Data flow — three lanes

**1. Live read (on button click)**
- `refresh_live()` in [app.py:38](../../legacy-python/app.py#L38)
- Iterates `readable()` → `ModbusClient.read()` per register
- Stores results in `st.session_state.live_values`

**2. Historie (from CSV)**
- `load_month` / `load_range` cached at 300s TTL
- Streamlit plots via Plotly

**3. Settings write (two-phase)**
- User edits widget → `PendingStore.stage()`
- Commit → re-read current → compare against `old_value` → write if unchanged externally → append to audit CSV
- See [settings-flow.md](settings-flow.md)

## Key invariants

- **`readable()`** returns all R + RW registers (live panel shows both).
- **`writable()`** returns only RW.
- ModbusClient **must be connected** before `read()`/`write()` — errors raise `ModbusError`.
- Streamlit's `@cache_resource` keeps one `ModbusClient` alive per session; `get_client.clear()` tears it down on error.
