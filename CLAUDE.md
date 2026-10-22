# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Streamlit dashboard + Modbus TCP client for an **IDM Terra ML 6 Complete** air-to-water heat pump (Luft-Wasser-Wärmepumpe, Split-System, ~6 kW, COP 3.47 @ A2/W35) controlled by an **IDM Navigator 1.7**.

The repo has two parallel knowledge bases — don't confuse them:

| Where | What |
|---|---|
| `wiki/` | **Code architecture** — modules, data flow, register system, dashboard. Start at [wiki/README.md](wiki/README.md). |
| `INDEX.md` + `00_*.md`…`07_*.md` | **Domain knowledge base** — heat pump operation, settings, troubleshooting (German). Content is AI-trained knowledge, not verified against the device except where noted. |

The `wiki/` is the authoritative, up-to-date source for how the code works — read it before making non-trivial changes rather than re-deriving architecture from scratch. This file covers only what the wiki doesn't: commands and a condensed orientation.

## Commands

```bash
# Setup
pip install -e ".[dev]"

# Run the dashboard (local only — never --server.address 0.0.0.0)
streamlit run app.py

# Tests
pytest                              # all tests
pytest tests/test_modbus_client.py  # single file
pytest tests/test_modbus_client.py::test_name -v   # single test
```

Dashboard opens at http://localhost:8501.

## Architecture

```
app.py (Streamlit: Live / Historie / Einstellungen)
  ├─ src/modbus_client.py  — pymodbus wrapper (FLOAT word-swap, signed-int, range-checked writes)
  ├─ src/registers.py      — Register dataclass, single source of truth for addr/dtype/limits/enums
  ├─ src/history.py        — logs/wp_YYYY-MM.csv loader, pandas, st.cache_data(ttl=300)
  └─ src/settings_diff.py  — PendingStore + commit_all: stage → re-read → diff → write → audit CSV
```

Full data-flow diagram and invariants: [wiki/architecture.md](wiki/architecture.md). Each module has its own wiki page (modbus-layer, registers, dashboard, settings-flow, history-logging, testing).

`monitor.py` (legacy terminal dashboard, pre-Streamlit) referenced in some wiki pages no longer exists in the tree — treat those references as historical; `app.py` is the only entry point now. `logs/*.csv` is otherwise the only remaining artifact of it (sample data + expected schema).

## Modbus connection

| Parameter | Value |
|---|---|
| Host | 192.168.178.29 |
| Port | 502 |
| Unit ID | 1 |
| Timeout | 5.0s |

Enable on device: `Navigator > Einstellungen > Gebäudeleittechnik > Modbus TCP = Ein`.

Register map reference: [modbus_tcp_navigator.md](modbus_tcp_navigator.md) and `pdf/Modbus TCP_Navigator 1.7_DE.pdf`. The code's register table ([src/registers.py](src/registers.py)) is the one actually verified against the device — the PDF and `modbus_tcp_navigator.md` contain some addresses that don't match reality (see caveats below).

## Hard-won caveats (verified against the real device, 2026-04-17)

- **FLOAT encoding**: despite IDM docs saying "Low-Word zuerst", the code packs big-endian high-word-first (`struct.pack(">HH", regs[0], regs[1])`). If a float read returns nonsense, check this first.
- **Register 1090 does not exist** — returns Exception Code 2 (Illegal Data Address). WP-Betriebsart is at **1501**, not 1090.
- **"Betriebsart System" is holding register 2000**, not 1005 as some older docs state.
- **Max ~300,000 write cycles per register** — never write in tight loops. `settings_diff.py`'s pending/commit flow exists specifically to batch and gate writes against this.
- **pymodbus 3.13** is targeted; the client passes `device_id=` (older pymodbus used `slave=`). If downgrading pymodbus, rename this in `src/modbus_client.py` and `tests/test_modbus_client.py`.
