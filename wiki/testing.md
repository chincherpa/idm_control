---
name: Testing
description: Test layout for Rust and frontend, the in-process Modbus mock device, and the tools for checking against the real device.
---

# Tests

## Befehle

```bash
cd desktop/src-tauri
cargo test                                  # alles (erzeugt auch ipc/bindings/*.ts)
cargo test --test commit_machine            # eine Integrationsdatei
cargo clippy --all-targets -- -D warnings
cargo fmt --check

cd desktop
pnpm vitest run
pnpm exec tsc --noEmit
```

## Rust

| Wo | Was |
|---|---|
| `#[cfg(test)]` in `registers.rs`, `codec.rs`, `value.rs`, `config.rs`, `error.rs`, `pending.rs`, `modbus/conn.rs`, `db/*.rs` | pure Logik; DB auf `:memory:` mit echter Migration |
| [tests/common/mod.rs](../desktop/src-tauri/tests/common/mod.rs) | **Mock-Gerät**: echter Modbus-TCP-Server (tokio-modbus `tcp-server`) auf `127.0.0.1:0`, HashMaps für Input/Holding/Coils, unbekannte Adresse → IllegalDataAddress, Request-Log (FC, Adresse, Words), `set_hang(true)` simuliert Kabelziehen, `spawn_black_hole()` für Timeouts |
| [tests/modbus_io.rs](../desktop/src-tauri/tests/modbus_io.rs) | Port der Python-Client-Tests + FC-Assertions, Timeout, Vergiftung, Probe |
| [tests/actor.rs](../desktop/src-tauri/tests/actor.rs) | Actor, Selbstheilung nach Hang, Reconfigure, Poller → DB + Events |
| [tests/commit_machine.rs](../desktop/src-tauri/tests/commit_machine.rs) | alle Commit-Ausgänge gegen geskriptetes `FakeIo` **inkl. Store-Retention**, Rate-Guard, Re-Stage während Commit, plus ein Lauf gegen das Mock-Gerät (pinnt FC03 + FC16 und `[lo, hi]`) |
| `tests/fixtures/` | CSV im Format der Streamlit-Logs für den Importer |

Codec-Golden-Vektoren stammen aus echten Gerätewerten; `proptest` prüft den Float-Roundtrip über alle endlichen f32.

## Frontend

Vitest ohne DOM, nur reine Logik: `lib/format.test.ts`, `lib/fields.test.ts`, `lib/uplotData.test.ts`. Kein E2E.

## Gegen das echte Gerät (nur bewusst ausführen)

| Werkzeug | Wirkung |
|---|---|
| `cargo run --example probe` | liest alle Register, JSON-Ausgabe (nur Lesen) |
| `cargo run --example import_check -- ../../logs` | Import in In-Memory-DB, Zahlen prüfen |
| `cargo run --example write_check -- <key> <ist> <neu> [db]` | **ein Write** über die Commit-Maschine |

Differenztest gegen die Python-Referenz: `probe` und ein Python-Read aller Register kurz nacheinander, Werte auf 3 Nachkommastellen vergleichen (Python-Suite: `pytest legacy-python/tests`).
