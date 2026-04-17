# Streamlit-Dashboard IDM Terra ML 6 — Design

**Datum:** 2026-04-17
**Status:** Approved (Brainstorming-Phase abgeschlossen)
**Zielsystem:** IDM Terra ML 6 Complete + Navigator 1.7, Modbus TCP 192.168.178.29:502

## 1. Ziel

Lokales Streamlit-Dashboard, das drei Dinge in einer einzigen Seite bietet:

1. **Live-Monitoring** der Wärmepumpe per Modbus TCP (manueller Refresh).
2. **Historische Auswertung** der monatlichen CSV-Logs (`logs/wp_YYYY-MM.csv`).
3. **Änderung** aller per Modbus schreibbaren Parameter mit Batch-Commit.

Einsatzkontext: Single-User, läuft ausschließlich auf `localhost` des Nutzers — keine Authentifizierung, kein Netzwerkzugriff.

## 2. Nicht im Scope

- Netzwerk-Zugriff, Auth, Multi-User
- Auto-Refresh / WebSocket-Push
- Schreiben von Parametern, die Modbus nicht bietet: WW-Solltemperatur, Legionellenschutz, Zeitprogramme
- Heizkreise B–G (nur HK A ist aktiv)
- Historische Daten vor Einführung des CSV-Logs

## 3. Architektur

```
                 ┌──────────────────────────┐
                 │        app.py            │
                 │   Streamlit Single-Page  │
                 │   (Live / Historie /     │
                 │    Einstellungen)        │
                 └──┬─────────┬────────┬────┘
                    │         │        │
         read live  │         │ read   │  write
                    ▼         ▼        ▼
           ┌─────────────┐ ┌──────────┐ ┌──────────────────┐
           │modbus_client│ │history.py│ │ settings_diff.py │
           │cache_resource│ │cache_data│ │ st.session_state │
           └──────┬──────┘ └────┬─────┘ └────────┬─────────┘
                  │             │                │
                  ▼             ▼                ▼
           Modbus TCP     logs/wp_*.csv    registers.py
```

Single-Page, scrollbar, drei Bereiche untereinander. Kein Multipage.

## 4. Module

### 4.1 `src/registers.py` — Register-Metadaten

Zentrale Liste aller relevanten Modbus-Register als Dataclass:

```python
@dataclass(frozen=True)
class Register:
    key: str                      # stabile ID, z.B. "hka_raumsoll_normal"
    addr: int                     # DEZ-Adresse
    dtype: Literal["float","uint","int","bool"]
    access: Literal["R","RW"]
    label: str                    # menschenlesbar, deutsch
    unit: str | None              # "°C", "W", None
    group: str                    # "Außen & System", "Wärmepumpe", "Speicher",
                                  # "Heizkreis A", "Kühlen", "Bivalenz/Solar",
                                  # "PV/SG", "Coils"
    min: float | None = None
    max: float | None = None
    options: dict[int,str] | None = None   # für Enums (Betriebsart-Codes)
```

**Inhalt:** Read-Register aus `CLAUDE.md` / `modbus_tcp_navigator.md` (ca. 20 Werte für Live-Panel) + RW-Register für HK A, System, Kühlen, Bivalenz/Solar/Frischwasser, Coils (ca. 15 Werte).

### 4.2 `src/modbus_client.py`

Dünner Wrapper um `pymodbus.client.ModbusTcpClient`:

```python
class ModbusClient:
    def __init__(self, host: str, port: int = 502, unit: int = 1, timeout: float = 5.0): ...
    def __enter__(self): ...  # connect
    def __exit__(self, ...): ...  # close

    def read(self, reg: Register) -> float | int | bool: ...
    def read_many(self, regs: Iterable[Register]) -> dict[str, Any]: ...
    def write(self, reg: Register, value) -> None: ...   # raises ModbusError

class ModbusError(Exception): ...
```

- Float-Packing: 2 Register, big-endian IEEE-754.
- Int-Handling: WORD signed via `value - 65536 if value >= 32768 else value`.
- Bool: `read_coils` / `write_coil` (FC 01/05) für Adressen ≥ 3000.
- Read-Retry: 1×; Write: kein Retry.
- Range-Check bei Write: `min ≤ value ≤ max` wenn in `Register` definiert → sonst `ValueError`.
- EEPROM-Schutz: wenn `value == current_read` → Skip, kein Write (zusätzlich zur Navigator-internen Prüfung).

