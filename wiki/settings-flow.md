---
name: Settings Write Flow
description: Pending store, commit state machine, audit and EEPROM protection of the write path.
---

# Schreibpfad: Pending → Commit → Audit

Dateien: [pending.rs](../desktop/src-tauri/src/pending.rs) · [commands.rs](../desktop/src-tauri/src/commands.rs) (`stage_change`, `commit_all`) · [db/audit.rs](../desktop/src-tauri/src/db/audit.rs) · UI: [SettingsPanel.tsx](../desktop/src/components/settings/SettingsPanel.tsx), [PendingPanel.tsx](../desktop/src/components/settings/PendingPanel.tsx), [lib/fields.ts](../desktop/src/lib/fields.ts)

**Warum so viel Zeremonie:** ca. 300.000 Schreibzyklen pro Register (EEPROM). Nichts darf in Schleifen oder doppelt schreiben.

## 1. Stagen (nur Rust hält den Zustand)

- UI-Feld hält seinen Entwurf lokal; bei Blur/Enter entscheidet `parseFieldInput`:
  leer/unlesbar → nichts · außerhalb min/max oder Nachkomma bei int → Fehlermeldung (kein stilles Klemmen) · gleich aktuellem Wert → `discard_change` · sonst `stage_change(key, RegValue)`.
- Coils: Schalter **plus** „↳ Ich bin sicher"; gestaged wird erst mit beidem.
- `stage_change` nimmt den **alten Wert aus dem letzten Snapshot**, prüft Typ/Bereich (`validate_write`). `old == new` entfernt einen bestehenden Eintrag.
- `PendingStore` = `IndexMap` (Reihenfolge stabil). Lebt nur im Speicher (App-Neustart verwirft Pending).

## 2. Commit — Zustandsmaschine

Läuft als `Job::WithLink` im Modbus-Actor; kein Poll kann zwischen Re-Read und Write.

```
validate_write fehlgeschlagen      → error ; BEHALTEN
current = read_one(reg)
  Err(e)                           → error("Re-Read fehlgeschlagen: {e}") ; BEHALTEN
current ≈ new                      → skipped_equal("Wert entspricht bereits Ziel") ; ENTFERNEN
current ≉ old && !force            → external_change("Wert wurde extern geändert: {current}") ; BEHALTEN
RateGuard voll                     → error("Schreiblimit erreicht: …") ; BEHALTEN
write_one(reg, new)
  Ok                               → ok ; ENTFERNEN
  Err(e)                           → error(e) ; BEHALTEN
```

- `≈` = `eq_for_commit`: Float-Toleranz `1e-3` (f32-Roundtrip und Navigator-Rauschen), sonst exakt.
- Entfernt wird nur, wenn der Eintrag noch auf genau diesem `new` steht — ein während des Commits neu gestagter Wert bleibt.
- **RateGuard:** max. 10 Writes pro Register und Stunde (gleitend, im Speicher).
- Meldungstexte sind zeichengleich zur Python-Version.

## 3. Audit

Jeder Ausgang erzeugt eine Zeile in `audit` (`ts, reg_key, addr, dtype, old_value, new_value, status, message`), Audit-Texte wie Python: `"current==new"`, `"current={current}"`, `""` bei ok. Live-Commits werden **immer** eingefügt; nur importierte Zeilen (`imported = 1`) sind dedupliziert. Abfrage: `query_audit(from, to, limit)`.

Nach dem Commit: `pending:changed`, `commit:finished`, Live-Refresh.

## Gegen das echte Gerät

`cargo run --example write_check -- <key> <ist> <neu> [db]` — ein einzelner Write über genau diese Maschine; bricht ohne Write ab, wenn der Ist-Wert nicht stimmt. Verifiziert 2026-10-22: `hka_raumsoll_eco` 19.0 → 19.5 → 19.0.
