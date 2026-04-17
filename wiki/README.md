---
name: Project Wiki — IDM Terra ML 6 Complete
description: Entry point for the project wiki. Links to architecture, modbus layer, dashboard, and the domain knowledge base.
---

# IDM WP — Project Wiki

Streamlit dashboard + Modbus TCP client for an **IDM Terra ML 6 Complete** air-to-water heat pump controlled by an **IDM Navigator 1.7**.

## Two parallel knowledge bases

| Where | What |
|---|---|
| [wiki/](./) (this dir) | **Code architecture** — modules, data flow, register system, dashboard |
| [../INDEX.md](../INDEX.md) | **Domain knowledge base** — heat pump operation, settings, troubleshooting |

## Wiki pages

- [architecture.md](architecture.md) — component layout and data flow
- [modbus-layer.md](modbus-layer.md) — ModbusClient, dtypes, word-swap conventions
- [registers.md](registers.md) — register map structure (code side)
- [dashboard.md](dashboard.md) — Streamlit app flow (Live / Historie / Einstellungen)
- [settings-flow.md](settings-flow.md) — pending-store → commit lifecycle
- [history-logging.md](history-logging.md) — CSV logging & caching
- [testing.md](testing.md) — test layout and fixtures
- [glossary.md](glossary.md) — DE/EN terms, Navigator menu names

## Quick orientation

- Entry point: [../app.py](../app.py) (Streamlit)
- Legacy monitor: [../monitor.py](../monitor.py) — terminal dashboard (pre-Streamlit)
- Register map (authoritative, code): [../src/registers.py](../src/registers.py)
- Register map (docs): [../modbus_tcp_navigator.md](../modbus_tcp_navigator.md)
- Device PDF: `pdf/Modbus TCP_Navigator 1.7_DE.pdf`
