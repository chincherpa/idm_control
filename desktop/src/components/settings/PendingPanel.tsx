import { useState } from "react";
import { api, errorMessage } from "../../ipc/commands";
import type { CommitStatus } from "../../ipc/bindings/CommitStatus";
import { formatValue } from "../../lib/format";
import { usePending } from "../../store/pending";
import { useRegistry } from "../../store/registry";

export function PendingPanel() {
  const pending = usePending((s) => s.pending);
  const committing = usePending((s) => s.committing);
  const progress = usePending((s) => s.progress);
  const byKey = useRegistry((s) => s.byKey);
  const [force, setForce] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (pending.length === 0) return null;

  const commit = async () => {
    usePending.setState({ committing: true, progress: null });
    setError(null);
    try {
      const results = await api.commitAll(force);
      usePending.setState({ results });
      setForce(false);
    } catch (e) {
      setError(`Verbindungsfehler: ${errorMessage(e)}`);
    } finally {
      usePending.setState({ committing: false, progress: null });
    }
  };

  return (
    <section className="panel pending">
      <h2>📝 Anstehende Änderungen</h2>
      <table className="diff">
        <thead>
          <tr>
            <th>Parameter</th>
            <th>Aktuell</th>
            <th>Neu</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {pending.map((p) => {
            const reg = byKey.get(p.key);
            return (
              <tr key={p.key}>
                <td>{p.label}</td>
                <td>{reg ? formatValue(p.oldValue, reg) : String(p.oldValue.v)}</td>
                <td className="new">{reg ? formatValue(p.newValue, reg) : String(p.newValue.v)}</td>
                <td>
                  <button className="ghost" disabled={committing} onClick={() => api.discardChange(p.key)}>
                    ✕ Verwerfen
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <label className="force">
        <input type="checkbox" checked={force} onChange={(e) => setForce(e.target.checked)} /> Auch bei extern
        geänderten Werten überschreiben
      </label>
      {error && <p className="error-text">{error}</p>}
      <div className="actions">
        {committing && progress && (
          <span className="muted">
            Schreibe {progress.index + 1}/{progress.total}: {byKey.get(progress.key)?.label ?? progress.key}
          </span>
        )}
        <button onClick={() => api.discardAll()} disabled={committing}>
          ✖ Alle verwerfen
        </button>
        <button className="primary" onClick={commit} disabled={committing}>
          ✅ Alle übernehmen
        </button>
      </div>
    </section>
  );
}

const ICON: Record<CommitStatus, string> = {
  ok: "✅",
  skipped_equal: "➖",
  external_change: "⚠️",
  error: "❌",
};

export function CommitResultsPanel() {
  const results = usePending((s) => s.results);
  const byKey = useRegistry((s) => s.byKey);
  if (results.length === 0) return null;
  return (
    <section className="panel">
      <h2>📤 Commit-Resultate</h2>
      <ul className="results">
        {results.map((r, i) => {
          const reg = byKey.get(r.key);
          const fmt = (v: typeof r.oldValue) => (reg ? formatValue(v, reg) : String(v.v));
          return (
            <li key={`${r.key}-${i}`}>
              {ICON[r.status]} <b>{r.label}</b>: {fmt(r.oldValue)} → {fmt(r.newValue)}
              {r.message && <i className="muted"> — {r.message}</i>}
            </li>
          );
        })}
      </ul>
      <button onClick={() => usePending.setState({ results: [] })}>Resultate schließen</button>
    </section>
  );
}
