# IDM Terra ML 6 Complete – IDM Navigator Bedienung & Systemparameter

> Quellenbasis: KI-Trainingswissen (Stand Aug 2025).
> Verifikation: https://www.idm-energie.at/service/downloads
> **Hinweis:** Terra ML = Luft/Wasser-WP (nicht Sole/Wasser!). Sole-spezifische Fehlercodes entfernt.

---

## 1. Navigator Menüstruktur

```
STARTBILDSCHIRM (Statusübersicht)
├── [1] Heizung
│   ├── Heizkreis 1 (HK1) – Einstellungen
│   ├── Heizkreis 2 (HK2) – Mischkreis (optional)
│   ├── Raumtemperatur-Sollwert
│   ├── Heizkurve / Kennlinie
│   ├── Betriebsart (Auto / Heizen / Aus / Sparen)
│   └── ECO-Modus / Absenkmodus
├── [2] Warmwasser (WW)
│   ├── WW-Solltemperatur
│   ├── WW-Betriebsart (Auto / Ein / Aus)
│   ├── Legionellenschutz (Zeitplan)
│   ├── Komforttemperatur / Normaltemperatur
│   └── Zirkulationspumpe (Zeitprogramm)
├── [3] Kühlung
│   ├── Kühlkreis aktiv / inaktiv
│   ├── Raumtemperatur-Sollwert Kühlen
│   └── Kühlfreigabe (Außentemperatur-Schwelle)
├── [4] Zeitprogramme
│   ├── Heizkreis-Zeitplan
│   ├── Warmwasser-Zeitplan
│   └── Zirkulation-Zeitplan
├── [5] Status / Informationen
│   ├── Temperaturen (alle Fühler)
│   ├── Betriebsstunden
│   ├── Energiezähler / COP-Anzeige
│   └── Fehlerspeicher / Ereignisprotokoll
├── [6] Einstellungen (Fachmann-Ebene, PIN-geschützt)
│   ├── Systemkonfiguration
│   ├── Hydraulik-Schema
│   ├── Regelparameter
│   ├── EVU-Sperre Konfiguration
│   ├── Smart Grid / PV-Einstellungen
│   └── Netzwerk / Fernzugriff
└── [7] Service (Installateur-Ebene, erweiterter PIN)
    ├── Kalibrierung Fühler
    ├── Testfunktionen
    └── Softwareversion / Systeminfo
```

Software-Version prüfen unter: `Menü > Einstellungen > System > Info`

---

## 2. Betriebsmodi

| Modus | Navigator-Name | Funktion |
|---|---|---|
| AUTO | Automatik | WP regelt nach Zeitplan und Außentemperatur |
| HEIZEN | Dauerbetrieb Heizen | Heizen ohne Zeitprogramm-Abschaltung |
| KÜHLEN | Kühlbetrieb | Aktive Kühlung (Terra ML: Luft/Wasser, kein Natural Cooling) |
| WARMWASSER | WW-Modus | Nur Warmwasserbereitung aktiv |
| SPAREN / ECO | Absenkbetrieb | Reduzierte Solltemperatur |
| AUS | Standby | Frostschutz aktiv |

---

## 3. Wichtige Systemparameter

### Heizkurve

| Parameter | Typischer Wert | Funktion |
|---|---|---|
| Heizkurve Steilheit | 0,3–0,8 | Verhältnis AT zu VL-Temp; höher = steiler |
| Parallelverschiebung | –5 bis +5 K | Gesamtniveau anheben/senken |
| Min. Vorlauftemperatur | 18–25°C | Untere Begrenzung |
| Max. Vorlauftemperatur | 35–55°C | Obere Begrenzung (FBH typ. 35–40°C) |
| Auslegungsaußentemperatur | –12 bis –16°C | Normaußentemperatur für Region |

### Pufferspeicher

| Parameter | Funktion |
|---|---|
| Puffer-Solltemperatur | Zieltemperatur des Pufferspeichers |
| Puffer Hysterese oben/unten | Schaltdifferenz für WP-Ein/Aus |
| Min. Puffertemperatur | Mindesttemp., unter der WP immer startet |
| Puffer-Ladepriorität | Rangfolge: WW > Heizung > Kühlung |

### EVU-Sperre

| Parameter | Funktion |
|---|---|
| EVU-Sperre aktiv | Sperrt Kompressor bei Netzsignal |
| EVU-Sperrzeiten | Typisch 2× täglich, max. 2h (vertragsabhängig) |
| Sperreingang | Digitaler Eingang – Schließer oder Öffner konfigurierbar |
| Verhalten bei Sperre | Nur Umwälzpumpen laufen, Kompressor gesperrt |
| Empfehlung | Puffer vor Sperre vorladen (Überheizung) |

### Warmwasser-Kernparameter

| Parameter | Typischer Wert | Funktion |
|---|---|---|
| WW-Normaltemperatur | 45–50°C | Standard-Solltemperatur |
| WW-Komforttemperatur | 50–55°C | Erhöhte Temp. im Komfort-Zeitfenster |
| WW-Hysterese | 3–5 K | Schaltdifferenz für WW-Nachladen |
| Legionellenschutz | 1×/Woche, 60°C | Mit Heizstab (WP reicht oft nicht) |
| WW-Priorität | hoch | WW unterbricht Heizung |

---

## 4. Vorlauf- vs. Rücklauftemperatur-Regelung

