# IDM Terra ML 6 Complete – Einstellungs-Fragebogen

> Alle Fragen beantworten, bevor Parameteränderungen vorgenommen werden.  
> Reihenfolge = Priorität. Fehlende Angaben zu Gebäude und Hydraulik machen präzise Einstellungen unmöglich.  
> Stand Navigator-Screenshots: **07.04.2026**, Software **N1.7ML1**

---

## A – Gebäude & Standort

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| A1 | Baujahr des Gebäudes? | 1926 | Nutzer |
| A2 | Wohnfläche beheizt (m²)? | 100 | Nutzer |
| A3 | Energiestandard / letzter Sanierungsstand? | KfW85 | Nutzer |
| A4 | Außenwand-Dämmung vorhanden? Wenn ja, wie dick (cm)? | 14 cm | Nutzer |
| A5 | Dach / oberste Geschossdecke gedämmt? | Ja, Zwischensparrendämmung | Nutzer |
| A6 | Keller / Bodenplatte gedämmt? | Kellerdecke; Keller hat ebenfalls FBH | Nutzer |
| A7 | Fensterqualität? | 3-fach Verglasung | Nutzer |
| A8 | Berechnete oder gemessene Normheizlast nach EN 12831 (kW)? | **offen** – bitte nachmessen oder berechnen lassen | – |
| A9 | PLZ / Region? | 70191 Stuttgart | Nutzer |
| A10 | Auslegungs-Außentemperatur der Region (°C)? | **–12°C** (Stuttgart, Klimazone 2) | abgeleitet |
| A11 | Anzahl Vollgeschosse (ohne Keller/DG)? | 2 | Nutzer |

---

## B – Heizsystem & Hydraulik

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| B1 | Art der Wärmeabgabe? | **Gemischt** (FBH + Wandheizung + Heizkörper) – Keller: 2× FBH; EG: 3× FBH; OG: 2× Wandheizung + 1× Bad-HK (Kermi Basic-50 1770×450mm); DG: 1× HK WP-geeignet (2015), aktuell nicht beheizt | Nutzer |
| B2 | Anzahl der Heizkreise? | 4 physische Kreise (2 Keller + 3 EG + 3 OG + 1 DG = 9 Stränge), alle an **Heizkreis A** (ungeregelt, direkt, kein Mischventil) | Nutzer + Navigator 06-03 |
| B3 | Mischkreis (HK2) vorhanden? | **Nein** – Heizsystem: Ungeregelt, kein Mischventil | Navigator 06-03-01 |
| B4 | Hydraulisch abgeglichen? | **Unbekannt** – dringend klären! | Nutzer |
| B5 | Pufferspeicher vorhanden? Wenn ja: Volumen (Liter)? | **Ja, 300 L** | Nutzer |
| B6 | Warmwasserspeicher vorhanden und getrennt vom Puffer? | **Nein** – stattdessen **Frischwasserstation** (Durchflusssystem) | Navigator 06-01 Konfig II |
| B7 | Welches Hydraulikschema ist im IDM Navigator eingestellt? | WP → 300-L-Puffer → Heizkreis A (direkt) + Frischwasserstation | Navigator 06-01 Konfig I–III |
| B8 | Ist ein Kombispeicher verbaut? | **Nein** – Puffer (Heizung) + Frischwasserstation (WW) getrennt | Navigator 06-01 Konfig II |
| B9 | Umwälzpumpentyp (Heizkreis)? | **Wilo, 0–100V** (Hocheffizienzpumpe) | Navigator 06-01 Konfig III |
| B10 | Aktueller Heizkreisdruck (bar)? | **2,0 bar** ✓ | Nutzer |
| B11 | Rohrquerschnitte / Leitungslängen bekannt? | Unbekannt | Nutzer |
| B12 | Thermische Trennschicht / Weiche im System vorhanden? | Unbekannt | Nutzer |

---

