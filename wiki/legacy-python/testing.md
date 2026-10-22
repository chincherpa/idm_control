---
name: Testing
description: Test layout, fixtures, and what each test file covers.
---

# Testing

Run: `pytest` · Config: [pyproject.toml](../../legacy-python/pyproject.toml)

## Layout

```
tests/
├── conftest.py              # shared fixtures
├── fixtures/                # sample CSVs, register byte patterns
├── test_registers.py        # Register dataclass + lookup helpers
├── test_modbus_client.py    # encoding, connection, read/write via mock
├── test_history.py          # CSV load_month / load_range / aggregate
└── test_settings_diff.py    # PendingStore + commit_all state machine
```

## Mocking strategy

`src/modbus_client._make_tcp_client` is the single indirection point. Tests patch it to return a `MagicMock` that mimics pymodbus responses (`.registers`, `.bits`, `.isError()`).

## What is NOT covered by tests

- The Streamlit UI in [app.py](../../legacy-python/app.py) (no Streamlit test harness).
- Real device round-trip (verified manually; see [../CLAUDE.md](../../CLAUDE.md)).
- pymodbus version compatibility (see note in [modbus-layer.md](modbus-layer.md)).
