# IDM Terra ML 6 Complete – Kühlfunktion & Sommerbetrieb

> Quellenbasis: KI-Trainingswissen (Stand Aug 2025).
> Verifikation: https://www.idm-energie.at/service/downloads/

---

## Technische Basis

| Parameter | Wert |
|---|---|
| Kühlleistung | 5,25 kW bei A35/W18 |
| EER | 3,48 bei A35/W18 |
| Kühlprinzip | Inverterkompressor, reversibel (aktive Kühlung) |
| Kältemittel | R32 (GWP 675) |

> **Passive/Natural Cooling ist bei der Terra ML NICHT verfügbar.**
> Das ist prinzipbedingt nur bei Sole/Wasser- und Wasser/Wasser-WP möglich.

---

## 1. Aktive Kühlung – Einstellungen

Navigator-Pfad: `Einstellungen > Heiz-/Kühlkreis > Kühlung`

| Parameter | Einstellbereich | Empfehlung FBH |
|---|---|---|
| Kühlung aktivieren | Ein/Aus | Ein |
| Kühlbetrieb Freigabe (AT-Schwelle) | konfigurierbar | **22–24°C AT** |
| Sollwert Vorlauf Kühlung | 16–22°C | **18–20°C** |
| Minimale Vorlauftemperatur | 16°C (Werksgrenze) | **18°C** (Taupunkt!) |
| Hysterese Kühlung | 1–3 K | 2 K |
| Maximale Außentemperatur | – | 43°C (Kompressorgrenze) |

---

## 2. Taupunkt-Überwachung (KRITISCH)

### Taupunkttemperaturen bei typischen Sommerbedingungen

| Raumluft | Rel. Feuchte | Taupunkt |
|---|---|---|
| 26°C | 50% | ~15°C |
| 26°C | 60% | ~18°C |
| 28°C | 55% | ~18,5°C |
| 26°C | 70% | ~20°C |

**Regel: Vorlauftemperatur muss mindestens 2 K über dem Taupunkt liegen.**

### Taupunktschutz im Navigator

| Parameter | Einstellung |
|---|---|
| Taupunktsensor aktivieren | Ja (wenn Sensor vorhanden) |
| Sicherheitsabstand Taupunkt | +2 K (Werkseinstellung) |
| Reaktion bei Unterschreitung | Kühlung sperren / VL erhöhen |
| Mindest-VL ohne Sensor | **18°C** (fest setzen) |

> Bei hoher Luftfeuchte (>60% rF) lieber **19–20°C** als Untergrenze!

### Warnsignale & Maßnahmen

| Symptom | Maßnahme |
|---|---|
| Feuchte Fußleisten | VL sofort auf ≥20°C erhöhen |
| Beschlagene Fenster | Lüftung reduzieren |
| Nasse Verteiler | Kühlung stoppen, Fachmann rufen |

---

## 3. Start- und Stoppbedingungen

### Kühlbetrieb startet wenn (alle Bedingungen erfüllt):
1. Außentemperatur > Freigabewert (z.B. >22°C)
2. Raumtemperatur-Ist > Raumtemperatur-Soll Kühlung
3. Kühlfreigabe im Navigator aktiviert
4. Taupunktbedingung erfüllt
5. Kein WW-Vorrang aktiv
6. Sperrzeiten abgelaufen

### Automatische Heiz-/Kühlumschaltung

| Parameter | Empfehlung |
|---|---|
| Umschalttemperatur | 20–22°C Außentemperatur |
| Hysterese Umschaltung | 2 K (verhindert Pendeln) |
| Mindestwartezeit nach Umschaltung | 30–60 min |

---

## 4. Kühlung + Warmwasserbereitung

**Grundsatz: Warmwasser hat Priorität.**

| Betriebszustand | Verhalten |
|---|---|
| WW-Bedarf + Kühlbetrieb aktiv | Kühlung unterbrochen, WW startet |
| WW fertig | Kühlung nach Sperrzeit wieder aktiv |
| WW-Legionellenschutz (60°C) | Kühlung gesperrt für gesamte Aufheizphase |

> Umschaltung Kältekreis dauert 3–5 Minuten.
> Empfehlung: WW **morgens** voll laden, damit Kühlbetrieb tagsüber ungestört läuft.

```
WW-Ladezeit:    05:00–08:00 Uhr
Kühlfreigabe:   08:00–22:00 Uhr
```

---

## 5. Raumtemperatur-Sollwerte Kühlung

Navigator-Pfad: `Einstellungen > Raumregelung > Solltemperatur Kühlung`

| Nutzung | Sollwert | Hinweis |
|---|---|---|
| Wohnbereich | 24–26°C | DIN EN 15251 Kat. II |
| Schlafbereich | 22–24°C | Schlafqualität |
| Homeoffice | 23–25°C | Arbeitskomfort |
| Mindest-Sollwert | **22°C** | Darunter Zugluft + Taupunkt kritisch |

| Parameter | Empfehlung |
|---|---|
| Raumsollwert Kühlung | 24–25°C |
| Hysterese Raumregelung | 1 K |
| Nachtabsenkung Kühlung | +2 K (Sollwert anheben = weniger Kühlung) |

---

## 6. FBH-Kühlbetrieb – Parametertabelle

| Parameter | Einstellung | Begründung |
|---|---|---|
| Vorlauf-Sollwert Kühlung | **18–20°C** | Taupunktabstand + Komfort |
| Minimaler Vorlauf | **18°C** | Taupunktsicherheit |
| Maximale Kühlleistung FBH | ~30–40 W/m² | Bauphysikalische Grenze |
| Spreizung VL/RL | 3–5 K | Kleine Spreizung bei Kühlung |
| Pumpendrehzahl | mittel bis hoch | Turbulenz für Wärmeübertragung |

### Vorlaufkennlinie Kühlung (Orientierung)
| Außentemp. | Vorlauf |
|---|---|
| 20°C | 20°C (obere Grenze) |
| 30°C | 19°C |
| 35°C | 18°C |
| 43°C | 18°C (Kompressorgrenze) |

---

## 7. Erstinbetriebnahme-Checkliste Kühlbetrieb

1. Kühlung im Navigator aktivieren (Fachmann-Ebene, PIN erforderlich)
2. Vorlauf-Untergrenze auf **18°C** setzen
3. Außentemperatur-Freigabe auf **22°C** konfigurieren
4. Raumfühler Sollwert Kühlung: **24–25°C**
5. Taupunktsensor anschließen **oder** Festwert 18°C absichern
6. WW-Ladezeit auf Morgenstunden legen
7. Erste Kühlperiode: tägliche Sichtprüfung der FBH-Verteiler auf Kondensat

---

## Weiterführende Quellen
- IDM Downloads: https://www.idm-energie.at/service/downloads/
- IDM Technischer Kundendienst: +43 4212 / 8934-0
