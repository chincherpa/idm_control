# IDM Navigator mit MODBUS TCP – Installationsanleitung

**Quelle:** `pdf/ma_de_812049_Modbus TCP_Navigator 1.0 und 1.7.pdf`
**Dokument-Nr.:** 812049_Rev.1 – Originalanleitung
**Stand:** 13.06.2016
**Software-Version:** ab N1.7v bzw. N1.7MLg
**Hersteller:** IDM Energiesysteme GmbH, Matrei in Osttirol

---

## Inhaltsverzeichnis

1. [Allgemeine Informationen](#1-allgemeine-informationen)
2. [Installation](#2-installation)
3. [Parameterliste](#3-parameterliste)
   - [Input Register (FC 04)](#31-input-register-fc-04---read-input-register)
   - [Status-Register (UCHAR)](#32-status-register-uchar-ab-1500)
   - [Holding Register (FC 03/06)](#33-holding-register-fc-0306---readwrite-holding-register)
   - [Coils (FC 01/05)](#34-coils-fc-0105---readwrite-single-coil)
4. [Datentypen](#4-datentypen)

---

## 1. Allgemeine Informationen

### 1.1 Allgemein

Diese Unterlage enthält wichtige Hinweise für die korrekte Installation und den funktionellen Betrieb der MODBUS-TCP-Anbindung einer IDM-Wärmepumpe über den IDM Navigator.

### 1.2 Netzwerkinstallation

Für die Einbindung der Wärmepumpe in ein Netzwerk sind Kenntnisse auf dem Gebiet Netzwerktechnik notwendig. In dieser Anleitung sind nur einige Möglichkeiten dargestellt; die Einbindung kann auch über andere Varianten erfolgen.

> ⚠️ **Wichtig:** Bei unzureichenden Netzwerkkenntnissen wird die Hilfe eines Netzwerktechnikers empfohlen.

---

## 2. Installation

### 2.1 Beschreibung

Über den IDM Navigator kann eine MODBUS-TCP-Anbindung realisiert werden. Dazu wird ein Anschluss der Wärmepumpe an ein LAN-Netzwerk benötigt.

### 2.2 Netzwerkanschluss

Die Navigator-Hauptplatine wird mit einem Netzwerkkabel an einen Switch, Hub oder Router angeschlossen. Eine direkte Verbindung Wärmepumpe ↔ Computer über ausgekreuztes Netzwerkkabel ist ebenfalls möglich.

- **Anschluss:** Buchse **LAN X33** auf der Navigator-Hauptplatine
- **Kabelführung:** durch die Durchführung für Fühlerkabel aus dem Schaltschrank

**LED-Statusanzeige an der Buchse:**

| LED | Bedeutung |
|---|---|
| Gelb (1) | leuchtet, wenn Netzwerkverbindung besteht |
| Grün (2) | blinkt bei Datenaustausch |

> ⚠️ **Vor Installation des Netzwerkkabels muss die Anlage stromlos geschaltet werden!**

> ⚠️ **Das Kabel darf ausschließlich an Buchse LAN X33 angesteckt werden – andernfalls droht Zerstörung der Hauptplatine!**

### 2.3 Konfiguration für lokalen Netzwerkzugriff

Am Navigator müssen **Local IP** und **Subnetmask** eingegeben werden. Das Standardgateway ist im lokalen Netzwerk nicht relevant (beliebiger Wert möglich).

**Ablauf:**

1. Hauptmenü → Menüpunkt **„Information"** mit Pfeiltasten markieren → rechte Auswahltaste (*enter*).
2. Menüpunkt **„Netzwerkeinstellung"** markieren → Auswahltaste (*enter*).
3. Rechte Funktionstaste (*ändern*) drücken – der Cursor springt auf die erste 3-stellige Zahl der Local IP.
4. Mit Pfeiltasten (hoch/runter) jede 3-stellige Zahl einstellen, mit rechter Funktionstaste (▬►) weiterspringen.
5. Nach der letzten Zahl des Standardgateway wird die rechte Funktionstaste zu *speichern* – speichert alle Adressen.

**Netzwerkparameter:**

| Parameter | Wert |
|---|---|
| TCP-Port | **502** |
| Protokoll | MODBUS TCP |

> ℹ️ MODBUS TCP und **myIDM** funktionieren parallel, wenn dasselbe Netzwerk und dieselbe IP-Adresse verwendet werden.

---

## 3. Parameterliste

### 3.1 Input Register (FC 04 - READ INPUT REGISTER)

Funktionscode **04** – nur lesend (RO). Alle Temperaturwerte in `[°C]`, Wärmemengen in `[kW]` / `[kWh]`.

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|
| 1 | 1000 | 3E8 | FLOAT | RO | Außentemperatur | °C |
| 2 | 1002 | 3EA | FLOAT | RO | Wärmepumpen-Vorlauftemperatur | °C |
| 3 | 1004 | 3EC | FLOAT | RO | HGL-Vorlauftemperatur | °C |
| 4 | 1006 | 3EE | FLOAT | RO | Wärmequellenaustrittstemperatur | °C |
| 5 | 1008 | 3F0 | FLOAT | RO | Wärmepumpen-Rücklauftemperatur / Wärmespeichertemperatur | °C |
| 6 | 1010 | 3F2 | FLOAT | RO | Kältespeichertemperatur | °C |
| 7 | 1012 | 3F4 | FLOAT | RO | Trinkwassererwärmertemperatur | °C |
| 8 | 1014 | 3F6 | FLOAT | RO | Frischwasserzapftemperatur | °C |
| 9 | 1016 | 3F8 | FLOAT | RO | Heizkreis A Vorlauftemperatur | °C |
| 10 | 1018 | 3FA | FLOAT | RO | Heizkreis B Vorlauftemperatur | °C |
| 11 | 1020 | 3FC | FLOAT | RO | Heizkreis C Vorlauftemperatur | °C |
| 12 | 1022 | 3FE | FLOAT | RO | Heizkreis D Vorlauftemperatur | °C |
| 13 | 1024 | 400 | FLOAT | RO | Heizkreis E Vorlauftemperatur | °C |
| 14 | 1026 | 402 | FLOAT | RO | Heizkreis F Vorlauftemperatur | °C |
| 15 | 1028 | 404 | FLOAT | RO | Heizkreis G Vorlauftemperatur | °C |
| 16 | 1030 | 406 | FLOAT | RO | Heizkreis A Raumgerät | °C |
| 17 | 1032 | 408 | FLOAT | RO | Heizkreis B Raumgerät | °C |
| 18 | 1034 | 40A | FLOAT | RO | Heizkreis C Raumgerät | °C |
| 19 | 1036 | 40C | FLOAT | RO | Heizkreis D Raumgerät | °C |
| 20 | 1038 | 40E | FLOAT | RO | Heizkreis E Raumgerät | °C |
| 21 | 1040 | 410 | FLOAT | RO | Heizkreis F Raumgerät | °C |
| 22 | 1042 | 412 | FLOAT | RO | Heizkreis G Raumgerät | °C |
| 23 | 1044 | 414 | FLOAT | RO | Heißgastemperatur | °C |
| 24 | 1046 | 416 | FLOAT | RO | Feuchtesensor | % r.F. |
| 25 | 1048 | 418 | FLOAT | RO | Luftansaugtemperatur | °C |
| 26 | 1050 | 41A | FLOAT | RO | Luftwärmetauschertemperatur | °C |
| 27 | 1052 | 41C | FLOAT | RO | Solar-Kollektortemperatur | °C |
| 28 | 1054 | 41E | FLOAT | RO | Solar-Ladetemperatur | °C |
| 29 | 1056 | 420 | FLOAT | RO | Solar-Kollektorrücklauftemperatur | °C |
| 30 | 1058 | 422 | FLOAT | RO | Solar-Wärmequellenreferenztemperatur / Pooltemperatur | °C |
| 31 | 1060 | 424 | FLOAT | RO | Gemittelte Außentemperatur | °C |
| 32 | 1062 | 426 | FLOAT | RO | Wärmequelleneintrittstemperatur | °C |
| 33 | 1064 | 428 | FLOAT | RO | IDM Systemkühlung – Ladefühler Kühlen | °C |
| 34 | 1066 | 42A | FLOAT | RO | IDM Systemkühlung – Rückkühlfühler | °C |
| 35 | 1068 | 42C | FLOAT | RO | Wärmemenge Wärmepumpenvorlauf *(nur Navigator 1.0)* | kW |
| 36 | 1070 | 42E | FLOAT | RO | Wärmemenge HGL-Vorlauf *(nur Navigator 1.0)* | kW |
| 37 | 1072 | 430 | FLOAT | RO | Wärmemenge Momentanleistung | kW |
| 38 | 1074 | 432 | FLOAT | RO | Wärmemenge Solar | kW |
| 39 | 1076 | 434 | FLOAT | RO | Wärmemenge gesamt *(nur Navigator 1.0)* | kWh |
| 40 | 1078 | 436 | FLOAT | RO | Wärmemenge Heizen gesamt | kWh |
| 41 | 1080 | 438 | FLOAT | RO | Wärmemenge HGL gesamt *(nur Navigator 1.0)* | kWh |
| 42 | 1082 | 43A | FLOAT | RO | Wärmemenge Kühlen gesamt | kWh |
| 43 | 1084 | 43C | FLOAT | RO | Wärmemenge Solar gesamt | kWh |
| 44 | 1086 | 43E | FLOAT | RO | Summe Durchflussmengenzähler Grundwasserpumpe *(TERRA SW Max mit Navigator 1.7)* | – |
| 45 | 1088 | 440 | FLOAT | RO | Betriebsstundenzähler Wärmequellenpumpe *(bei Grundwasseranlagen)* | – |

### 3.2 Status-Register (UCHAR ab 1500)

Weiterhin FC 04 (RO), jedoch 1-Register-UCHAR-Werte.

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Min | Max |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|
| 46 | 1500 | 5DC | UCHAR | RO | Aktuelle Störungsnummer | – | – |
| 47 | 1501 | 5DD | UCHAR | RO | Betriebsart Wärmepumpe (0=AUS, 1=Heizen, 2=Kühlen, 4=Vorrang, 8=Abtauen) | 0 | 8 |
| 48 | 1502 | 5DE | UCHAR | RO | Status Heizkreis A | 0 | 2 |
| 49 | 1503 | 5DF | UCHAR | RO | Status Heizkreis A *(kein HK B bei Navigator 1.7)* | 0 | 2 |
| 50 | 1504 | 5E0 | UCHAR | RO | Status Heizkreis C | 0 | 2 |
| 51 | 1505 | 5E1 | UCHAR | RO | Status Heizkreis D | 0 | 2 |
| 52 | 1506 | 5E2 | UCHAR | RO | Status Heizkreis E | 0 | 2 |
| 53 | 1507 | 5E3 | UCHAR | RO | Status Heizkreis F | 0 | 2 |
| 54 | 1508 | 5E4 | UCHAR | RO | Status Heizkreis G | 0 | 2 |
| 55 | 1509 | 5E5 | UCHAR | RO | Status Verdichter 1 (0=Aus, 1=Ein) | 0 | 1 |
| 56 | 1510 | 5E6 | UCHAR | RO | Status Verdichter 2 (siehe 1509) | 0 | 1 |
| 57 | 1511 | 5E7 | UCHAR | RO | Status Verdichter 3 (siehe 1509) | 0 | 1 |
| 58 | 1512 | 5E8 | UCHAR | RO | Status Verdichter 4 (siehe 1509) | 0 | 1 |
| 59 | 1513 | 5E9 | UCHAR | RO | Status Ladepumpe (0=Aus, 1=Betrieb, 2=Störung) | 0 | 2 |
| 60 | 1514 | 5EA | UCHAR | RO | Status Wärmequellenpumpe (siehe 1513) | 0 | 2 |
| 61 | 1515 | 5EB | UCHAR | RO | Status Zwischenkreispumpe (siehe 1513) | 0 | 2 |
| 62 | 1516 | 5EC | UCHAR | RO | Status ISC-Kältespeicherpumpe (siehe 1513) | 0 | 2 |
| 63 | 1517 | 5ED | UCHAR | RO | Status ISC-Rückkühlpumpe (siehe 1513) | 0 | 2 |
| 64 | 1518 | 5EE | UCHAR | RO | Anzahl laufender Verdichterstufen Heizen gesamt | 0 | 12 |
| 65 | 1519 | 5EF | UCHAR | RO | Anzahl laufender Verdichterstufen Kühlen gesamt | 0 | 12 |
| 66 | 1520 | 5F0 | UCHAR | RO | Anzahl laufender Verdichterstufen Vorrang gesamt | 0 | 12 |
| 67 | 1521 | 5F1 | UCHAR | RO | Betriebsart Kaskade | 0 | 8 |
| 68 | 1522 | 5F2 | UCHAR | RO | Betriebsart Solar | 0 | 17 |
| 69 | 1523 | 5F3 | UCHAR | RO | Smart Grid Status | 0 | 3 |
| 70 | 1524 | 5F4 | UCHAR | RO | IDM Systemkühlung (ISC) Modus | 0 | 8 |

### 3.3 Holding Register (FC 03/06 - READ/WRITE HOLDING REGISTER)

> ⚠️ **Wichtiger Hinweis:** RW-Register sind nur **beschränkt beschreibbar**. Werte werden bei Änderung in den EEPROM des Navigators geschrieben (gleiche Werte werden **nicht** geschrieben).
> **Maximale Schreibzyklen pro Register: 300 000** – permanente Änderungen können zur Zerstörung des Speichers führen!

#### 3.3.1 System- und Heizkreis-Betriebsarten

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 1 | 2000 | 7D0 | UCHAR | RW | Betriebsart System<br>(0=AUS, 1=Automatik, 2=Nur Warmwasser, 3=Einmalige Brauchwasserladung) | PROG0 | 0 | 3 | 1 | – |
| 2 | 2002 | 7D2 | UCHAR | RW | Betriebsart Heizkreis A<br>(0=AUS, 1=Zeitprogramm, 2=Normal, 3=ECO, 4=Manuel Heizen) | HKA01 | 0 | 4 | 1 | – |
| 3 | 2004 | 7D4 | UCHAR | RW | Betriebsart Heizkreis B (siehe 2002) | HKB01 | 0 | 4 | 1 | – |
| 4 | 2006 | 7D6 | UCHAR | RW | Betriebsart Heizkreis C (siehe 2002) | HKC01 | 0 | 4 | 1 | – |
| 5 | 2008 | 7D8 | UCHAR | RW | Betriebsart Heizkreis D (siehe 2002) | HKD01 | 0 | 4 | 1 | – |
| 6 | 2010 | 7DA | UCHAR | RW | Betriebsart Heizkreis E (siehe 2002) | HKE01 | 0 | 4 | 1 | – |
| 7 | 2012 | 7DC | UCHAR | RW | Betriebsart Heizkreis F (siehe 2002) | HKF01 | 0 | 4 | 1 | – |
| 8 | 2014 | 7DE | UCHAR | RW | Betriebsart Heizkreis G (siehe 2002) | HKG01 | 0 | 4 | 1 | – |

#### 3.3.2 Raumsolltemperaturen Heizen Normal

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 9 | 2016 | 7E0 | FLOAT | RW | Raumsolltemp. Heizen Normal HK A | HKA04 | 15 | 30 | 22 | °C |
| 10 | 2018 | 7E2 | FLOAT | RW | Raumsolltemp. Heizen Normal HK B | HKB04 | 15 | 30 | 22 | °C |
| 11 | 2020 | 7E4 | FLOAT | RW | Raumsolltemp. Heizen Normal HK C | HKC04 | 15 | 30 | 22 | °C |
| 12 | 2022 | 7E6 | FLOAT | RW | Raumsolltemp. Heizen Normal HK D | HKD04 | 15 | 30 | 22 | °C |
| 13 | 2024 | 7E8 | FLOAT | RW | Raumsolltemp. Heizen Normal HK E | HKE04 | 15 | 30 | 22 | °C |
| 14 | 2026 | 7EA | FLOAT | RW | Raumsolltemp. Heizen Normal HK F | HKF04 | 15 | 30 | 22 | °C |
| 15 | 2028 | 7EC | FLOAT | RW | Raumsolltemp. Heizen Normal HK G | HKG04 | 15 | 30 | 22 | °C |

#### 3.3.3 Raumsolltemperaturen Heizen ECO

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 16 | 2030 | 7EE | FLOAT | RW | Raumsolltemp. Heizen ECO HK A | HKA05 | 10 | 25 | 18 | °C |
| 17 | 2032 | 7F0 | FLOAT | RW | Raumsolltemp. Heizen ECO HK B | HKB05 | 10 | 25 | 18 | °C |
| 18 | 2034 | 7F2 | FLOAT | RW | Raumsolltemp. Heizen ECO HK C | HKC05 | 10 | 25 | 18 | °C |
| 19 | 2036 | 7F4 | FLOAT | RW | Raumsolltemp. Heizen ECO HK D | HKD05 | 10 | 25 | 18 | °C |
| 20 | 2038 | 7F6 | FLOAT | RW | Raumsolltemp. Heizen ECO HK E | HKE05 | 10 | 25 | 18 | °C |
| 21 | 2040 | 7F8 | FLOAT | RW | Raumsolltemp. Heizen ECO HK F | HKF05 | 10 | 25 | 18 | °C |
| 22 | 2042 | 7FA | FLOAT | RW | Raumsolltemp. Heizen ECO HK G | HKG05 | 10 | 25 | 18 | °C |

#### 3.3.4 Heizkurven

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|
| 23 | 2044 | 7FC | FLOAT | RW | Heizkurve HK A | HKA10 | 0,1 | 3,5 | 0,8 |
| 24 | 2046 | 7FE | FLOAT | RW | Heizkurve HK B | HKB10 | 0,1 | 3,5 | 0,8 |
| 25 | 2048 | 800 | FLOAT | RW | Heizkurve HK C | HKC10 | 0,1 | 3,5 | 0,8 |
| 26 | 2050 | 802 | FLOAT | RW | Heizkurve HK D | HKD10 | 0,1 | 3,5 | 0,8 |
| 27 | 2052 | 804 | FLOAT | RW | Heizkurve HK E | HKE10 | 0,1 | 3,5 | 0,8 |
| 28 | 2054 | 806 | FLOAT | RW | Heizkurve HK F | HKF10 | 0,1 | 3,5 | 0,8 |
| 29 | 2056 | 808 | FLOAT | RW | Heizkurve HK G | HKG10 | 0,1 | 3,5 | 0,8 |

#### 3.3.5 Heizgrenze

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 30 | 2058 | 80A | UCHAR | RW | Heizgrenze HK A | HKA08 | 0 | 50 | 25 | °C |
| 31 | 2060 | 80C | UCHAR | RW | Heizgrenze HK B | HKB08 | 0 | 50 | 25 | °C |
| 32 | 2062 | 80E | UCHAR | RW | Heizgrenze HK C | HKC08 | 0 | 50 | 25 | °C |
| 33 | 2064 | 810 | UCHAR | RW | Heizgrenze HK D | HKD08 | 0 | 50 | 25 | °C |
| 34 | 2066 | 812 | UCHAR | RW | Heizgrenze HK E | HKE08 | 0 | 50 | 25 | °C |
| 35 | 2068 | 814 | UCHAR | RW | Heizgrenze HK F | HKF08 | 0 | 50 | 25 | °C |
| 36 | 2070 | 816 | UCHAR | RW | Heizgrenze HK G | HKG08 | 0 | 50 | 25 | °C |

#### 3.3.6 Sollvorlauftemperatur Heizen (nur Konstantheizkreis)

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 37 | 2072 | 818 | UCHAR | RW | Sollvorlauf Heizen HK A | HKA03 | 20 | 90 | 45 | °C |
| 38 | 2074 | 81A | UCHAR | RW | Sollvorlauf Heizen HK B | HKB03 | 20 | 90 | 45 | °C |
| 39 | 2076 | 81C | UCHAR | RW | Sollvorlauf Heizen HK C | HKC03 | 20 | 90 | 45 | °C |
| 40 | 2078 | 81E | UCHAR | RW | Sollvorlauf Heizen HK D | HKD03 | 20 | 90 | 45 | °C |
| 41 | 2080 | 820 | UCHAR | RW | Sollvorlauf Heizen HK E | HKE03 | 20 | 90 | 45 | °C |
| 42 | 2082 | 822 | UCHAR | RW | Sollvorlauf Heizen HK F | HKF03 | 20 | 90 | 45 | °C |
| 43 | 2084 | 824 | UCHAR | RW | Sollvorlauf Heizen HK G | HKG03 | 20 | 90 | 45 | °C |

#### 3.3.7 Raumsolltemperaturen Kühlen Normal

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 44 | 2086 | 826 | FLOAT | RW | Raumsolltemp. Kühlen Normal HK A | HKA50 | 15 | 30 | 23 | °C |
| 45 | 2088 | 828 | FLOAT | RW | Raumsolltemp. Kühlen Normal HK B | HKB50 | 15 | 30 | 23 | °C |
| 46 | 2090 | 82A | FLOAT | RW | Raumsolltemp. Kühlen Normal HK C | HKC50 | 15 | 30 | 23 | °C |
| 47 | 2092 | 82C | FLOAT | RW | Raumsolltemp. Kühlen Normal HK D | HKD50 | 15 | 30 | 23 | °C |
| 48 | 2094 | 82E | FLOAT | RW | Raumsolltemp. Kühlen Normal HK E | HKE50 | 15 | 30 | 23 | °C |
| 49 | 2096 | 830 | FLOAT | RW | Raumsolltemp. Kühlen Normal HK F | HKF50 | 15 | 30 | 23 | °C |
| 50 | 2098 | 832 | FLOAT | RW | Raumsolltemp. Kühlen Normal HK G | HKG50 | 15 | 30 | 23 | °C |

#### 3.3.8 Raumsolltemperaturen Kühlen ECO

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 51 | 2100 | 834 | FLOAT | RW | Raumsolltemp. Kühlen ECO HK A | HKA51 | 15 | 30 | 25 | °C |
| 52 | 2102 | 836 | FLOAT | RW | Raumsolltemp. Kühlen ECO HK B | HKB51 | 15 | 30 | 25 | °C |
| 53 | 2104 | 838 | FLOAT | RW | Raumsolltemp. Kühlen ECO HK C | HKC51 | 15 | 30 | 25 | °C |
| 54 | 2106 | 83A | FLOAT | RW | Raumsolltemp. Kühlen ECO HK D | HKD51 | 15 | 30 | 25 | °C |
| 55 | 2108 | 83C | FLOAT | RW | Raumsolltemp. Kühlen ECO HK E | HKE51 | 15 | 30 | 25 | °C |
| 56 | 2110 | 83E | FLOAT | RW | Raumsolltemp. Kühlen ECO HK F | HKF51 | 15 | 30 | 25 | °C |
| 57 | 2112 | 840 | FLOAT | RW | Raumsolltemp. Kühlen ECO HK G | HKG51 | 15 | 30 | 25 | °C |

#### 3.3.9 Kühlgrenze

> Wird `0 °C` eingestellt, gilt keine Kühlgrenze.

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 58 | 2114 | 842 | UCHAR | RW | Kühlgrenze HK A | HKA58 | 0 | 36 | 25 | °C |
| 59 | 2116 | 844 | UCHAR | RW | Kühlgrenze HK B | HKB58 | 0 | 36 | 25 | °C |
| 60 | 2118 | 846 | UCHAR | RW | Kühlgrenze HK C | HKC58 | 0 | 36 | 25 | °C |
| 61 | 2120 | 848 | UCHAR | RW | Kühlgrenze HK D | HKD58 | 0 | 36 | 25 | °C |
| 62 | 2122 | 84A | UCHAR | RW | Kühlgrenze HK E | HKE58 | 0 | 36 | 25 | °C |
| 63 | 2124 | 84C | UCHAR | RW | Kühlgrenze HK F | HKF58 | 0 | 36 | 25 | °C |
| 64 | 2126 | 84E | UCHAR | RW | Kühlgrenze HK G | HKG58 | 0 | 36 | 25 | °C |

#### 3.3.10 Sollvorlauftemperatur Kühlen

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 65 | 2128 | 850 | UCHAR | RW | Sollvorlauf Kühlen HK A | HKA53 | 8 | 30 | 18 | °C |
| 66 | 2130 | 852 | UCHAR | RW | Sollvorlauf Kühlen HK B | HKB53 | 8 | 30 | 18 | °C |
| 67 | 2132 | 854 | UCHAR | RW | Sollvorlauf Kühlen HK C | HKC53 | 8 | 30 | 18 | °C |
| 68 | 2134 | 856 | UCHAR | RW | Sollvorlauf Kühlen HK D | HKD53 | 8 | 30 | 18 | °C |
| 69 | 2136 | 858 | UCHAR | RW | Sollvorlauf Kühlen HK E | HKE53 | 8 | 30 | 18 | °C |
| 70 | 2138 | 85A | UCHAR | RW | Sollvorlauf Kühlen HK F | HKF53 | 8 | 30 | 18 | °C |
| 71 | 2140 | 85C | UCHAR | RW | Sollvorlauf Kühlen HK G | HKG53 | 8 | 30 | 18 | °C |

#### 3.3.11 Externe Anforderung / Bivalenz / Solar / Frischwasser

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Regelung | Min | Max | Default | Einheit |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|:---:|:---:|
| 72 | 2142 | 85E | UCHAR | RW | Externe Anforderungstemperatur Heizen | PH003 | 20 | 65 | 40 | °C |
| 73 | 2144 | 860 | UCHAR | RW | Externe Anforderungstemperatur Kühlen | PC004 | 10 | 25 | 16 | °C |
| 74 | 2146 | 862 | WORD | RW | Bivalenzpunkt 1 | BV002 | −20 | 20 | 0 | °C |
| 75 | 2148 | 864 | WORD | RW | Bivalenzpunkt 2 | BV003 | −20 | 20 | −10 | °C |
| 76 | 2150 | 868 | UCHAR | RW | Betriebsart Solar<br>(0=Automatik, 1=TW-Erwärmer, 2=Wärmespeicher, 3=TW-Erwärmer+Wärmespeicher, 4=Wärmequelle/Pool) | SC002 | 0 | 4 | 0 | – |
| 77 | 2152 | 866 | FLOAT | RW | Frischwasser-Solltemperatur | FW030 | 35 | 60 | 46 | °C |

### 3.4 Coils (FC 01/05 - READ/WRITE SINGLE COIL)

| Nr. | Adresse (DEZ) | Adresse (HEX) | Typ | Zugriff | Parameter | Min | Max | Default |
|---:|---:|:---:|:---:|:---:|---|:---:|:---:|:---:|
| 1 | 3000 | BB8 | BOOL | RW | **Störungsmeldung quittieren** — Quittiert die letzte anstehende Störung und wird automatisch zurückgesetzt. Rücksetzen nur nach Abklärung der Störungsursache erlaubt. IDM übernimmt bei automatischen Rücksetzen keine Haftung! | – | 1 | – |
| 2 | 3001 | BB9 | BOOL | RW | Anforderung Heizen | 0 | 1 | 0 |
| 3 | 3002 | BBA | BOOL | RW | Anforderung Kühlen | 0 | 1 | 0 |
| 4 | 3003 | BBB | BOOL | RW | Anforderung Vorrangladung | 0 | 1 | 0 |

---

## 4. Datentypen

- **Standardisierte Datentypen:** `Byte` (8 Bit) und `Register` (16 Bit). Gemäß Modbus-Spezifikation wird bei einem Register immer zuerst das **High-Byte**, gefolgt vom **Low-Byte** übertragen.
- **Erweiterter Datentyp:** `32-Bit-Float` wird als **zwei aufeinanderfolgende 16-Bit-Register** übertragen. Das Format entspricht dem **IEEE-Standard 754**.

### Übertragungsreihenfolge 32-Bit-Float

| Reg_L (Bit 15..0) || Reg_H (Bit 31..16) ||
|:---:|:---:|:---:|:---:|
| HByte | LByte | HByte | LByte |
| 1. | 2. | 3. | 4. |

---

## Kontakt

**IDM Energiesysteme GmbH**
Seblas 16–18
A-9971 Matrei in Osttirol
Tel. +43 (0)4875 6172-0 · Fax +43 (0)4875 6172-85
E-Mail: team@idm-energie.at
Web: [www.idm-energie.com](https://www.idm-energie.com)

© IDM Energiesysteme GmbH, Matrei i. Osttirol, 13.06.2016 – Änderungen und Irrtümer vorbehalten.
