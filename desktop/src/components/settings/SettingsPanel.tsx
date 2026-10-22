// Schreibzugriff: Felder stagen nur — geschrieben wird erst im PendingPanel.
import { useState } from "react";
import { api, errorMessage } from "../../ipc/commands";
import type { Register } from "../../ipc/bindings/Register";
import type { RegValue } from "../../ipc/bindings/RegValue";
import { fieldDisplay, numberStep, parseFieldInput, toRegValue } from "../../lib/fields";
import { formatValue } from "../../lib/format";
import { S } from "../../lib/strings";
import { useLive } from "../../store/live";
import { usePending } from "../../store/pending";
import { useRegistry } from "../../store/registry";

async function stage(reg: Register, value: RegValue | null) {
  try {
    if (value === null) await api.discardChange(reg.key);
    else await api.stageChange(reg.key, value);
    usePending.setState({ error: null });
  } catch (e) {
    usePending.setState({ error: `${reg.label}: ${errorMessage(e)}` });
  }
}

function usePendingValue(key: string): RegValue | undefined {
  return usePending((s) => s.pending.find((p) => p.key === key)?.newValue);
}

function FieldLabel({ reg, current }: { reg: Register; current: RegValue }) {
  const shown =
    current.kind === "float"
      ? `${fieldDisplay("float", current.v)}${reg.unit ? ` ${reg.unit}` : ""}`
      : formatValue(current, reg);
  return (
    <label htmlFor={`set-${reg.key}`}>
      {reg.label}
      {reg.unit ? ` [${reg.unit}]` : ""} <span className="muted">(aktuell: {shown})</span>
    </label>
  );
}

function NumberField({ reg, current }: { reg: Register; current: RegValue }) {
  const pendingValue = usePendingValue(reg.key);
  const [draft, setDraft] = useState<string | null>(null);
  const base = Number((pendingValue ?? current).v);
  const shown = draft ?? fieldDisplay(reg.dtype, base);

  const commit = (input: HTMLInputElement) => {
    if (draft === null) return;
    setDraft(null);
    const action = parseFieldInput(reg, draft, current, input.validity.badInput);
    if (action.kind === "error") usePending.setState({ error: action.message });
    else if (action.kind === "stage") stage(reg, action.value);
    else if (action.kind === "discard") stage(reg, null);
  };

  return (
    <div className="field">
      <FieldLabel reg={reg} current={current} />
      <input
        id={`set-${reg.key}`}
        type="number"
        className={pendingValue ? "staged" : ""}
        step={numberStep(reg.dtype)}
        min={reg.min ?? undefined}
        max={reg.max ?? undefined}
        value={shown}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={(e) => commit(e.currentTarget)}
        onKeyDown={(e) => e.key === "Enter" && commit(e.currentTarget)}
      />
    </div>
  );
}

function EnumField({ reg, current }: { reg: Register; current: RegValue }) {
  const pendingValue = usePendingValue(reg.key);
  const value = Number((pendingValue ?? current).v);
  return (
    <div className="field">
      <FieldLabel reg={reg} current={current} />
      <select
        id={`set-${reg.key}`}
        className={pendingValue ? "staged" : ""}
        value={value}
        onChange={(e) => {
          const code = Number(e.target.value);
          stage(reg, code === Number(current.v) ? null : toRegValue(reg, code));
        }}
      >
        {(reg.options ?? []).map(([code, name]) => (
          <option key={code} value={code}>
            {code} — {name}
          </option>
        ))}
      </select>
    </div>
  );
}

/** Coils: Schalter plus separate Bestätigung (Parität zu app.py). */
function BoolField({ reg, current }: { reg: Register; current: RegValue }) {
  const pendingValue = usePendingValue(reg.key);
  const cur = Boolean(current.v);
  const [wanted, setWanted] = useState<boolean>(pendingValue ? Boolean(pendingValue.v) : cur);
  const [sure, setSure] = useState(pendingValue !== undefined);

  const update = (nextWanted: boolean, nextSure: boolean) => {
    setWanted(nextWanted);
    setSure(nextSure);
    if (nextWanted === cur) stage(reg, null);
    else if (nextSure) stage(reg, { kind: "bool", v: nextWanted });
    else if (pendingValue) stage(reg, null);
  };

  return (
    <div className="field bool-field">
      <label>
        <input type="checkbox" checked={wanted} onChange={(e) => update(e.target.checked, sure)} /> {reg.label}{" "}
        <span className="muted">(aktuell: {formatValue(current, reg)})</span>
      </label>
      <label className="confirm">
        <input type="checkbox" checked={sure} onChange={(e) => update(wanted, e.target.checked)} /> ↳ Ich bin sicher:{" "}
        {reg.label}
      </label>
    </div>
  );
}

function RegisterField({ reg }: { reg: Register }) {
  const current = useLive((s) => s.values[reg.key]?.value ?? null);
  if (current === null) return <p className="muted">{reg.label}: kein Live-Wert verfügbar</p>;
  if (reg.dtype === "bool") return <BoolField reg={reg} current={current} />;
  if (reg.options) return <EnumField reg={reg} current={current} />;
  return <NumberField reg={reg} current={current} />;
}

export function SettingsPanel() {
  const groups = useRegistry((s) => s.layout.settings);
  const registers = useRegistry((s) => s.registers);
  const hasSnapshot = useLive((s) => s.snapshot !== null);
  const error = usePending((s) => s.error);

  return (
    <section className="panel">
      <h2>{S.writeSettings}</h2>
      {!hasSnapshot ? (
        <p className="hint">
          Bitte erst Live-Daten über <b>{S.refreshNow}</b> einlesen, damit die aktuellen Werte als Basis dienen.
        </p>
      ) : (
        <div className="settings-grid">
          {groups.map((g) => (
            <details key={g} open={g === "Heizkreis A"} className="settings-group">
              <summary>📋 {g}</summary>
              {registers
                .filter((r) => r.group === g && r.access === "RW")
                .map((r) => (
                  <RegisterField key={r.key} reg={r} />
                ))}
            </details>
          ))}
        </div>
      )}
      {error && <p className="error-text">{error}</p>}
    </section>
  );
}
