---
name: Frontend
description: React/TypeScript structure — zustand stores, event bridge, components, uPlot charts, German UI strings.
---

# Frontend (React 19 + TypeScript + zustand + uPlot)

Verzeichnis: [../desktop/src/](../desktop/src/)

## Datenmodell: Push

Rust emittiert Events nach eigenem Zeitplan; es gibt nichts zu cachen oder zu invalidieren. Daher **zustand + Event-Bridge**, keine Query-Bibliothek.

- [ipc/bridge.ts](../desktop/src/ipc/bridge.ts) `initBridge()` — abonniert alle Events, holt **danach** den Ist-Zustand; aus [main.tsx](../desktop/src/main.tsx) vor dem ersten Render, bei HMR entsorgt.
- [ipc/commands.ts](../desktop/src/ipc/commands.ts) — typisierte `invoke`-Wrapper; Fehler sind `{ code, message }` (`errorMessage()`).
- [ipc/bindings/](../desktop/src/ipc/bindings/) — von ts-rs **generiert** (`cargo test` in `src-tauri`), nicht von Hand ändern.

Stores ([store/](../desktop/src/store/)): `useRegistry` (einmal beim Boot), `useLive` (Snapshot, Status, Poll-Config), `usePending` (Spiegel des Rust-Pending-Stores + Commit-Ergebnisse), `useConfig` (Config + Dialog offen). Kacheln abonnieren per Selector nur ihren eigenen Wert.

## Komponenten

```
App
├─ AppHeader          Jetzt abfragen · letzte Abfrage · Verbindungs-Badge · Auto-Poll + Intervall · ⚙
├─ LiveOverview       Gruppen → MetricTile (CSS-Grid auto-fill)
├─ HistoryPanel       Zeitraum-Tabs · Temperaturen · Warmwasser · Verdichter (gestuft) · Energie
├─ SettingsPanel      <details> je Gruppe → NumberField / EnumField / BoolField
├─ PendingPanel       Diff-Tabelle · ✕ je Zeile · Force · ✅ Alle übernehmen · ✖ Alle verwerfen
├─ CommitResultsPanel ✅ ➖ ⚠️ ❌
└─ ConnectionDialog   Host/Port/Unit/Timeout/Intervall/Aufbewahrung · Verbindung testen · ImportSection
```

## Reine Logik (mit Vitest getestet)

- [lib/format.ts](../desktop/src/lib/format.ts) `formatValue` — Port von `_fmt`: `null` → „—", Enum → „Automatik (1)", Float eine Nachkommastelle + Einheit, Bool „Ein/Aus".
- [lib/fields.ts](../desktop/src/lib/fields.ts) — `parseFieldInput`, `isChanged` (Toleranz wie Rust), `toRegValue` (Floats auf 2 Stellen), `fieldDisplay`.
- [lib/uplotData.ts](../desktop/src/lib/uplotData.ts) — `alignSeries` (`null` = Lücke, `undefined` = kein Punkt), `deltas` (Zählerstände → Zuwachs), `rangeFor`.

## Charts

[UPlotChart.tsx](../desktop/src/components/history/UPlotChart.tsx): eigener Wrapper (Create/Destroy, `setData`, `ResizeObserver`). Canvas statt SVG — ein Monat bei 30 s sind ~86k Punkte je Serie. Serienfarben aus CSS-Variablen in [theme.css](../desktop/src/theme.css) (`--series-1…5`, Primary `#00A8E8`, dunkles Theme). Achsen/Legende deutsch formatiert.

## Texte

Register-Labels, Einheiten, Enums und Fehlermeldungen kommen aus Rust. UI-Chrome steht in [lib/strings.ts](../desktop/src/lib/strings.ts).
