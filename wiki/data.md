---
name: Data — SQLite, Polling, History, Import
description: SQLite schema and migrations, poller/recorder, history queries with bucketing, legacy CSV import, retention.
---

# Daten: SQLite, Poller, Historie, Import

Dateien: [db/](../desktop/src-tauri/src/db/) · [poller.rs](../desktop/src-tauri/src/poller.rs) · [config.rs](../desktop/src-tauri/src/config.rs)

## Schema (langes/schmales Modell)

```sql
register (id, key UNIQUE, addr, dtype)          -- beim Start aus REGISTERS geupsertet
sample   (register_id, ts, value REAL, PK(register_id, ts)) WITHOUT ROWID   -- bool als 0/1
poll_run (ts PK, ok_count, err_count, duration_ms)
audit    (id, ts, reg_key, addr, dtype, old_value, new_value, status, message, imported)
import_log (file UNIQUE, rows, imported_at)
```

- **Fehlgeschlagener Read = fehlende Zeile**, nicht NULL. So unterscheidet der Chart „nicht gelesen" von „0".
- `ts` = Unix-Sekunden UTC (Beginn des Abrufs). WAL, `synchronous = NORMAL`.
- Migrationen in [migrate.rs](../desktop/src-tauri/src/db/migrate.rs), versioniert über `schema_version`. v2: Audit-Dedup nur für `imported = 1`.

## Poller & Recorder

- `Poller::start(interval_s)`: `tokio::time::interval` + `MissedTickBehavior::Skip`, Stop über `CancellationToken` + Join. Intervalländerung = stoppen und neu starten.
- `Recorder::record(snapshot)`: Insert in `spawn_blocking`; nur Snapshots mit ≥ 1 Wert werden gecacht und als `live:update` gesendet (die UI behält bei Totalausfall die letzten Werte, der Status kommt über `conn:status`).

## Historie-Abfrage

`query_series(keys, from, to, bucket_s)`:
- `bucket_s = None` → Rohdaten; für Spannen > 2 Tage abgelehnt.
- Mit Bucket: `AVG`, für `verdichter` `SUM` (Port von `history.aggregate()`).
- Lücken > `gap_s` werden als `[ts, null]` markiert (`gap_s` = 3 × Poll-Intervall roh, 1,5 × Bucket aggregiert) → uPlot zeichnet eine Lücke.

Frontend-Zeiträume ([uplotData.ts](../desktop/src/lib/uplotData.ts) `rangeFor`): Heute roh · 7 Tage 300 s · Monat / Vormonat 3600 s.

## CSV-Import (Altdaten der Streamlit-App)

`import_legacy_csv(dir, dry_run)` — nutzergetriggert im Einstellungsdialog, nie automatisch:
- `wp_*.csv` → `sample`. `timestamp` = naive **Ortszeit** (Python `isoformat`), bei Zeitumstellung früheste Interpretation. Leere Zelle = fehlgeschlagener Read → keine Zeile. Unbekannte Spalten → Warnung. Falsche Spaltenzahl / kaputter Zeitstempel → `skipped`.
- `writes_*.csv` → `audit` (`imported = 1`).
- Eine Transaktion pro Datei; Dry-Run rollt zurück. `INSERT OR IGNORE` → idempotent.
- **Unter `logs/` wird nie etwas geändert.**

Prüfen ohne App-DB: `cargo run --example import_check -- ../../logs`.

## Aufbewahrung

`retentionDays` (Default 365) — beim App-Start werden ältere Samples/Poll-Runs gelöscht; manuell: `prune_samples`.
