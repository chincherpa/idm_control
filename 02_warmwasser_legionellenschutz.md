# IDM Terra ML 6 Complete – Warmwasser & Legionellenschutz

> Quellenbasis: KI-Trainingswissen (Stand Aug 2025) + IDM Navigator-Dokumentation.
> Parameternamen können je nach Navigator-Softwareversion abweichen.
> Verifikation: https://www.idm-energie.at/service/downloads/

---

## 1. Warmwasser-Sollwert & Hysterese

Navigator-Pfad: `Menü > Warmwasser > Einstellungen > Sollwert Warmwasser`

| Parameter | Navigator-Name | Empfohlener Wert | Hinweis |
|---|---|---|---|
| WW-Sollwert | `WW Sollwert` | **50°C** | Kompromiss Effizienz/Hygiene |
| Hysterese | `WW Hysterese` | **5 K** | Aufheizung startet bei Sollwert − Hysterese |
| Max. Speichertemperatur | `WW Max. Temp.` | **60°C** | Obergrenze Speicherschutz |

> Jedes °C weniger Sollwert spart ~2–3 % Energie.
> Unter 48°C → Legionellenrisiko ohne regelmäßige Schutzzirkulation!

---

## 2. Zeitprogramme für Warmwasserbereitung

Navigator-Pfad: `Menü > Warmwasser > Zeitprogramm`

Bis zu **3 Zeitfenster pro Tag** konfigurierbar.

| Zeitfenster | Empfehlung | Zweck |
|---|---|---|
| Zeitfenster 1 | 04:00–06:00 Uhr | Nachtstrom-Tarif |
| Zeitfenster 2 | 10:00–14:00 Uhr | PV-Überschuss nutzen |

**Betriebsarten (`WW Betriebsart`):**
| Modus | Beschreibung |
|---|---|
| `Normal` | WW nur in konfigurierten Zeitfenstern |
| `Komfort` | WW permanent aktiv (mehr Verbrauch) |
| `Eco` | Absenkung auf reduzierten Sollwert außerhalb Zeitfenster |
| `Aus` | Deaktiviert (nicht empfohlen) |

> **Mit PV-Anlage:** Zeitfenster auf 10:00–15:00 legen, damit PV-Überschuss für WW genutzt wird. IDM unterstützt SG-Ready-Eingang für smarte PV-Integration.

---

## 3. Legionellenschutz

Navigator-Pfad: `Menü > Warmwasser > Legionellenschutz`

| Parameter | Navigator-Name | Wert |
|---|---|---|
| Legionellenschutz aktiv | `Legionellenschutz` | **EIN** |
| Temperatur | `Legionellen Solltemp.` | **60°C** (min. laut DVGW W551) |
| Intervall | `Legionellen Intervall` | **7 Tage** |
| Startzeit | `Legionellen Startzeit` | **02:00 Uhr** |
| Warmhaltezeit | `Legionellen Haltezeit` | **30 Minuten** bei 60°C |
| Heizquelle | `Legionellen Quelle` | **Elektroheizstab** |

> Die Terra ML 6 kann je nach Außentemperatur nur bis ~55–58°C VL liefern.
> Für Legionellenschutz auf 60°C schaltet der **integrierte Elektroheizstab** automatisch zu.
> DVGW W551: Speicher >400 L müssen mind. wöchentlich auf 60°C erhitzt werden.

---

## 4. Schnellaufheizung / Boost

Navigator-Pfad: `Menü > Warmwasser > Sofortaufheizung`

| Parameter | Navigator-Name | Wert |
|---|---|---|
| Sofortaufheizung | `WW Sofort` / `Boost` | Einmalige Aufheizung auf Sollwert |
| Boost-Temperatur | `WW Boost Sollwert` | 55–60°C (einmalig) |
| Boost-Dauer | automatisch | Bis Solltemp. erreicht, dann zurück zu Normal |

> Auch als "Party"-Funktion oder "1x Aufheizen" bezeichnet.

---

## 5. Wärmepumpe vs. Elektroheizstab

Navigator-Pfad: `Menü > Warmwasser > Einstellungen > Heizstab`

