# IDM Terra ML 6 Complete – Energieeffizienz & COP-Optimierung

> Quellenbasis: KI-Trainingswissen (Stand Aug 2025).
> COP 3,47 bei A2/W35 ist der Normwert (EN 14511). Jedes K weniger Vorlauf = +2–3% COP.

---

## Priorisierte Maßnahmenliste (Quick Reference)

| Priorität | Maßnahme | JAZ-Gewinn | Kosten |
|---|---|---|---|
| **1** | Heizkurve schrittweise absenken | +0,3–0,8 | kostenlos |
| **2** | E-Heizstab-Bivalenzpunkt prüfen/korrigieren | +0,5–1,5 | kostenlos |
| **3** | WW-Temp auf 50°C + wöchentlicher Legionellenschutz | +0,2–0,4 | kostenlos |
| **4** | Hydraulischer Abgleich | +0,2–0,5 | 300–800€ |
| **5** | Spreizung 4–5 K (FBH) / 6 K (HK) einstellen | +0,1–0,3 | kostenlos |
| **6** | Puffer-Hysterese 3–5 K, Mindestlaufzeit 15 min | +0,1–0,3 | kostenlos |
| **7** | NT-Tarif / WW-Zeitprogramm auf günstige Zeiten | –20–35% Stromkosten | 0–200€ |
| **8** | Außeneinheit-Aufstellung prüfen | +0,1–0,2 | 0–200€ |
| **9** | SG-Ready + PV-Optimierung | variabel | 200–500€ |

> Gesamtpotenzial: **+0,5 bis 1,5 JAZ-Punkte** bei konsequenter Umsetzung

---

## 1. Hydraulischer Abgleich

**Ohne Abgleich:** VL-Temperatur muss 5–8 K höher eingestellt werden → COP-Verlust 10–25%.

- Methode 2 nach EN 12831: Durchflussmessung an jedem Heizkreis, Einstellung der Regulierventile
- Volumenstrom-Formel: `V [l/h] = Heizleistung [W] / (Spreizung [K] × 1,163)`
- Gesamtvolumenstrom bei 6,9 kW / 5 K: ~1.187 l/h
- Raumthermostate während Abgleich auf MAX stellen
- BAFA-Förderung möglich (bis 50% über BEG-Einzelmaßnahmen)

---

## 2. Optimale Spreizung (ΔT Vor-/Rücklauf)

**Regel:** Spreizung so niedrig wie möglich, Volumenstrom so hoch wie nötig.

| Spreizung | Empfehlung |
|---|---|
| 3–4 K | Nur FBH, sehr guter COP |
| **5 K** | **Zielwert FBH** |
| 6–7 K | Akzeptabel, Heizkörper |
| 8–10 K | Schlechtester COP |

Navigator-Parameter: `"Spreizung Heizung"` → 4–5 K für FBH, 6–7 K für Heizkörper

---

## 3. Heizkurve optimieren

| Parameter | Starteinstellung | Optimierungsziel |
|---|---|---|
| Steilheit | 0,4–0,5 | **0,3–0,4** (gut gedämmtes Gebäude) |
| VL bei –10°C AT | 45–50°C | 35–40°C (Neubau), 42–48°C (Altbau) |
| VL bei +15°C AT | 25–28°C | 20–22°C |
| Parallelverschiebung | 0 | ±2 K nach Raumtemperatur |

**Schritt-für-Schritt-Optimierung:**
1. Kältesten Tag abwarten (AT < –5°C)
2. Steilheit erhöhen bis Raumtemperatur erreicht
3. An milden Tagen (+5–10°C): Parallelverschiebung anpassen
4. **Immer 24h warten** nach jeder Änderung (Trägheit FBH)

---

## 4. Pufferspeicher-Einstellungen

| Parameter | Schlechte Einstellung | Optimal |
|---|---|---|
| Hysterese | 1–2 K | **3–5 K** |
| Mindestlaufzeit | <10 min | **15–20 min** |
| Solltemperatur Puffer | 5–8 K über VL | 2–3 K über benötigtem VL |

Navigator: `Konfiguration Puffer` → `Einschaltdifferenz` + `Ausschaltdifferenz` min. 3–5 K

**Taktung vermeiden:** Ziel <6 Starts/Tag. Häufiges Takten → +15–20% Energieverlust + erhöhter Verschleiß.

