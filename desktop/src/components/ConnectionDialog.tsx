import { useEffect, useRef, useState } from "react";
import { api, errorMessage } from "../ipc/commands";
import type { AppConfig } from "../ipc/bindings/AppConfig";
import { formatValue } from "../lib/format";
import { S } from "../lib/strings";
import { useConfig } from "../store/config";
import { useRegistry } from "../store/registry";

type NumKey = "port" | "unit" | "timeoutMs" | "pollIntervalS" | "retentionDays";

const NUM_FIELDS: [NumKey, string][] = [
  ["port", S.port],
  ["unit", S.unit],
  ["timeoutMs", S.timeoutMs],
  ["pollIntervalS", S.pollInterval],
  ["retentionDays", S.retentionDays],
];

export function ConnectionDialog({ extra }: { extra?: React.ReactNode }) {
  const open = useConfig((s) => s.dialogOpen);
  const config = useConfig((s) => s.config);
  const byKey = useRegistry((s) => s.byKey);
  const ref = useRef<HTMLDialogElement>(null);
  const [draft, setDraft] = useState<AppConfig | null>(null);
  const [probe, setProbe] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) {
      setDraft(config);
      setProbe(null);
      setSaveError(null);
      d.showModal();
    } else if (!open && d.open) {
      d.close();
    }
  }, [open, config]);

  const close = () => useConfig.setState({ dialogOpen: false });

  const test = async () => {
    if (!draft) return;
    setBusy(true);
    setProbe(null);
    try {
      const r = await api.testConnection(draft);
      const reg = byKey.get(r.key);
      const val = reg ? formatValue(r.value, reg) : JSON.stringify(r.value);
      setProbe({ ok: true, text: `✅ ${reg?.label ?? r.key}: ${val} (${r.latencyMs} ms)` });
    } catch (e) {
      setProbe({ ok: false, text: `❌ ${errorMessage(e)}` });
    } finally {
      setBusy(false);
    }
  };

  const save = async () => {
    if (!draft) return;
    setBusy(true);
    try {
      const saved = await api.setConfig(draft);
      useConfig.setState({ config: saved, dialogOpen: false });
    } catch (e) {
      setSaveError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <dialog ref={ref} onClose={close}>
      <h2>{S.connDialogTitle}</h2>
      {draft && (
        <div className="form-grid">
          <div className="field full">
            <label htmlFor="cfg-host">{S.host}</label>
            <input id="cfg-host" value={draft.host} onChange={(e) => setDraft({ ...draft, host: e.target.value })} />
          </div>
          {NUM_FIELDS.map(([k, label]) => (
            <div className="field" key={k}>
              <label htmlFor={`cfg-${k}`}>{label}</label>
              <input
                id={`cfg-${k}`}
                type="number"
                value={draft[k]}
                onChange={(e) => setDraft({ ...draft, [k]: Number(e.target.value) })}
              />
            </div>
          ))}
        </div>
      )}
      {probe && <p className={probe.ok ? "" : "error-text"}>{probe.text}</p>}
      {saveError && <p className="error-text">{saveError}</p>}
      {extra}
      <div className="actions">
        <button onClick={test} disabled={busy}>
          {busy ? S.testing : S.testConnection}
        </button>
        <span style={{ flex: 1 }} />
        <button className="ghost" onClick={close}>
          {S.cancel}
        </button>
        <button className="primary" onClick={save} disabled={busy}>
          {S.save}
        </button>
      </div>
    </dialog>
  );
}
