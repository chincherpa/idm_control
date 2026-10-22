---
name: Modbus Layer
description: ModbusClient internals — FLOAT word ordering, signed-int conversion, write range checks, pymodbus quirks.
---

# Modbus Layer

File: [src/modbus_client.py](../../legacy-python/src/modbus_client.py)

## Connection

| Parameter | Value |
|---|---|
| Host | `192.168.178.29` |
| Port | `502` |
| Unit ID | `1` |
| Timeout | `5.0s` |

Enable Modbus on device: `Navigator > Einstellungen > Gebäudeleittechnik > Modbus TCP = Ein`.

## Function codes

| FC | Operation | Used for |
|---|---|---|
| 03 | Read Holding | Numeric R + RW registers (the code uses holding for everything numeric) |
| 04 | Read Input | (Defined in PDF for RO 1000-series; current client uses FC 03 for these — works on Navigator 1.7) |
| 06 | Write Single | uint/int single registers |
| 16 | Write Multiple | FLOAT (2 regs) |
| 01/05 | Coils | `dtype="bool"` action coils (3000+) |

## Data type encoding

### FLOAT (IEEE 754, 2 registers)

IDM docs say "Low-Word zuerst" but the code packs **big-endian, high-word-first**:

```python
# src/modbus_client.py — _registers_to_float
packed = struct.pack(">HH", regs[0], regs[1])  # regs[0] = hi
return struct.unpack(">f", packed)[0]
```

If a read returns nonsense, this is the first thing to check — verified working against Navigator 1.7 as of 2026-04-17.

### Signed UCHAR/WORD

`dtype="int"` uses two's-complement fold at `0x8000`:

```python
def _word_to_int(v): return v - 0x10000 if v >= 0x8000 else v
```

Used for `bivalenzpunkt_1/2` (range −20…+20 °C).

### BOOL coils

FC 01 (read) / FC 05 (write). All coils live at addresses 3000+ and represent actions (Störung quittieren, Anforderung Heizen, …), not continuous state.

## Write safety

`ModbusClient.write()` enforces:

1. **Access check** — raises `ValueError` if `reg.access != "RW"`.
2. **Range check** — `reg.min` / `reg.max` are enforced before send.
3. **dtype-correct encoding** — FLOAT → `write_registers`, uint/int → `write_register`, bool → `write_coil`.

Device-level constraint: **max 300 000 write cycles per register** — do not write in tight loops (see `CLAUDE.md`).

## pymodbus version note

This code targets **pymodbus 3.13** and passes the unit as `device_id=self.unit`. Earlier versions (≤ 3.6) used `slave=` — both the old plan doc in `docs/superpowers/plans/` and the device PDF still refer to "slave". If you downgrade pymodbus, rename `device_id` → `slave` in [src/modbus_client.py](../../legacy-python/src/modbus_client.py) and the test helper at [tests/test_modbus_client.py](../../legacy-python/tests/test_modbus_client.py).

## Testing

Tests mock `_make_tcp_client` to avoid real I/O:

- [tests/test_modbus_client.py](../../legacy-python/tests/test_modbus_client.py)
- [tests/conftest.py](../../legacy-python/tests/conftest.py)