## C – Aktuelle Einstellungen (Navigator-Istzustand)

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| C1 | Heizkurven-Neigung / Steilheit? | **0,55** | Navigator 03-03 Heizkreis A |
| C2 | Parallelverschiebung (Offset) in K? | **0 K** | Navigator 06-03-01 Heizkreis A |
| C3 | Vorlauftemperatur-Minimum (°C)? | **20°C** (= Frostschutz VL) | Navigator 06-03-01 + 06-09 |
| C4 | Vorlauftemperatur-Maximum (°C)? | **40°C** (Heizkreis A); WP-seitig max. 62°C | Navigator 06-03-01 + 06-05 |
| C5 | Soll-Spreizung (ΔT Vor-/Rücklauf)? | Aktuell gemessen: **2,5 K** (VL 27,2°C / RL 24,7°C bei 10°C AT) | Navigator 05-01-01 Fühler |
| C6 | Puffer-Solltemperatur (°C)? | **40°C (Fixwert)** – ⚠️ NICHT witterungsgeführt! | Navigator 06-04 Speicher |
| C7 | Puffer-Hysterese oben / unten (K)? | **4 K** (Wärmespeicher-Hysterese) ✓ | Navigator 06-04 Speicher |
| C8 | Mindest-Laufzeit der WP (min)? | **10 Min** Mindestlaufzeit, 10 Min Mindeststehzeit | Navigator 06-05 Wärmepumpe |
| C9 | WW-Normaltemperatur / Frischwassersolltemp (°C)? | **45°C** | Navigator 03-01 Frischwasser |
| C10 | WW-Komforttemperatur / Max. Vorrangladetemp (°C)? | **52°C** (Max. Vorrangladung); Min. 48°C | Navigator 03-02 Vorrangladung |
| C11 | WW-Hysterese (K)? | Frischwasserstation: kein klassisches Hysterese-Konzept; Regelung via PID (P=0,6, I=6,5) | Navigator 06-02-02 |
| C12 | Legionellenschutz-Einstellung? | **Legionellenfunktion: Keine** – bei Frischwasserstation korrekt so, kein Handlungsbedarf | Navigator 03-02 Vorrangladung |
| C13 | Bivalenztemperatur E-Heizstab (°C)? | **–10°C** ✓ (Zielbereich –10 bis –15°C) | Navigator 03-04 + 06-06 |
| C14 | Betriebsmodus aktuell? | **Automatik** | Navigator 02 Betriebsarten |
| C15 | Raumtemperatur-Einfluss / Raumgerät? | **Kein Raumgerät** – nur Vorlauftemperaturfühler | Navigator 06-03-01 Heizkreis A |
| C16 | Nachtabsenkung aktiv? | **Zeitprogramm aktiv** (HKA01); Normal: 19,6°C / Eco: 19,0°C → Absenkung 0,6 K | Navigator 02-01 + 03-03 |

---

## D – Stromversorgung & Tarife

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| D1 | Wärmepumpen-Sondertarif / NT-Tarif vorhanden? | Nein | Nutzer |
| D2 | EVU-Sperre konfiguriert / aktiv? | **Funktion konfiguriert: Ja** – aktuell kein Sperrsignal aktiv | Navigator 06-06 Bivalenz 1 + 05-01-02 |
| D3 | Wenn EVU-Sperre: Sperrzeiten? | Keine aktiven Sperrzeiten bekannt | – |
| D4 | Stromanbieter / dynamische Preise? | Konstanter Tarif | Nutzer |
| D5 | Aktueller Strompreis (ct/kWh)? | **40 ct/kWh** | Nutzer |

---

## E – PV-Anlage & Smart Home

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| E1 | PV-Anlage vorhanden? | **Ja** | Nutzer |
| E2 | PV-Leistung (kWp)? | **4,5 kWp** ✅ (Navigator: PV Peak Power korrigiert auf 4,5 kW – 13.04.2026) | Nutzer + Navigator 04 Smart Grid |
| E3 | SG-Ready-Anschluss verdrahtet? | ⚠️ **Kein SG-Ready** – PV-Anbindung über **S0-Schnittstelle** (Ertragssignal) | Navigator 06-01 Konfig IV |
| E4 | Welcher Energiemanager steuert PV-Einbindung? | **Kein Energiemanager** – S0-Direktanbindung an WP | Navigator 06-01 Konfig IV |
| E5 | SG3-Temperaturanhebung konfiguriert (K)? | Nicht anwendbar (kein SG-Ready); S0-Modus: Trinkwasserber. aktiv, TW-max. 50°C, FBH-Überh. 0 K | Navigator 04 Smart Grid |
| E6 | SG4-Sollwert konfiguriert? | Nicht anwendbar (kein SG-Ready) | – |
| E7 | Heimspeicher / Batterie vorhanden? | Nein | Nutzer |
| E8 | Smart-Home-System vorhanden? | **Keins** (kein KNX/EIB-Modul) | Nutzer + Navigator 06-01 Konfig IV |
| E9 | myControl (IDM-Fernzugriff) eingerichtet? | ✅ **Ja, verbunden** (myIDM connected, IP 192.168.178.29) | Navigator 05-04 Netzwerkeinst. |

---