### 4.3 `src/history.py`

```python
@st.cache_data(ttl=300)
def load_month(month: date) -> pd.DataFrame: ...         # liest logs/wp_YYYY-MM.csv

@st.cache_data(ttl=300)
def load_range(frm: date, to: date) -> pd.DataFrame: ... # concat mehrerer Monate

def aggregate(df: pd.DataFrame, freq: str) -> pd.DataFrame: ...  # "H" / "D"
```

Fehlende Datei → leerer DataFrame + Warnung. Korrupte Zeile → `pd.read_csv(..., on_bad_lines='skip')` + sichtbarer Hinweis.

### 4.4 `src/settings_diff.py`

Arbeitet auf `st.session_state["pending_changes"]: dict[str, PendingChange]`:

```python
@dataclass
class PendingChange:
    register: Register
    old_value: Any       # vom letzten Live-Read
    new_value: Any

def stage(key: str, new_value: Any, old_value: Any, reg: Register) -> None: ...
def get_pending() -> list[PendingChange]: ...
def discard(key: str) -> None: ...
def discard_all() -> None: ...
def commit_all(client: ModbusClient) -> list[CommitResult]: ...
```

`commit_all`:
1. Für jeden Change: Re-Read des aktuellen Werts.
2. Wenn `current != old`: markiere als „extern geändert" → verlangt User-Bestätigung (UI-Schritt).
3. Wenn `new == current`: Skip (EEPROM-Schutz).
4. Sonst: Write, Ergebnis (ok/fehler + Exception-Text) sammeln.
5. Audit-Log-Zeile nach `logs/writes_YYYY-MM.csv`: Timestamp, Register-Key, Adresse, alt, neu, Ergebnis.

### 4.5 `app.py`

Streamlit-UI. Widgets werden generisch aus `registers.py` gebaut:
- `float` mit `min`/`max` → `st.number_input(step=0.1)`
- `uint` mit `options` → `st.selectbox` (Label = `options[code]`)
- `uint` mit `min`/`max` → `st.number_input(step=1)`
- `bool` (Coil) → `st.checkbox` + Zusatz-Checkbox „Ich bin sicher"

Session-State Keys: `pending_changes`, `last_live_read_ts`, `live_values`, `connection_ok`.

## 5. UI-Aufbau

### 5.1 Live-Übersicht (oben)

- Header: Button **🔄 Jetzt abfragen** + Zeitstempel letzte Abfrage + Verbindungsstatus (grün/rot).
- Statuszeile: Summenstörung, EVU-Sperre, aktive WP-Betriebsart.
- Kachel-Gruppen via `st.columns`:
  - **Außen & System:** Außentemp. aktuell, Außentemp. gemittelt, System-Modus
  - **Wärmepumpe:** WP-Modus, Vorlauf, Rücklauf, Luftansaug, Verdichter
  - **Speicher:** Puffer, WW oben, WW unten
  - **Heizkreis A:** Vorlauf-Ist, Soll-Vorlauf, Raum-Ist
  - **PV/SG:** PV-Überschuss [W], SG-Status
- Beim App-Start leer; befüllt erst nach Button-Klick.

### 5.2 Historie (Mitte)

- Zeitraum-Radio: `Heute | Letzte 7 Tage | Aktueller Monat | Letzter Monat`
- Vier Plotly-Charts untereinander:
  1. **Temperaturen:** Außentemp., Puffer, WP-Vorlauf/Rücklauf, HKA-Vorlauf
  2. **Warmwasser:** WW oben, WW unten
  3. **Verdichter:** Ein/Aus als Step-Line + Tages-Laufzeit als Balken
  4. **PV-Überschuss:** W-Verlauf
- Wenn CSV leer/fehlt → freundliche Info-Box, keine Fehler.

### 5.3 Einstellungen (unten)

