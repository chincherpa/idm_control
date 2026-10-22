---
name: Modbus Layer
description: Wire level (tokio-modbus), codec, timeouts, error handling, connection poisoning, the actor and the probe.
---

# Modbus-Schicht

Dateien: [codec.rs](../desktop/src-tauri/src/codec.rs) · [modbus/conn.rs](../desktop/src-tauri/src/modbus/conn.rs) · [modbus/link.rs](../desktop/src-tauri/src/modbus/link.rs) · [modbus/actor.rs](../desktop/src-tauri/src/modbus/actor.rs) · [modbus/probe.rs](../desktop/src-tauri/src/modbus/probe.rs)

## Kodierung (verifiziert am Gerät, 2026-10-22)

- **Float = 2 Register, LOW-Word zuerst**: `regs = [lo, hi]`, `f32::from_bits(hi << 16 | lo)`. Beispiel 19.6 → `[0xCCCD, 0x419C]`.
- **int** = Zweierkomplement eines Words (`w as i16`), z. B. `0xFFF6` = −10 (Bivalenzpunkt).
- **Lese-Rauschen:** Der Navigator liefert gesetzte Sollwerte nicht bitgenau zurück (19.0 kam als 19.000019…). Deshalb vergleicht `RegValue::eq_for_commit` Floats mit Toleranz `1e-3`.

## Function-Code-Routing

| Bedingung | Call | FC |
|---|---|---|
| `dtype == Bool` lesen | `read_coils(addr, 1)` | 01 |
| `access == R` | `read_input_registers` | 04 |
| `access == RW` | `read_holding_registers` | 03 |
| Float schreiben | `write_multiple_registers(addr, [lo, hi])` | 16 |
| uint/int schreiben | `write_single_register` | 06 |
| bool schreiben | `write_single_coil` | 05 |

Adressen werden roh gesendet (kein ±1-Offset). Unit-ID über `Slave(unit)`; erlaubt 1–247 (0 = Broadcast wird abgelehnt: Writes ohne Antwort würden als Fehler gelten und wiederholt).

## tokio-modbus-Fallstricke (0.17)

1. **Kein eingebauter Timeout.** Jeder Call läuft durch `guarded()` mit `tokio::time::timeout`; `connect()` (inkl. DNS) ebenso. Ein Timeout beim Verbinden wird als `AppError::Connect` gemeldet.
2. **Doppeltes Result** `Result<Result<T, ExceptionCode>, Error>` — ausgepackt nur in `guarded()`. `ExceptionCode` → `AppError::Exception` (nicht fatal, z. B. `sg_status`@1523 = IllegalDataAddress); `Error` → `Transport`.
3. **Vergifteter Context.** Nach `Timeout`/`Transport`/`Connect` setzt `ModbusConn` `poisoned`; `read_all` markiert die restlichen Register ohne Roundtrip als fehlgeschlagen; `Link` verwirft die Verbindung vor dem nächsten Job.

## Actor

`ModbusHandle` (klonbar, im `AppState`) schickt `Job`s über `mpsc(8)` an genau einen Task:

- `ReadAll` — volle Tabelle, aktualisiert `ConnStatus` (Event nur bei Zustandswechsel).
- `ReadOne` — ein Register.
- `Reconfigure(ConnParams)` — neue Verbindungsdaten, Status → `unknown`.
- `WithLink(task)` — exklusiver Zugriff; der Task bekommt den `Link` per Move und gibt ihn zurück (so läuft der Commit).

Der Poller nutzt `try_read_all`: Ist die Queue voll, wird der Tick übersprungen.

## Probe

„Verbindung testen" öffnet einen **eigenen Wegwerf-Socket** (stört die Live-Verbindung nicht) und liest `at_aktuell`.

## Fehler

[error.rs](../desktop/src-tauri/src/error.rs): `AppError` mit deutschen Texten, serialisiert als `{ code, message }`. React verzweigt auf `code`, zeigt `message` wörtlich.