## F – Warmwasser & Nutzerverhalten

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| F1 | Anzahl Personen im Haushalt? | **5** | Nutzer |
| F2 | Täglicher Warmwasserbedarf geschätzt? | Mittel | Nutzer |
| F3 | Zirkulationsleitung vorhanden? Zeitprogramm eingestellt? | Vorhanden, **deaktiviert** (Konfiguration: Zirkulation Nein) | Nutzer + Navigator 06-01 Konfig III |
| F4 | Heizstab im WW-Speicher / Bivalenz für WW? | **Ja** – E-Heizstab ist für Heizen + TW-Erwärmung konfiguriert (Bivalenz 1: Heizen+TW-Erw.) | Navigator 06-01 Konfig III |
| F5 | Wird 60°C-Legionellenschutz regelmäßig erreicht? | **Nicht notwendig** – Frischwasserstation hat kein stehendes Warmwasser, kein Legionellenrisiko nach DVGW W 551 | Nutzer + Navigator 06-02-02 |
| F6 | Gewünschte Basis-WW-Temperatur (°C)? | **46°C** (aktuell: 45°C eingestellt) | Nutzer |
| F7 | Sollte WW nur zu bestimmten Uhrzeiten geladen werden? | Vor Nutzung morgens, mittags, abends (aktuell kein Zeitprogramm sichtbar) | Nutzer |

---

## G – Nutzungsverhalten & Komfort

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| G1 | Gewünschte Raumtemperatur tagsüber (°C)? | **19,6°C** eingestellt (Heizen Normal) | Navigator 03-03 Heizkreis A |
| G2 | Gewünschte Raumtemperatur nachts / Eco (°C)? | **19,0°C** (Eco-Modus) | Navigator 03-03 Heizkreis A |
| G3 | Anwesenheitszeiten im Haushalt? | **offen** | – |
| G4 | Wird Kühlbetrieb im Sommer gewünscht? | ⚠️ **Nicht möglich** – Konfiguration: Kühlung = „Nicht vorhanden" | Navigator 06-01 Konfig I |
| G5 | Falls Kühlung: Gewünschte Raumtemperatur Sommer (°C)? | Entfällt | – |
| G6 | Zielpriorität: Effizienz oder Komfort? | **offen** | – |
| G7 | Wird das Haus häufig für mehrere Tage verlassen? | **offen** | – |

---

## H – Probleme & Symptome (Istzustand)

| # | Frage | Antwort | Quelle |
|---|---|---|---|
| H1 | Aktuelle Fehlercodes im Fehlerspeicher? | Kein aktiver Alarm sichtbar. ⚠️ **Außentemperaturfühler zeigt „kkkk"** – prüfen! (Bei ML Split ggf. normal, da AT vom Außengerät kommt) | Navigator 05-01-01 Fühler |
| H2 | Taktbetrieb erkennbar? | Ø Laufzeit pro Zyklus: **27 Min** (14.942 h / 32.976 Zyklen) ✓ kein problematischer Taktbetrieb | Navigator 05-02 Systeminformation |
| H3 | Räume werden nicht warm bei Kälte? | **offen** | – |
| H4 | Räume werden bei mildem Wetter überheizt? | **offen** – Fixwert 40°C könnte bei mildem Wetter zu warm sein | – |
| H5 | WW erreicht Solltemperatur nicht? | Aktuell Fühler WW-Station: 52,2°C, TW-Erw. unten: 51,5°C → Sollwert 45°C wird erfüllt ✓ | Navigator 05-01-01 Fühler |
| H6 | Heizstab-Verbrauch auffällig hoch? | ✅ **Nein** – E-Heizstab: nur 99,6 h von 10.089,7 h Heizbetrieb = **<1 %** | Navigator 05-02 Systeminformation |
| H7 | Abtauzyklen zu häufig? | Betriebssignal Abtauen: 0 (aktuell keine Abtauung) – Langzeitwert unbekannt | Navigator 05-01-02 Digitaleingänge II |
| H8 | Geräuschentwicklung? | **offen** | – |
| H9 | JAZ / Stromverbrauch letzte Heizperiode bekannt? | Wärmemenge gesamt: **37.945,6 kWh** (Gesamtlaufzeit); kein separater Stromzähler bekannt | Navigator 05-03 Wärmemengenzähler |
| H10 | Wurde die WP nach Inbetriebnahme jemals nachgestellt? | **offen** | – |

---

## Systeminfo (aus Navigator)