**Puffergröße:** Faustregel 20–30 L/kW → bei 6 kW mind. **120–180 L**

---

## 5. Abtauverhalten optimieren

**Jeder Abtauzyklus kostet 0,1–0,3 kWh.**

Optimierungsmaßnahmen:
1. Außeneinheit: min. 30–50 cm Wandabstand (keine Rückströmung kalter Abluft)
2. Lamellenblock alle 3–6 Monate reinigen (Gartenschlauch, max. 2 bar)
3. Navigator Servicemenü: `"Abtauintervall"` → 30–45 min; `"Abtauabbruchtemperatur"` → +5 bis +8°C
4. Keine Sichtschutzverkleidung ohne ausreichende Belüftung

**Normalwert:** 2–4 Abtauzyklen/Tag bei Winterbetrieb – mehr deutet auf Problem hin.

---

## 6. E-Heizstab-Bivalenzpunkt (häufigster JAZ-Killer)

> Wenn der Heizstab heimlich mitläuft, kann die JAZ unter 2,0 fallen!

Navigator: `Bivalenz Temperatur` (Einstellungen / Fachmann-Ebene)

| Einstellung | Konsequenz |
|---|---|
| –5°C (oft Default) | Heizstab springt oft an → JAZ schlecht |
| **–10 bis –15°C** | **Empfehlung: WP läuft möglichst alleine** |

Heizstab-Aktivität überwachen: Navigator `Status > Energiezähler` → separaten Heizstab-Verbrauch prüfen.

---

## 7. EVU-Sperre & Stromtarife

| Szenario | Einsparung Stromkosten |
|---|---|
| NT-Betrieb (21–6 Uhr) | 20–35% |
| HT/NT mit Puffer | 15–25% |
| Dynamischer Tarif (Tibber etc.) | 20–40% |

Navigator: `Zeitprogramm Warmwasser` → Ladezeiten auf NT-Stunden begrenzen.

**Puffer vor EVU-Sperre vorladen:** Temperaturanhebung vor Sperrzeiten aktivieren.

---

## 8. JAZ-Benchmarks (Referenzwerte)

| Gebäudetyp / VL-Temp | Typische JAZ | Gute JAZ |
|---|---|---|
| Altbau, VL 60°C | 1,8–2,2 | – |
| Teilsaniert, VL 45–55°C | 2,8–3,2 | 3,2–3,5 |
| Neubau FBH, VL 35–40°C | 3,5–3,8 | 3,8–4,2 |
| Neubau KfW40, VL 30–35°C | 4,0–4,5 | 4,5–5,0+ |

**JAZ selbst messen:**
- Wärmemengenzähler im Heizungsrücklauf einbauen
- Separater Stromzähler für WP
- `JAZ = Wärmemenge [kWh] / Stromverbrauch [kWh]` über Heizperiode

---

## 9. Die 7 häufigsten Effizienz-Fehler

| Rang | Fehler | Fix |
|---|---|---|
| 1 | Zu hohe Heizkurve (Installateur stellt "auf Sicherheit" ein) | Heizkurve schrittweise absenken |
| 2 | Kein hydraulischer Abgleich | Fachbetrieb beauftragen (BAFA-Förderung!) |
| 3 | E-Heizstab läuft unbemerkt | Bivalenzpunkt auf –10 bis –15°C |
| 4 | Zu kleine Puffer-Hysterese → Taktbetrieb | Hysterese auf 3–5 K |
| 5 | WW-Temp dauerhaft 60°C | Auf 50°C + wöchentlicher Legionellenschutz |
| 6 | Schlechte Außeneinheit-Aufstellung | Abluft frei abströmen lassen |
| 7 | PV vorhanden, aber SG-Ready nicht genutzt | SG-Ready Klemme verdrahten + konfigurieren |

---

## Weiterführende Quellen
- IDM Downloads: https://www.idm-energie.at/downloads
- Bundesverband Wärmepumpe (JAZ-Benchmarks): https://www.waermepumpe.org
- BAFA-Förderung hydraulischer Abgleich: https://www.bafa.de
- VDI 4650 Blatt 1: JAZ-Berechnung Norm
- IDM Planungsunterlage: https://www.idm-energie.at/planer
