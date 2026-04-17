# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This repository contains a knowledge base and Modbus TCP monitoring tool for an **IDM Terra ML 6 Complete** air-to-water heat pump (Luft-Wasser-Wärmepumpe, Split-System) controlled by an **IDM Navigator 1.7**.

## Running the Monitor

```bash
# Install dependency
pip install pymodbus

# One-time snapshot
python monitor.py --once

# Continuous monitoring (default: 30s interval)
python monitor.py

# Custom interval, no color, no logging
python monitor.py --interval 60 --no-color --no-log

# Different host
python monitor.py --host 192.168.178.XX
```

Logs are written to `logs/wp_YYYY-MM.csv` (monthly files, auto-created).

## Architecture

- `monitor.py` — Main monitoring script. Connects via Modbus TCP, reads all registers, prints a colored terminal dashboard, optionally logs to CSV.
- `modbus_test.py` — Minimal standalone test to verify Modbus connectivity.
- `logs/` — CSV output directory (gitignored, created at runtime).
- `Navigator/` — Screenshots of the Navigator 1.7 UI (PNG, reference only).
- `pdf/` — Official IDM manuals including `Modbus TCP_Navigator 1.7_DE.pdf` (authoritative register map).
- `*.md` — Knowledge base files (see `INDEX.md` for overview).

## Modbus Connection

| Parameter | Value |
|---|---|
| Host | 192.168.178.29 |
| Port | 502 |
| Unit ID | 1 |
| Protocol | Modbus TCP |

Function codes used:
- **FC 04** — Read Input Registers (RO): Messwerte & Status, Adressbereich 1000–1524
- **FC 03 / 06** — Read/Write Holding Registers (RW): Sollwerte & Betriebsarten, ab 2000

Data types:
- **FLOAT** (IEEE 754): 2 consecutive registers, big-endian mit getauschten Words (Low-Word zuerst laut IDM-Doku)
- **UCHAR / WORD**: 1 Register, unsigned oder signed (≥ 32768 = negativ)

Enable Modbus on the device: `Navigator > Einstellungen > Gebäudeleittechnik > Modbus TCP = Ein`

## Key Register Map

Gegen das PDF (`pdf/Modbus TCP_Navigator 1.7_DE.pdf`) abgeglichen und am Gerät verifiziert (Stand 2026-04-17). Die vollständige Tabelle steht in [`modbus_tcp_navigator.md`](modbus_tcp_navigator.md).

### Input Register — FLOAT (FC 04, RO)

| Address | Variable | Description |
|---|---|---|
| 1000 | at_aktuell | Außentemperatur |
| 1002 | wp_vorlauf | Wärmepumpen-Vorlauftemperatur |
| 1004 | hgl_vorlauf | HGL-Vorlauftemperatur |
| 1006 | wq_austritt | Wärmequellenaustrittstemperatur |
| 1008 | wp_ruecklauf | WP-Rücklauf / Wärmespeicher |
| 1010 | kaeltespeicher | Kältespeichertemperatur |
| 1012 | ww_speicher | Trinkwassererwärmertemperatur |
| 1014 | ww_zapf | Frischwasserzapftemperatur |
| 1016 | hka_vl | Heizkreis A Vorlauftemperatur |
| 1030 | hka_raum | Heizkreis A Raumgerät |
| 1044 | heissgas | Heißgastemperatur |
| 1046 | feuchte | Feuchtesensor (% r.F.) |
| 1048 | luft_ansaug | Luftansaugtemperatur |
| 1050 | luft_wt | Luftwärmetauschertemperatur |
| 1060 | at_gemittelt | Gemittelte Außentemperatur |
| 1072 | leistung | Wärmemenge Momentanleistung (kW) |
| 1078 | energie_heizen | Wärmemenge Heizen gesamt (kWh) |
| 1082 | energie_kuehlen | Wärmemenge Kühlen gesamt (kWh) |

### Input Register — UCHAR-Status (FC 04, RO, ab 1500)

| Address | Variable | Description |
|---|---|---|
| 1500 | stoerungsnr | Aktuelle Störungsnummer |
| 1501 | wp_modus | Betriebsart WP (0=AUS, 1=Heizen, 2=Kühlen, 4=Vorrang, 8=Abtauen) |
| 1502 | hka_status | Status Heizkreis A (0–2) |
| 1509 | verdichter1 | Status Verdichter 1 (0=Aus, 1=Ein) |
| 1513 | ladepumpe | Status Ladepumpe (0=Aus, 1=Betrieb, 2=Störung) |
| 1518 | stufen_heizen | Anzahl laufender Verdichterstufen Heizen |
| 1523 | sg_status | Smart-Grid-Status (0–3) |

### Holding Register (FC 03/06, RW, ab 2000)

⚠️ Max. 300.000 Schreibzyklen pro Register — nicht in Tight Loops beschreiben.

| Address | Variable | Description |
|---|---|---|
| 2000 | sys_betriebsart | Betriebsart System (0=AUS, 1=Automatik, 2=NurWW, 3=Einmalige BW-Ladung) |
| 2002 | hka_betriebsart | Betriebsart HK A (0=AUS, 1=Zeitprogramm, 2=Normal, 3=ECO, 4=Manuell Heizen) |
| 2016 | hka_raumsoll_normal | Raumsoll Heizen Normal HK A (°C, 15–30) |
| 2030 | hka_raumsoll_eco | Raumsoll Heizen ECO HK A (°C, 10–25) |
| 2044 | hka_heizkurve | Heizkurve HK A (0.1–3.5) |
| 2058 | hka_heizgrenze | Heizgrenze HK A (°C, 0–50) |
| 2146 | bivalenz1 | Bivalenzpunkt 1 (°C, −20…20) |
| 2150 | solar_betriebsart | Betriebsart Solar |
| 2152 | frischwasser_soll | Frischwasser-Solltemperatur (°C, 35–60) |

### Hinweise

- Die ältere Tabelle in dieser Datei enthielt Adressen (1005, 1052, 1060=Luftansaug, 1090, 74) die entweder nicht existieren oder anders belegt sind als dort beschrieben. Das Mapping in [`src/registers.py`](src/registers.py) übernimmt diese Fehler teilweise — vor Verwendung prüfen/korrigieren.
- Beim Lesen von 1090 antwortet der Navigator mit Exception Code 2 (Illegal Data Address) — die WP-Betriebsart steht auf **1501**.
- Die "Betriebsart System" aus dem Menü ist das Holding-Register **2000**, nicht 1005.