| Parameter | Wert |
|---|---|
| Software | N1.7ML1 |
| Bootloaderversion | V0.2c |
| Maschinentyp | (ML) Modulierend |
| Kältemittel | R410A |
| Verdichterstufen | 1 |
| Regler Online-Zeit | 73.991 h |
| Laufzeit Kompressor (Stufe 1) | 14.942 h |
| Schaltzyklen Kompressor | 32.976 |
| Ø Laufzeit pro Zyklus | **27 Min** ✓ |
| Laufzeit E-Heizstab | 99,6 h (**<1 %** des Heizbetriebs) ✓ |
| Heizbetrieb gesamt | 10.089,7 h |
| Vorrangladung (WW) gesamt | 4.685,0 h |
| Wärmemenge gesamt | 37.945,6 kWh |
| myIDM | verbunden ✓ |
| Außentemperatur (07.04.2026) | 10°C |

---

## Auswertungshinweise

### Offene Pflichtfelder
- **A8** – Normheizlast unbekannt → Heizlastberechnung beauftragen oder aus Vorjahresverbrauch schätzen
- **B4** – Hydraulischer Abgleich unbekannt → dringend klären (größter Effizienzfaktor)
- **G3, G6, G7** – Nutzungsverhalten vervollständigen

### Identifizierte Handlungsfelder (Priorität)

| Prio | Befund | Maßnahme | Quelle |
|---|---|---|---|
| ✅ 1 | **Puffer-Sollwert: Fixwert 40°C** – keine Witterungsführung | Auf Heizkurve umgestellt (13.04.2026) ✓ | Navigator 06-04 |
| ✅ 2 | **Legionellenschutz nicht konfiguriert** | Kein Handlungsbedarf – Frischwasserstation hat kein stehendes Warmwasser, DVGW W 551 gilt nicht | Navigator 03-02 |
| 🟡 3 | **Heizkurve 0,55** – für Gemischt-System leicht zu steil | Nach Umstellung auf Witterungsführung auf 0,50 absenken; **nicht unter 0,50** (Bad-HK limitierend) | Navigator 03-03 |
| 🟡 4 | **Max. Leistung Heizen: 80%** – Kompressor gedrosselt | Prüfen ob Einschränkung absichtlich; bei kalten Tagen könnte Heizleistung fehlen | Navigator 06-08 |
| ✅ 5 | **PV via S0 (Ertrag)** – kein SG-Ready | PV Peak Power korrigiert auf 4,5 kW (13.04.2026) ✓ | Navigator 04 + 06-01 |
| 🟡 6 | **Hydraulischer Abgleich unbekannt** | Abgleich durchführen – ohne Abgleich VL 5–8 K zu hoch nötig | Nutzer B4 |
| 🟢 7 | **Spreizung aktuell 2,5 K** – sehr niedrig | Bei Vollastbetrieb prüfen ob Spreizung 4–5 K erreicht wird | Navigator Fühler |
| 🟢 8 | **E-Heizstab <1 %** – ausgezeichnet | Bivalenzpunkt –10°C beibehalten | Navigator 05-02 |
| 🟢 9 | **Taktbetrieb ø 27 Min/Zyklus** – gut | Hysterese 4 K beibehalten | Navigator 05-02 |

### Referenz-Einstellwerte (Terra ML 6, gemischtes System, KfW85)
| Parameter | Aktuell | Empfehlung |
|---|---|---|
| Puffer-Regelungsart | Fixwert 40°C | Witterungsgeführt |
| Heizkurve Neigung | 0,55 | 0,50 (Bad-HK limitiert, nicht weiter absenken) |
| VL-Maximum Heizkreis A | ~~40°C~~ → **45–48°C** ✅ | Angehoben 13.04.2026 (Bad-HK Kermi Basic-50) |
| VL-Minimum | 20°C | 20°C ✓ |
| Puffer-Hysterese | 4 K | 3–5 K ✓ |
| Min. Laufzeit | 10 Min | 15–20 Min (erhöhen!) |
| WW-Solltemperatur | 45°C | 46–48°C |
| Legionellenschutz | Keine | 1×/Woche, 60°C aktivieren |
| Bivalenz E-Heizstab | –10°C | –10°C ✓ |
| PV Peak Power (Navigator) | ~~3,7 kW~~ → **4,5 kW** ✅ | Korrigiert 13.04.2026 |

---

> Erstellt für: IDM Terra ML 6 Complete | Software N1.7ML1  
> Screenshot-Basis: Navigator-Aufnahmen 07.04.2026  
> Offene Felder: A8, B4, B11, B12, G3, G6, G7, H3, H4, H7, H8, H10
