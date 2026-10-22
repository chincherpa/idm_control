---
name: Register System (Code Side)
description: How Register dataclass, groups, enum options, and lookup helpers are structured.
---

# Register System (Code Side)

File: [src/registers.py](../../legacy-python/src/registers.py) · Reference PDF: `pdf/Modbus TCP_Navigator 1.7_DE.pdf` · Cross-doc: [../modbus_tcp_navigator.md](../../modbus_tcp_navigator.md)

## Register dataclass

```python
@dataclass(frozen=True)
class Register:
    key: str                      # stable identifier, used as dict key in live_values
    addr: int                     # Modbus address
    dtype: "float"|"uint"|"int"|"bool"
    access: "R" | "RW"
    label: str                    # German UI label
    group: str                    # UI grouping (also used by by_group())
    unit: str | None = None       # "°C", "kWh", "kW", ...
    min: float | None = None      # write clamp
    max: float | None = None
    options: dict[int,str] | None = None  # enum → label
```

## Groups (UI ordering)

Live panel renders in this order:

1. **Außen & System** — `at_aktuell`, `at_gemittelt`
2. **Wärmepumpe** — VL, Luftansaug, Luft-WT, Heißgas, `wp_modus`, Störung, Verdichter
3. **Speicher** — Puffer (1008), WW oben
4. **Heizkreis A** — VL Ist, Raumtemp, Status
5. **PV/SG** — SG-Status
6. (Energie — read-only totals; currently not rendered by `_render_group`)

Settings panel renders:

1. **System** (2000)
2. **Heizkreis A** (2002, 2016, 2030, 2044, 2058, 2072)
3. **Kühlen HK A** (2086, 2100, 2114, 2128)
4. **Bivalenz/Solar** (2142–2152)
5. **Coils** (3000–3003)

## Enum tables

Defined as module-level constants, attached via `options=`:

| Table | Registers |
|---|---|
| `_BETRIEBSART_SYSTEM` (0–3) | 2000 |
| `_BETRIEBSART_HK` (0–4) | 2002 |
| `_WP_MODUS` (0,1,2,4,8) | 1501 |
| `_SOLAR_MODUS` (0–4) | 2150 |

Note `_WP_MODUS` is **not contiguous** (bit-flag-ish). UI sorts keys but gaps are fine.

## Lookup helpers

| Function | Returns |
|---|---|
| `by_key(key)` | single Register, KeyError if unknown |
| `by_group(group)` | list for UI column grouping |
| `readable()` | all R + RW |
| `writable()` | only RW |
| `ALL_REGISTERS` | flat list (read + write) |

## Known caveats

From [../CLAUDE.md](../../CLAUDE.md):

> Die ältere Tabelle enthielt Adressen (1005, 1052, 1090, 74) die entweder nicht existieren oder anders belegt sind. Das Mapping in [src/registers.py](../../legacy-python/src/registers.py) übernimmt diese Fehler teilweise — vor Verwendung prüfen.

Specifically:
- Reading `1090` returns **Exception Code 2 (Illegal Data Address)** — WP-Betriebsart is at **1501**.
- "Betriebsart System" in the menu is the **holding** register **2000**, not 1005.

## Adding a new register

1. Append to `_READ_REGISTERS` or `_WRITE_REGISTERS` with the correct group.
2. If enum: define the `_FOO_MODUS` dict above.
3. Add to `_line_chart` calls in [app.py](../../legacy-python/app.py) if you want it on a historie plot (requires CSV logger to capture the key too — see [history-logging.md](history-logging.md)).
4. Write a test in [tests/test_registers.py](../../legacy-python/tests/test_registers.py) asserting the address.
