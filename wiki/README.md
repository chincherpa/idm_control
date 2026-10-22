---
name: Project Wiki — IDM Terra ML 6 Complete
description: Entry point for the project wiki. Links to architecture, modbus layer, data, write path, frontend and the domain knowledge base.
---

# IDM WP — Project Wiki

Windows-Desktop-App (**Tauri v2 + Rust + React/TypeScript + SQLite**) für eine **IDM Terra ML 6 Complete** Luft-Wasser-Wärmepumpe mit **IDM Navigator 1.7**, angebunden per Modbus TCP. Code: [../desktop/](../desktop/).

## Zwei parallele Wissensbasen

| Wo | Was |
|---|---|
| [wiki/](./) (hier) | **Code-Architektur** — Module, Datenfluss, Register, Schreibpfad |
| [../INDEX.md](../INDEX.md) | **Domänenwissen** — Betrieb, Einstellungen, Fehlersuche der Wärmepumpe |

## Seiten

- [architecture.md](architecture.md) — Komponenten, Datenfluss, Invarianten
- [modbus-layer.md](modbus-layer.md) — Drahtebene, Codec, Timeouts, Actor, Selbstheilung
- [registers.md](registers.md) — Registertabelle (Code-Seite), neues Register hinzufügen
- [settings-flow.md](settings-flow.md) — Pending-Store → Commit-Maschine → Audit, EEPROM-Schutz
- [data.md](data.md) — SQLite-Schema, Poller, Historie-Abfragen, CSV-Import
- [frontend.md](frontend.md) — React-Stores, Event-Bridge, Komponenten, Charts
- [testing.md](testing.md) — Testaufbau, Mock-Gerät, Werkzeuge gegen das echte Gerät
- [glossary.md](glossary.md) — DE/EN-Begriffe, Navigator-Menünamen
- [legacy-python/](legacy-python/README.md) — Doku der stillgelegten Streamlit-App

## Schnellorientierung

- Einstieg Rust: [../desktop/src-tauri/src/lib.rs](../desktop/src-tauri/src/lib.rs) (`setup`, Command-Liste)
- Einstieg React: [../desktop/src/main.tsx](../desktop/src/main.tsx) → [App.tsx](../desktop/src/App.tsx)
- Registertabelle (maßgeblich, gegen Gerät verifiziert): [../desktop/src-tauri/src/registers.rs](../desktop/src-tauri/src/registers.rs)
- Register-Doku: [../modbus_tcp_navigator.md](../modbus_tcp_navigator.md) · Geräte-PDF: `pdf/Modbus TCP_Navigator 1.7_DE.pdf`
- Referenz-Oracle: [../legacy-python/](../legacy-python/) (Streamlit-App, nur noch zum Gegenprüfen)
