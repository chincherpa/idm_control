# Navigator 1.7 – Schritt-für-Schritt Einstellungsanleitung

> Basis: IDM Terra ML 6 Complete | Software N1.7ML1 | Istzustand Screenshots 07.04.2026  
> Reihenfolge = Priorität. Änderungen 1 und 2 zuerst, dann 24h beobachten.

---

## Navigation – Grundprinzip

**Startbildschirm** hat 6 Kacheln (2×3):

```
[Betriebsarten]  [Temperaturen]  [Zeitprogramme]
[Smart Grid    ]  [Info        ]  [Einstellungen]
```

- Joystick/Rad: auf/ab = navigieren, **enter** = auswählen oder Wert ändern
- Wert ändern: enter drücken → Wert blinkt → drehen → enter zum Speichern
- **zurück** = eine Ebene rauf, ohne zu speichern

**Fachmann-Menü** (Einstellungen, Schraubenschlüssel-Kachel unten rechts):  
→ PIN erforderlich – vom Installateur vergeben. Werkseinstellung Navigator 1.7: **0000**

---

## 🔴 Aktion 1: Puffer auf Witterungsführung umstellen

**Problem:** Puffer-Sollwert steht auf **Fixwert 40°C** – die WP heizt immer auf 40°C, auch wenn draußen 12°C sind. Das ist der größte COP-Killer.

**Weg:** Startbildschirm → `Einstellungen` (PIN) → `Speicher`

**Schritte:**
1. Startbildschirm → **Einstellungen** (Schraubenschlüssel, unten rechts) → PIN eingeben
2. Im Einstellungen-Menü nach unten scrollen → **Speicher** → enter
3. Cursor auf **`Ext. Anst. Heizen`** navigieren (aktuell: `Fixwert`)
4. **enter** drücken → Wert blinkt → drehen bis **`Heizkurve`** (oder `Kennlinie`, je nach FW-Version) → enter
5. **zurück** × 2 → Änderung ist gespeichert

**Vorher / Nachher:**

| Parameter | Vorher | Nachher |
|---|---|---|
| Ext. Anst. Heizen | Fixwert | Heizkurve |
| Ext. Heiztemp. | 40°C | *(irrelevant, wird durch Heizkurve ersetzt)* |

**Was passiert danach:** Der Puffer-Sollwert folgt jetzt der Heizkurve von Heizkreis A (aktuell 0,55). Bei 10°C Außentemperatur sinkt der Sollwert auf ca. 30–33°C statt 40°C. COP-Gewinn erwartet: **+0,3 bis +0,8**.

> ⚠️ **Direkt danach Aktion 3a (Max-VL anpassen) und Aktion 3b (Heizkurve beobachten) durchführen.**

---

## ~~Aktion 2: Legionellenschutz aktivieren~~ – entfällt ✅

**Bewertung:** Die Anlage nutzt eine **Frischwasserstation** (bedarfsgeführter Wärmetauscher, kein Speicher). Es gibt kein stehendes Warmwasser. Die DVGW W 551 gilt für Einfamilienhäuser mit Frischwasserstation nicht. Legionellenschutz auf `Keine` ist korrekt und muss nicht geändert werden.

---

## 🟡 Aktion 3a: Max. Vorlauftemperatur auf 45–48°C anheben (nach Aktion 1)

**Warum:** Das System hat einen **Kermi Basic-50 Badheizkörper (1770×450mm)** im OG-Bad auf demselben ungeregelten Heizkreis A wie alle FBH-Kreise. Dieser Flachheizkörper liefert bei 40°C VL nur ~100 W – für ein KfW85-Bad an Auslegungstagen (~150–200 W Bedarf) zu wenig. Erst ab 45–48°C VL ist der Raum sicher warm.

**Weg:** Startbildschirm → `Einstellungen` (PIN) → `Heizkreise` → `Heizkreis A`

**Schritte:**
1. Einstellungen (PIN) → **Heizkreise** → **Heizkreis A** → enter
2. Cursor auf **`Max. Vorlauftemperatur`** (aktuell: 40°C)
3. enter → drehen auf **`45°C`** (konservativ) oder **`48°C`** (empfohlen) → enter