- Gruppierte `st.expander`:
  - **System** (Betriebsart System 2000)
  - **Heizkreis A** (Betriebsart 2002, Raumsoll Normal 2016, Raumsoll ECO 2030, Heizkurve 2044, Heizgrenze 2058, Sollvorlauf Heizen 2072 — mit Label-Hinweis „nur Konstantheizkreis")
  - **Kühlen HK A** (Raumsoll Normal 2086, Raumsoll ECO 2100, Kühlgrenze 2114, Sollvorlauf Kühlen 2128)
  - **Bivalenz / Solar / Frischwasser** (2142, 2144, 2146, 2148, 2150, 2152)
  - **Coils / Aktionen** (3000–3003) — jeweils mit Extra-Bestätigung
- Default-Werte der Widgets = letzte Live-Read-Werte (Warnung wenn keine Live-Daten: „Bitte erst Live-Daten abrufen").
- Ändert User einen Wert → via `settings_diff.stage` in `pending_changes`.

**Pending-Panel** (fix unten, nur sichtbar wenn nicht leer):
- Tabelle: Parameter | Aktuell | Neu | [✕]
- Buttons: **✅ Alle übernehmen** / **✖ Alle verwerfen**
- Nach Commit: pro Zeile Ergebnis (✓ geschrieben / ⚠ extern geändert — überschreiben? / ✗ Fehler: …), danach erneuter Live-Read zur Bestätigung.

## 6. Fehlerbehandlung

| Fall | Verhalten |
|---|---|
| Modbus-Verbindung fehlt | Roter Banner, Kacheln grau, Commit-Button deaktiviert |
| Read-Timeout | 1× Retry, dann Fehlerkachel für betroffene Werte |
| Write-Fehler | Zeile im Commit-Report rot mit Exception-Text, andere Writes laufen weiter |
| Wert außerhalb Min/Max | Widget markiert, Commit blockiert bis korrigiert |
| Wert extern zwischendurch geändert (Re-Read ≠ old) | Warndialog, User muss explizit bestätigen |
| CSV-Datei fehlt | Info-Box, keine Exception |
| CSV korrupte Zeile | Überspringen + Hinweis im UI |

## 7. Logging & Audit-Trail

- **Live-Logs** (bestehend, weiter genutzt): `logs/wp_YYYY-MM.csv` — weiter durch `monitor.py` geschrieben, Dashboard liest nur.
- **Write-Audit** (neu): `logs/writes_YYYY-MM.csv` mit Spalten `timestamp, register_key, addr, dtype, old, new, result, error`.

## 8. Projekt-Setup

- Python ≥ 3.11
- Dependencies: `streamlit`, `pymodbus`, `pandas`, `plotly`; dev: `pytest`
- `pyproject.toml` mit Lock-freier Dependency-Liste
- `.streamlit/config.toml` mit Theme (Dark), `server.headless = false`
- Start: `streamlit run app.py`
- `.gitignore`: `logs/`, `.streamlit/secrets.toml`, `__pycache__/`, `.venv/`

## 9. Tests

Im Ordner `tests/`, pytest-basiert, **ohne** Streamlit-UI-Tests:

- `test_registers.py` — Addr eindeutig, FLOAT belegt 2 aufeinanderfolgende Adressen ohne Überlappung zu anderen Registern, Min≤Max, Enum-Codes ganzzahlig.
- `test_modbus_client.py` — gegen `pymodbus.server.StartTcpServer`-Fixture: read/write aller Typen, Range-Check `ValueError`, Timeout → `ModbusError`.
- `test_settings_diff.py` — stage/discard, commit mit Dummy-Client, EEPROM-Skip bei Gleichheit, Re-Read-Mismatch-Erkennung, Audit-Log-Zeile geschrieben.
- `test_history.py` — CSV-Parsing mit Fixture-Dateien; fehlende Datei → leerer DataFrame; korrupte Zeile → überspringen.

## 10. Offene Entscheidungen

Keine — alle Design-Fragen im Brainstorming geklärt.

## 11. Annahmen (zur Verifikation während Implementation)

- Zeitraum „Heute" filtert die aktuelle Monats-CSV auf `date == today`.
- `monitor.py` bleibt aktiv und schreibt weiter CSV-Logs (Dashboard liest nur).
- Sollvorlauf Heizen HK A (Reg 2072) wird UI-seitig angezeigt, ist aber laut Modbus-Doku nur bei Konstantheizkreis wirksam — Hinweis-Text im Label.
- FLOAT-Byte-Order ist IEEE-754 Big-Endian analog zum bestehenden `monitor.py`.
