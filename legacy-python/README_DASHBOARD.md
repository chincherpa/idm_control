# Streamlit-Dashboard

Lokales Dashboard für IDM Terra ML 6 (Navigator 1.7).

## Setup

    pip install -e ".[dev]"

## Starten

    streamlit run app.py

Öffnet http://localhost:8501 im Browser.

## Bedienung

1. **Live-Daten**: Oben „🔄 Jetzt abfragen" klicken.
2. **Historie**: Zeitraum-Radio wählen; liest aus `logs/wp_YYYY-MM.csv`.
3. **Einstellungen**:
   - Expander öffnen, Werte anpassen.
   - Im Pending-Panel unten „✅ Alle übernehmen" oder „✖ Alle verwerfen".
   - Coils (z.B. Störung quittieren) brauchen zusätzliche Bestätigung.
4. **Audit-Log**: Alle Writes landen in `logs/writes_YYYY-MM.csv`.

## Tests

    pytest -v

## Sicherheit

- **Nur lokal** starten (kein `--server.address 0.0.0.0`).
- Schreibt **nur** Werte, die sich vom aktuellen Ist-Wert unterscheiden (EEPROM-Schutz).
- Warnt, wenn ein Wert zwischendurch extern geändert wurde.
