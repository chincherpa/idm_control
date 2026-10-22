# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Windows desktop app (**Tauri v2 + Rust + React/TypeScript + SQLite**) for an **IDM Terra ML 6 Complete** air-to-water heat pump (Luft-Wasser-Wärmepumpe, Split-System, ~6 kW, COP 3.47 @ A2/W35) controlled by an **IDM Navigator 1.7**, via Modbus TCP. The app lives in [desktop/](desktop/). The former Streamlit app is retired to [legacy-python/](legacy-python/) and kept only as a reference oracle.

The repo has two parallel knowledge bases — don't confuse them:

| Where | What |
|---|---|
| `wiki/` | **Code architecture** — modules, data flow, register system, write path. Start at [wiki/README.md](wiki/README.md). |
| `INDEX.md` + `00_*.md`…`07_*.md` | **Domain knowledge base** — heat pump operation, settings, troubleshooting (German). Content is AI-trained knowledge, not verified against the device except where noted. |

The `wiki/` is the authoritative, up-to-date source for how the code works — read it before making non-trivial changes rather than re-deriving architecture from scratch. This file covers only what the wiki doesn't: commands and a condensed orientation.

## Commands

```bash
cd desktop
pnpm install
pnpm tauri dev                 # app with HMR
pnpm tauri build               # NSIS installer → src-tauri/target/release/bundle/nsis/
pnpm vitest run                # frontend tests
pnpm exec tsc --noEmit

cd desktop/src-tauri
cargo test                     # all Rust tests; also regenerates desktop/src/ipc/bindings/*.ts (ts-rs)
cargo test --test commit_machine          # one integration file
cargo test --lib pending::tests::stage_new_change -- --exact   # one test
cargo clippy --all-targets -- -D warnings
cargo fmt

# Against the real device (deliberately only)
cargo run --example probe                       # read all registers as JSON
cargo run --example import_check -- ../../logs  # dry-run CSV import into in-memory DB
cargo run --example write_check -- <key> <current> <new> [db]   # ONE write via the commit machine
```

Legacy oracle (from repo root, so it keeps using root `logs/`): `pytest legacy-python/tests` · `streamlit run legacy-python/app.py`.

## Architecture

```
React (desktop/src)  ──invoke──▶  commands.rs ─ state.rs (AppState)
  zustand stores     ◀──emit───    ├─ modbus/actor.rs   ONE task owns the socket (ReadAll/ReadOne/Reconfigure/WithLink)
  ipc/bridge.ts                    │    └─ link.rs → conn.rs   reconnect after poisoning · timeout on every call
  uPlot charts                     ├─ poller.rs         interval poll → Recorder → SQLite + live:update
                                   ├─ pending.rs        PendingStore + commit_all (re-read → compare → ≤1 write → audit) + RateGuard
                                   ├─ db/               rusqlite: long/narrow `sample`, `audit`, migrations, CSV import
                                   └─ registers.rs · codec.rs · value.rs · error.rs   (pure)
```

Full data flow, events and invariants: [wiki/architecture.md](wiki/architecture.md). Each area has its own wiki page (modbus-layer, registers, settings-flow, data, frontend, testing).

Runtime paths: DB `%APPDATA%\de.idm-control.app\idm.sqlite3`, config `…\config.json`, log `%LOCALAPPDATA%\de.idm-control.app\logs\`. Nothing is written to the CWD.

## Modbus connection

| Parameter | Default (editable in the app) |
|---|---|
| Host | 192.168.178.29 |
| Port | 502 |
| Unit ID | 1 (1–247; 0 = broadcast is rejected) |
| Timeout | 5000 ms |
| Poll interval | 30 s |

Enable on device: `Navigator > Einstellungen > Gebäudeleittechnik > Modbus TCP = Ein`.

Register map reference: [modbus_tcp_navigator.md](modbus_tcp_navigator.md) and `pdf/Modbus TCP_Navigator 1.7_DE.pdf`. The code's register table ([desktop/src-tauri/src/registers.rs](desktop/src-tauri/src/registers.rs)) is the one actually verified against the device — the PDF and `modbus_tcp_navigator.md` contain some addresses that don't match reality (see caveats below).

## Hard-won caveats (verified against the real device)

- **FLOAT encoding is LOW-word first**: `regs = [lo, hi]`, e.g. 19.6 → `[0xCCCD, 0x419C]` (`codec.rs`; Python oracle: `struct.pack(">HH", regs[1], regs[0])`). Pinned by golden vectors and the mock-device tests. If a float read returns nonsense, check this first.
- **Read-back noise**: the Navigator returns a setpoint of 19.0 as 19.000019…. Float comparisons for commits use tolerance `1e-3` (`value.rs` `FLOAT_EPS`, mirrored in `desktop/src/lib/fields.ts`). A tighter tolerance stages needless writes.
- **Register 1090 does not exist** — returns Exception Code 2 (Illegal Data Address). WP-Betriebsart is at **1501**, not 1090.
- **"Betriebsart System" is holding register 2000**, not 1005 as some older docs state.
- **`sg_status` (1523) returns Illegal Data Address** on this device — expected, shown as „—".
- **Max ~300,000 write cycles per register** — never write in tight loops. All writes go through `pending.rs` `commit_all` inside the Modbus actor (re-read first, at most one write, audit row per outcome, max 10 writes/register/hour). Don't add write paths that bypass it.
- **tokio-modbus 0.17 has no request timeout** and a nested `Result<Result<T, ExceptionCode>, Error>`; both are handled only in `modbus/conn.rs` `guarded()`. A transport error poisons the `Context` — `Link` must reconnect.
- **Tauri v2**: `emit` needs `tauri::Emitter` in scope; JS plugin permissions live in `desktop/src-tauri/capabilities/default.json` (a missing entry fails silently at runtime). Pin `tauri` to 2.x (`cargo info` shows a 3.0 alpha).
- `desktop/src/ipc/bindings/` is generated by ts-rs during `cargo test` — don't edit by hand.