| Regelungsart | Beschreibung | Einsatz |
|---|---|---|
| **Vorlauftemperatur** (Standard) | Witterungsgeführt via Heizkurve | FBH, Wandheizung |
| **Rücklauftemperatur** | Soll = Heizkurve minus Soll-Spreizung | Große Puffer, träge Systeme |

**Soll-Spreizung:** typisch 3–7 K bei FBH

**Empfehlung für Terra ML 6 mit FBH:** Vorlauftemperatur-Regelung, Heizkurve 0,35–0,45.

---

## 5. Smart Grid / PV-Überschuss (SG-Ready)

### 4 SG-Zustände über 2 digitale Eingänge

| SG-Zustand | Eingang 1 | Eingang 2 | WP-Verhalten |
|---|---|---|---|
| SG 1 | offen | offen | EVU-Sperre / Kompressor aus |
| SG 2 | geschlossen | offen | Normalbetrieb |
| **SG 3** | offen | geschlossen | **PV-Überschuss: erhöhte Solltemperaturen** |
| **SG 4** | geschlossen | geschlossen | **Forcierter Betrieb: maximale Nutzung** |

### SG-Konfigurationsparameter

| Parameter | Empfehlung |
|---|---|
| SG3-Temperaturanhebung | +3 bis +5 K (WW/Heiz-Sollwert) |
| SG4-Sollwert | WW auf 60°C, Puffer auf Maximum |
| SG-Eingangstyp | Schließer/Öffner (konfigurierbar) |

**Kompatible Energiemanager:**
- Fronius Solar.web → SG-Ready Klemme
- SMA Sunny Home Manager → SG-Ready oder Modbus
- Loxone / KNX → Potenzialfreier Kontakt auf SG-Eingang

---

## 6. Fehlercodes (Luft/Wasser-spezifisch)

Fehleranzeige: Startbildschirm → rotes Symbol → Details unter `Status > Fehlerspeicher`

| Fehlercode | Ursache | Maßnahme |
|---|---|---|
| F01 – Hochdruckstörung | Kondensationsdruck zu hoch | Durchfluss prüfen, Filter, Ventile, Puffer überhitzt |
| F02 – Niederdruckstörung | Verdampfungsdruck zu niedrig | Außeneinheit vereist? Abtauung prüfen |
| F03 – Motorschutz Kompressor | Kompressor Überlast/Überhitzung | Elektriker; Verdrahtung, Netzspannung |
| F04 – Fühler Außentemperatur | Fühler defekt / Unterbrechung | Fühler und Kabel prüfen |
| F05 – Fühler Vorlauf | VL-Fühler defekt | Fühler tauschen |
| F06 – Fühler Rücklauf | RL-Fühler defekt | Fühler tauschen |
| F07 – Fühler Warmwasser | WW-Fühler defekt | Fühler am Speicher prüfen |
| F12 – Mindest-EIN-Zeit | WP taktet zu häufig | Puffergröße prüfen; Hysterese erhöhen |
| F20 – Heizwasser-Durchfluss | Heizkreispumpe / Durchfluss zu gering | Pumpe, Ventile, Luftblasen im System |
| F30 – Abtaufehler | Abtauung nicht erfolgreich | Außeneinheit prüfen, Abtau-Parameter |
| W01 – Legionellenschutz | 60°C nicht erreicht | Heizstab prüfen, Zeitfenster verlängern |
| W05 – EVU-Sperre aktiv | Info, kein Fehler | Normal; Sperrzeit abwarten |
| E-STOP / Sicherheitskette | NOT-AUS ausgelöst | Manueller Reset erforderlich |

**Reset:** `Status > Fehlerspeicher > Fehler quittieren`

---

## 7. Inbetriebnahme-Checkliste

### Vor der ersten Inbetriebnahme
- [ ] Hydraulisches System entlüftet (Heizkreis)
- [ ] Heizkreisdruck korrekt (typ. 1,5–2,0 bar)
- [ ] Alle Fühler angeschlossen und positioniert
- [ ] Elektroanschluss geprüft (Phasen, Sicherungen, FI)
- [ ] EVU-Sperreingang konfiguriert (falls vorhanden)
- [ ] Hydraulikschema im Navigator korrekt ausgewählt
- [ ] Außeneinheit frei von Hindernissen (Luftein-/auslass)

### Navigator Ersteinrichtung (Reihenfolge)
1. Sprache / Datum / Uhrzeit einstellen
2. Hydraulikschema wählen
3. Heizkreis: Heizkurve, Max-/Min-Vorlauftemperatur
4. Warmwasser: Solltemperaturen und Zeitprogramm
5. Zeitprogramme für Heizung und WW
6. EVU-Sperre konfigurieren
7. Smart Grid aktivieren (falls PV vorhanden)
8. Netzwerk einrichten (für myControl Fernzugriff)
9. Testlauf: Alle Betriebsmodi kurz aktivieren
10. Fehlerspeicher nach 24h Betrieb kontrollieren

---

## Weiterführende Quellen
- IDM Downloads: https://www.idm-energie.at/service/downloads
- IDM myControl App: https://www.idm-energie.at/service/mycontrol
- SG-Ready Standard: https://www.waermepumpe.de/sg-ready
- Haustechnikdialog IDM-Forum: https://www.haustechnikdialog.de/Forum/Waermepumpen/IDM
