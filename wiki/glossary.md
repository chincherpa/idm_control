---
name: Glossary
description: German ⇄ English heat-pump vocabulary + Navigator menu names used throughout code and docs.
---

# Glossary

The code, comments, and domain docs are **German** (device UI language). This page maps the vocabulary.

## Heat-pump terms

| German | English | Notes |
|---|---|---|
| Wärmepumpe (WP) | Heat pump |  |
| Luft-Wasser-Wärmepumpe | Air-to-water heat pump |  |
| Vorlauf / Rücklauf | Flow / Return | Pipe side: supply to heating / return from heating |
| Heizkreis (HK) | Heating circuit | This system has *Heizkreis A* |
| Heizkurve | Heating curve | Ambient-temp → flow-temp function |
| Heizgrenze | Heating limit | Ambient temp above which heating is disabled |
| Puffer / Wärmespeicher | Buffer / Thermal store |  |
| Trinkwassererwärmer | DHW cylinder | "Brauchwasser" = tap/drinking water |
| Legionellenschutz | Legionella protection | Weekly high-temp cycle |
| Bivalenzpunkt | Bivalence point | Temp at which electric backup kicks in |
| Verdichter | Compressor |  |
| Heißgas | Hot gas |  |
| Wärmequelle | Heat source | On split system = outdoor unit |
| Abtauen | Defrost |  |
| Sollwert / Istwert | Setpoint / Actual value |  |
| Raumsoll | Room setpoint |  |
| Nachtabsenkung | Night setback |  |
| Störung | Fault |  |
| Smart-Grid / SG | Smart grid | PV-coupled operating modes 0–3 |
| Frischwasser | Fresh water (on-demand DHW) |  |
| Gebäudeleittechnik (GLT) | Building management system | Modbus lives under this menu |

## Operating modes

### System (Register 2000)

| Code | German | Meaning |
|---|---|---|
| 0 | AUS | Off |
| 1 | Automatik | Auto |
| 2 | Nur Warmwasser | DHW only |
| 3 | Einmalige Brauchwasserladung | One-shot DHW load |

### Heizkreis A (Register 2002)

| Code | German |
|---|---|
| 0 | AUS |
| 1 | Zeitprogramm |
| 2 | Normal |
| 3 | ECO |
| 4 | Manuell Heizen |

### WP-Betriebsart — live status (Register 1501)

| Code | German |
|---|---|
| 0 | Aus |
| 1 | Heizen |
| 2 | Kühlen |
| 4 | Vorrang (WW-Priorität) |
| 8 | Abtauen |

## Navigator menu path — enabling Modbus

`Einstellungen → Gebäudeleittechnik → Modbus TCP → Ein`