**Vorher / Nachher:**

| Parameter | Aktuell | Empfehlung |
|---|---|---|
| Max. Vorlauftemperatur | 40°C | **45–48°C** |
| Min. Vorlauftemperatur | 20°C | 20°C ✓ |

> Die FBH-Kreise bekommen an sehr kalten Tagen etwas mehr Temperatur als optimal – das ist bei einem gemischten System ohne Mischventil unvermeidbar und für FBH unkritisch.

---

## 🟡 Aktion 3b: Heizkurve beobachten (nach Aktion 1)

**Problem:** Heizkurve 0,55 könnte für ein KfW85-Gebäude leicht zu steil sein – aber erst nach der Umstellung auf Witterungsführung beurteilen.

**Heizsystem-Übersicht (alle an HK A, ohne Mischventil):**

| Kreis | Typ | VL-Bedarf –12°C |
|---|---|---|
| Keller: 2× FBH | Fußbodenheizung | ~30–35°C |
| EG: 3× FBH | Fußbodenheizung | ~30–35°C |
| OG: 2× Wandheizung | Wandheizung | ~33–38°C |
| OG: Bad-HK | Kermi Basic-50 1770×450 | ~45–48°C ← **limitierend** |
| DG: Heizkörper | WP-geeignet (2015), aktuell aus | unkritisch |

Der Bad-HK bestimmt das Temperaturniveau des gesamten Heizkreises. Deshalb: Heizkurve **nicht unter 0,50** absenken.

**Weg:** Startbildschirm → `Temperaturen` → `Heizkreis A`

**Istzustand:**
- Heizkurve: **0,55**
- Parallelverschiebung: **0 K**
- Heizgrenze: **15°C**

**Vorgehen:**

1. Startbildschirm → **Temperaturen** → **Heizkreis A** → enter
2. Cursor auf **`Heizkurve`**
3. Erste Absenkung nach 1–2 Wochen Beobachtung: **0,55 → 0,50**
4. Dabei prüfen: Bad OG und alle anderen Räume noch warm?
   - Ja → bei 0,50 belassen (Zielwert für dieses System)
   - Nein → zurück auf 0,55, stattdessen Parallelverschiebung –1 K prüfen
5. **Nicht unter 0,50** gehen solange der Bad-HK ohne Mischventil im selben Kreis hängt

**Wann ist die Kurve richtig:**  
Bei –12°C: Bad OG warm, alle FBH-Räume warm, aber nicht überhitzt. Bei +10°C: Puffer-Sollwert ≈ 30–33°C.

---

## 🟡 Aktion 4: Max. Kompressorleistung prüfen

**Problem:** `max. Leistung Heizen: 80%` – Kompressor läuft nie über 80% Kapazität. Bei –7°C Außentemperatur hat die Terra ML 6 ohnehin nur 4,27 kW Heizleistung, eine weitere Drosselung auf 80% ergibt ~3,4 kW. Das kann bei starker Kälte knapp werden.

**Weg:** Startbildschirm → `Einstellungen` (PIN) → `Modulation`

**Istzustand:**

| Parameter | Wert |
|---|---|
| min. Leistung Heizen | 30% |
| **max. Leistung Heizen** | **80%** |
| Vorrangleistung (WW) | 70% |
| Abtauleistung | 65% |
| Leistungsregelung (P) | 1,3 |

**Entscheidungshilfe:**

| Situation | Empfehlung |
|---|---|
| Drosselung war absichtlich (Lärm, Nachbarschaft) | Bei 80% lassen, aber prüfen ob Räume bei –10°C warm werden |
| Drosselung war versehentlich / unklar | Auf **100%** erhöhen |
| Kompressor war überhitzt oder hatte Fehler F03 | Erst Ursache klären |

**Schritte wenn erhöhen:**
1. Einstellungen (PIN) → **Modulation** → enter
2. Cursor auf **`max. Leistung Heizen`** → enter → drehen auf `100%` → enter

