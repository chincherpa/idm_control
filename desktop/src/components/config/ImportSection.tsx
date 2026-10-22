// "Alte CSV-Logs importieren…": erst Probelauf (Dry-Run) mit exakten Zahlen,
// dann auf Bestätigung echt importieren. Dateien unter logs/ bleiben unangetastet.
import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, errorMessage } from "../../ipc/commands";
import type { ImportReport } from "../../ipc/bindings/ImportReport";
import { S } from "../../lib/strings";

function ReportTable({ report }: { report: ImportReport }) {
  return (
    <table>
      <thead>
        <tr>
          <th>Datei</th>
          <th>Zeilen</th>
          <th>{report.dryRun ? "würde einfügen" : "eingefügt"}</th>
          <th>übersprungen</th>
        </tr>
      </thead>
      <tbody>
        {report.files.map((f) => (
          <tr key={f.file}>
            <td>
              {f.file}
              {f.previouslyImported ? " (bereits importiert)" : ""}
            </td>
            <td>{f.rowsRead}</td>
            <td>{f.inserted}</td>
            <td>{f.skipped}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function ImportSection() {
  const [dir, setDir] = useState<string | null>(null);
  const [report, setReport] = useState<ImportReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const run = async (target: string, dryRun: boolean) => {
    setBusy(true);
    setError(null);
    try {
      setReport(await api.importLegacyCsv(target, dryRun));
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  const pick = async () => {
    const chosen = await open({ directory: true, title: "Ordner mit wp_*.csv / writes_*.csv" });
    if (typeof chosen !== "string") return;
    setDir(chosen);
    await run(chosen, true);
  };

  return (
    <div className="import-box">
      <button onClick={pick} disabled={busy}>
        {S.importCsv}
      </button>
      {dir && <p className="muted">{dir}</p>}
      {error && <p className="error-text">{error}</p>}
      {report && (
        <>
          <ReportTable report={report} />
          {report.files.length === 0 && <p className="muted">Keine wp_*.csv / writes_*.csv gefunden.</p>}
          {report.warnings.length > 0 && (
            <details>
              <summary className="muted">{report.warnings.length} Hinweise</summary>
              <ul className="muted">
                {report.warnings.slice(0, 50).map((w, i) => (
                  <li key={i}>{w}</li>
                ))}
              </ul>
            </details>
          )}
          {report.dryRun && dir && report.files.length > 0 && (
            <div className="actions">
              <button className="primary" onClick={() => run(dir, false)} disabled={busy}>
                Jetzt importieren
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
