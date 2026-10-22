---
name: Architecture
description: Component layout, data flow, and invariants of the Tauri desktop app.
---

# Architektur

## Komponenten

```
React (desktop/src)                      Rust (desktop/src-tauri/src)
───────────────────                      ─────────────────────────────
App.tsx                                  commands.rs  ← #[tauri::command], dünn
  AppHeader / LiveOverview                 │
  HistoryPanel (uPlot)          invoke     ├─ state.rs   AppState: Config, Pending, Rate-Guard
  SettingsPanel / PendingPanel  ───────▶   │
  ConnectionDialog / Import                ├─ modbus/actor.rs  ModbusHandle → EIN Task besitzt den Socket
store/ (zustand)                 emit      │     └─ link.rs  Link: verbindet bei Bedarf, verwirft vergifteten Context
  useRegistry / useLive /       ◀───────   │          └─ conn.rs  ModbusConn: Timeout je Call, FC-Routing
  usePending / useConfig                   ├─ poller.rs  Poller (Intervall) + Recorder (Cache, DB, live:update)
ipc/bridge.ts  listen(…)                   ├─ pending.rs PendingStore + commit_all + RateGuard
ipc/bindings/  (ts-rs, generiert)          ├─ db/        rusqlite: migrate, samples, audit, import
                                           └─ registers.rs / codec.rs / value.rs / error.rs  (pur)
                                                   │
                                                   ▼  Modbus TCP 192.168.178.29:502, Unit 1
                                             IDM Navigator 1.7
```

## Datenfluss

1. **Live** — `Poller` tickt (Default 30 s, `MissedTickBehavior::Skip`) → `ModbusHandle::try_read_all` → Actor liest alle Register → `Recorder::record`: SQLite-Insert in `spawn_blocking`, Cache, Event `live:update`. „Jetzt abfragen" (`refresh_now`) nimmt denselben Weg.
2. **Historie** — Pull: `query_series(keys, from, to, bucket_s)` → `db/samples.rs` (roh oder gebuckelt, Lücken als `null`).
3. **Schreiben** — `stage_change` (alter Wert aus dem letzten Snapshot, nie aus der UI) → `commit_all` läuft als `Job::WithLink` **im Actor** → re-read → vergleichen → höchstens ein Write → Audit-Zeilen in SQLite → `pending:changed`, `commit:finished` → Live-Refresh. Details: [settings-flow.md](settings-flow.md).

## Events (Rust → React)

| Event | Payload | Wann |
|---|---|---|
| `live:update` | `Snapshot` | jeder Abruf mit ≥ 1 gelesenen Wert |
| `conn:status` | `ConnStatus` | nur bei Zustandswechsel (`unknown`/`connected`/`error`) |
| `poll:config` | `PollConfig` | Poller neu gestartet |
| `pending:changed` | `PendingChange[]` | Stage/Discard/Commit |
| `commit:progress` | `{index,total,key}` | je Änderung im Commit |
| `commit:finished` | `CommitResult[]` | Commit fertig |

## Invarianten

- **Ein Socket, ein Besitzer.** Nur der Actor-Task fasst `Link` an. Poll und Commit können sich nicht verschränken.
- **Jeder Modbus-Call hat einen Timeout** (inkl. Connect/DNS). Transport-/Timeout-Fehler vergiften die Verbindung; `Link` baut vor dem nächsten Job neu auf.
- **SQLite nur in `spawn_blocking`** über `Arc<Mutex<Db>>`; kein std-Mutex über ein `.await`.
- **Pfade:** DB `%APPDATA%\de.idm-control.app\idm.sqlite3`, Config `…\config.json` (atomar temp+rename), Log `%LOCALAPPDATA%\de.idm-control.app\logs\`. Nichts ins CWD.
- **Single-Instance:** zweiter Start fokussiert das erste Fenster (sonst doppelter Modbus-Traffic, zwei DB-Writer).
- `registers::validate()` läuft beim Start — eine kaputte Tabelle bricht sofort ab.