---

## 🟡 Aktion 5: Min. Laufzeit erhöhen

**Problem:** `Min. Laufzeit: 10 Min` – Empfehlung für modulierende WP ist 15–20 Min, damit thermische Verluste beim Anfahren minimiert werden.

**Weg:** Startbildschirm → `Einstellungen` (PIN) → `Wärmepumpe`

**Istzustand:**

| Parameter | Aktuell | Empfehlung |
|---|---|---|
| Min. Laufzeit | 10 Min | **15–20 Min** |
| Min. Stehzeit | 10 Min | 10 Min ✓ |

**Schritte:**
1. Einstellungen (PIN) → **Wärmepumpe** → enter
2. Cursor auf **`Min. Laufzeit`** → enter → drehen auf `15` oder `20` → enter

> Da der Taktbetrieb aktuell ø 27 Min/Zyklus ist (also schon gesund), hat diese Änderung geringen Einfluss – aber als Absicherung für modulierende Betriebspunkte im Frühling/Herbst sinnvoll.

---

## 🟡 Aktion 6: PV Peak Power verifizieren

**Aktueller Screenshot-Befund:**

Der Screenshot `04 Smart Gris.png` (aufgenommen 13.04.2026) zeigt:

| Parameter | Wert |
|---|---|
| **PV Peak Power** | **4,5 kW** ✓ |
| S0 Impulse pro kWh | 1000 |
| Trinkwasserbereitung | Ja |
| TW-Erw. max. Temp. | 50°C |
| Fußbodenheizung Überh. | 0,0 K |
| Zeitkonstante | 0,1 Min |

**✅ Erledigt (13.04.2026)** – Wert wurde auf 4,5 kW korrigiert. Keine weiteren Maßnahmen.

**Weg zur Kontrolle:** Startbildschirm → `Smart Grid` (PV-Kachel, unten links) → `PV Leistung`

---

## Zusammenfassung: Reihenfolge & Aufwand

| # | Aktion | Weg | PIN? | Dauer | Prio |
|---|---|---|---|---|---|
| 1 | Puffer → Witterungsführung | Einstellungen → Speicher | Ja | – | ✅ erledigt 13.04 |
| ~~2~~ | ~~Legionellenschutz aktivieren~~ | – | – | – | ✅ nicht nötig (Frischwasserstation) |
| 3a | Max-VL 40°C → 45–48°C | Einstellungen → Heizkreise → HK A | Ja | – | ✅ erledigt 13.04 |
| 3b | Heizkurve beobachten (0,55→0,50) | Temperaturen → Heizkreis A | Nein | 1 Min | 🟡 nach 1–2 Wo. |
| 4 | Max. Kompressorleistung prüfen | Einstellungen → Modulation | Ja | 2 Min | 🟡 prüfen |
| 5 | Min. Laufzeit 10→15 Min | Einstellungen → Wärmepumpe | Ja | 1 Min | 🟡 optional |
| 6 | PV Peak Power kontrollieren | Smart Grid → PV Leistung | Nein | – | ✅ erledigt 13.04 |

**Gesamtaufwand:** ~10 Minuten am Gerät, wenn Fachmann-PIN bekannt.

---

## Nach den Änderungen: Was beobachten?

**1–3 Tage nach Aktion 1 (Witterungsführung):**
- Statusbildschirm: Puffer-Sollwert sollte jetzt mit AT variieren (bei 10°C: ~28–32°C statt 40°C)
- `monitor.py --once` aufrufen: `puffer` und `vl_wp` sollten deutlich niedriger liegen
- Räume noch warm? → Gut. Wenn zu kalt: Parallelverschiebung +2K statt Kurve erhöhen

**Nach Legionellenschutz:**
- Am konfigurierten Wochentag: kurzer Anstieg WW-Temperatur auf 60°C im Monitor sichtbar
- Laufzeit E-Heizstab steigt leicht (von 99,6h aktuell, +0,5–1h/Woche → immer noch < 1%)