| Situation | Quelle | Einstellung |
|---|---|---|
| Normalbetrieb bis 55°C | **Wärmepumpe** | Priorität WP |
| AT unter –5°C | WP + Heizstab parallel | Bivalenzpunkt –5°C |
| Legionellenschutz 60°C | **Elektroheizstab** | Automatisch via Navigator |
| Boost/Sofortaufheizung | WP, ggf. Heizstab | Je nach Einstellung |

**Heizstab-Parameter:**
| Parameter | Navigator-Name | Empfehlung |
|---|---|---|
| Heizstab-Freigabe | `Heizstab Freigabe` | Nur Legionellen + Notbetrieb |
| Bivalenzpunkt | `Bivalenz Temperatur` | **–5°C** Außentemperatur |
| Priorität | `Heizstab Prio` | WP bevorzugt (Eco-Modus) |

> COP Heizstab = 1,0 (reiner Strom) vs. WP im WW-Betrieb = 2,5–3,5.
> **Heizstab so selten wie möglich nutzen!**

---

## 6. Speichergrößen-Empfehlungen

| Haushaltsgröße | Speichervolumen | Hinweis |
|---|---|---|
| 1–2 Personen | 150–200 L | Kompakt, schnelle Aufheizung |
| 3–4 Personen | **200–300 L** | Standard EFH |
| 4–6 Personen | 300–400 L | Ideal mit PV/Solar |
| 6+ Personen / Solar | 400–500+ L | Pufferspeicher sinnvoll |

**Faustformel:** 50–70 L/Person, mit PV eher 80–100 L/Person.

> Die Terra ML 6 Complete hat je nach Ausführung einen integrierten Schichtspeicher (170–300 L). Externer Pufferspeicher erweiterbar.

---

## 7. PV & Solar-Integration

Navigator-Pfad: `Menü > Warmwasser > Solar` / `Menü > Anlageneinstellungen > Externe Quellen`

| Parameter | Navigator-Name | Beschreibung |
|---|---|---|
| Solar aktiv | `Solar Freigabe` | Solarthermie aktivieren |
| Solar Vorrang | `Solar Prio` | Solar vor WP-Aufheizung |
| WP-Sperrtemperatur | `WW Solar Sperr Temp.` | WP sperrt, wenn Speicher schon warm genug (z.B. 45°C) |

**SG-Ready-Eingang (für PV-Überschuss):**
| Kontakt | Bedeutung |
|---|---|
| Kontakt 1 | EVU-Sperre – WP pausiert |
| Kontakt 2 | Einschaltempfehlung – WP erhöhter Betrieb |
| Kontakt 1+2 | Zwangsbetrieb mit erhöhter Solltemperatur |

**Empfehlung PV + IDM Terra ML:**
1. SG-Ready über Energiemanager steuern (SMA, Fronius, E3/DC)
2. Bei PV-Überschuss: WW-Sollwert temporär auf 55°C erhöhen
3. Speichergröße großzügig wählen (300+ L) für PV-Tagespuffer

---

## Grundkonfiguration (Empfehlung)

```
WW Sollwert:              50°C
WW Hysterese:             5 K  (Aufheizung ab 45°C)
WW Max. Temp.:            60°C
Zeitfenster 1:            04:00–06:00 Uhr
Zeitfenster 2:            10:00–14:00 Uhr (PV)
Betriebsart:              Normal / Eco
Legionellenschutz:        EIN
Legionellen Solltemp.:    60°C
Legionellen Intervall:    7 Tage
Legionellen Startzeit:    02:00 Uhr
Legionellen Quelle:       Elektroheizstab
Heizstab Freigabe:        Nur Legionellen + Notbetrieb
Bivalenz Temperatur:      -5°C Außentemperatur
Solar Prio:               EIN (falls Solarthermie vorhanden)
SG-Ready:                 EIN (falls PV vorhanden)
```

---

## Weiterführende Quellen
- IDM Downloads: https://www.idm-energie.at/service/downloads/
- Haustechnikdialog Forum: https://www.haustechnikdialog.de/Forum/
- DVGW W551 (Legionellenschutz): https://www.dvgw.de/
- IDM Support: support@idm-energie.at / +43 5574 6888-0
