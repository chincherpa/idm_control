---
name: Register System (Code Side)
description: How the static register table, groups, enum options and validation are structured in registers.rs.
---

# Registertabelle (Code-Seite)

Datei: [registers.rs](../desktop/src-tauri/src/registers.rs) · Doku: [../modbus_tcp_navigator.md](../modbus_tcp_navigator.md) · PDF: `pdf/Modbus TCP_Navigator 1.7_DE.pdf`

`REGISTERS` ist ein `static &[Register]` — 19 R + 21 RW, wortgetreu aus der Python-Tabelle plus `frischwasser_zapf` (1014). **`static`, nicht `const`:** ein const-Slice wird pro Verwendung neu materialisiert, Zeiger-Identität (`by_key`) ginge verloren.

```rust
pub struct Register {
    key, addr, dtype: DType /* Float|Uint|Int|Bool */, access: Access /* R|RW */,
    label, group, unit: Option<&str>, min/max: Option<f64>,
    options: Option<&'static [(u16, &str)]>,   // Enum, serialisiert als [[code, "Name"], …]
}
```

Alle Labels, Gruppennamen, Einheiten und Enum-Texte (Deutsch) leben nur hier; React holt sie per `get_registers()`.

## Gruppen

`LIVE_GROUPS`: Außen & System · Wärmepumpe · Speicher · Heizkreis A · PV/SG · Energie
`SETTINGS_GROUPS`: System · Heizkreis A · Kühlen HK A · Bivalenz/Solar · Coils

## Bekannte Gerätewahrheiten

- **1090 existiert nicht** (IllegalDataAddress) — WP-Betriebsart ist **1501**.
- **Betriebsart System = Holding 2000**, nicht 1005.
- **`sg_status` (1523)** liefert auf diesem Gerät IllegalDataAddress — Serie bleibt leer, Kachel zeigt „—".
- `ww_unten`, `rl_wp`, `pv_ueberschuss` existieren nicht. 1008 *ist* der WP-Rücklauf.

## `validate()`

Läuft beim App-Start: eindeutige Keys, keine Adressüberlappung (Float belegt 2 Adressen; Coils eigener Adressraum), `min ≤ max`, Enum nur bei `uint`, jede Gruppe im Layout.

## Neues Register

1. Eintrag in `REGISTERS` (`r(…)` für R, `rw(…)` für RW, ggf. `with_options`).
2. Gruppe muss in `LIVE_GROUPS`/`SETTINGS_GROUPS` stehen.
3. `cargo test` — Invarianten + ggf. eigener Adress-Test; die DB-Tabelle `register` wird beim Start automatisch geupsertet, Samples werden ab dann geloggt.
4. Für einen Chart: Key in [HistoryPanel.tsx](../desktop/src/components/history/HistoryPanel.tsx) ergänzen.
5. Vor dem ersten Einsatz mit `cargo run --example probe` gegen das Gerät prüfen.
