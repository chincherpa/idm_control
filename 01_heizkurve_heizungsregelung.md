# IDM Terra ML 6 Complete – Heizkurve & Heizungsregelung

> Quellenbasis: KI-Trainingswissen (Stand Aug 2025) + allgemeine Wärmepumpenprinzipien.
> Parameternamen können je nach Navigator-Softwareversion abweichen.
> Zur Verifikation: https://www.idm-energie.at/downloads

---

## 1. Heizkurvenneigung (Steilheit)

Navigator-Parameter: **"Neigung"** oder **"Steilheit"** (je nach Version auch "Kennliniensteilheit")

| Heizungssystem | Empfohlene Neigung | Vorlauftemperaturbereich |
|---|---|---|
| Fußbodenheizung (FBH) | **0,2 – 0,4** | 25–40°C |
| Niedertemperatur-Heizkörper | **0,5 – 0,8** | 40–55°C |
| Standard-Heizkörper (alt) | **0,8 – 1,2** | 55–70°C |

**Typischer Startwert FBH Mitteleuropa:** `0,3 – 0,4`

**Diagnose:**
- Kurve zu flach → Räume bei Kälte zu kalt → Neigung erhöhen
- Kurve zu steil → Räume bei mildem Wetter überhitzen → Neigung verringern

---

## 2. Vorlauftemperatur-Grenzen

Navigator: Bereich "Heizkreis" → "Grenzwerte"

| Parameter | Einstellbereich | Empfehlung FBH | Empfehlung Heizkörper |
|---|---|---|---|
| VL-Temperatur Minimum | 15–35°C | 20–25°C | 30–35°C |
| VL-Temperatur Maximum | 35–65°C | **35–40°C** | 55–60°C |
| Auslegungstemperatur (bei -12°C AT) | — | 35°C | 55°C |

> Die IDM Terra ML ist als Niedertemperatur-WP optimiert. COP sinkt deutlich bei VL > 45°C.
> Ziel: **VL-Maximum so niedrig wie möglich**, dass die Heizlast noch gedeckt wird.

---

## 3. Parallelverschiebung (Offset)

Navigator: **"Parallelverschiebung"** oder **"Raumtemperaturkorrektur"**

Verschiebt die gesamte Heizkurve vertikal, ohne Steilheit zu ändern.

| Situation | Maßnahme |
|---|---|
| Räume überall ~1°C zu kalt | +2 bis +3 K |
| Räume überall ~1°C zu warm | -2 bis -3 K |

- **Ausgangswert:** 0 K
- **Anpassung:** Schritte von 1–2 K, dann 24h beobachten

---

## 4. Nachtabsenkung / Absenkmodus

Navigator: Bereich "Betriebsarten" / "Zeitprogramm"

| Modus | Empfehlung |
|---|---|
| Absenkmodus (VL -5 K) | Für gut gedämmte FBH-Gebäude **nicht empfohlen** |
| Eco/Nachtmodus (reduzierte VL) | Nur bei sehr gut gedämmten Gebäuden sinnvoll |
| Nacht-Aus | **Nicht empfohlen** – Wiederaufheizung teuer & komfortarm |

> **Wichtig:** FBH hat hohe thermische Trägheit – Nachtabsenkung oft kontraproduktiv.
> Besser: **konstanter Betrieb** mit moderater Vorlauftemperatur.
> Wenn Absenkung: max. –3 bis –5 K, Aufheizstart ~2h vor Nutzungszeit.

---

## 5. Raumthermostat-Integration

| Variante | Navigator-Parameter | Empfehlung |
|---|---|---|
| Raumtemperaturfühler (empfohlen) | "Raumtemperatur-Einfluss" (Wert 0,5–2,0) | Kältesten/repräsentativsten Raum wählen |
| Raumthermostat (schaltend) | Eingang "Anforderung Heizkreis" | Einfache Lösung |
| Nur witterungsgeführt | Standardmodus | Für FBH oft ausreichend |

**Raumtemperatureinfluss:** 1,0 = 1 K Raumabweichung → 1 K VL-Korrektur

**Fühlerplatzierung:** Nicht in der Nähe von Heizkörpern oder bei Sonneneinstrahlung.

---

## 6. Beispielkonfigurationen für Mitteleuropa

Auslegungs-Außentemperatur: –12°C bis –16°C je nach Region

### Neubau mit FBH (gut gedämmt, KfW55-Niveau)
| Parameter | Wert |
|---|---|
| Heizkurven-Neigung | 0,30 |
| Parallelverschiebung | 0 K |
| VL-Minimum | 20°C |
| VL-Maximum | 38°C |
| Auslegungs-AT | –12°C |
| Nachtabsenkung | aus (oder max. –3 K) |
| Raumtemperatur-Soll | 21°C |

### Altbau mit Heizkörpern (modernisiert)
| Parameter | Wert |
|---|---|
| Heizkurven-Neigung | 0,70–0,90 |
| Parallelverschiebung | 0 K (nach Abgleich anpassen) |
| VL-Minimum | 30°C |
| VL-Maximum | 55°C |
| Auslegungs-AT | –12°C |
| Nachtabsenkung | –5 K (optional) |

---

## 7. Optimierungsreihenfolge

1. **Hydraulischen Abgleich** durchführen – ohne Abgleich ist Heizkurve nicht sinnvoll einstellbar
2. Heizkurve iterativ anpassen: AT beobachten → 24–48h warten → Neigung/Offset in kleinen Schritten
3. **Spreizung prüfen:** IDM empfiehlt 3–7 K (VL–RL). Zu hoch = zu geringer Durchfluss
4. Smart Grid / EVU-Sperre konfigurieren für günstige Stromtarife
5. Navigator-Logbuch analysieren: Taktung (häufiges Ein/Aus) erkennen und vermeiden

---

## Weiterführende Quellen
- IDM Downloads/Anleitungen: https://www.idm-energie.at/downloads
- IDM Terra ML Produktseite: https://www.idm-energie.at/produkte/waermepumpen/terra-ml
- Haustechnikdialog Forum IDM: https://www.haustechnikdialog.de/Forum/p/IDM
- Heizkurven-Grundlagen: https://www.energie-experten.org/heizung/waermepumpe/heizkurve
