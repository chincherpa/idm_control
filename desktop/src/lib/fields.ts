// Logik der Einstellungsfelder (Port der Widget-Regeln aus app.py).
import type { DType } from "../ipc/bindings/DType";
import type { Register } from "../ipc/bindings/Register";
import type { RegValue } from "../ipc/bindings/RegValue";

// Wie FLOAT_EPS in value.rs: Navigator liefert 19.0 als 19.000019…
const FLOAT_EPS = 1e-3;

/** Ist der Feldwert eine echte Änderung gegenüber dem Live-Wert? */
export function isChanged(dtype: DType, draft: number, current: RegValue): boolean {
  const cur = Number(current.v);
  if (dtype === "float") return Math.abs(draft - cur) > Math.max(FLOAT_EPS, Math.abs(cur) * 1.2e-7);
  return Math.trunc(draft) !== cur;
}

/** Feldwert → getaggter Wert. Floats auf zwei Nachkommastellen (Heizkurve 0.55). */
export function toRegValue(reg: Register, n: number): RegValue {
  switch (reg.dtype) {
    case "float":
      return { kind: "float", v: Math.round(n * 100) / 100 };
    case "uint":
      return { kind: "uint", v: Math.trunc(n) };
    case "int":
      return { kind: "int", v: Math.trunc(n) };
    case "bool":
      return { kind: "bool", v: n !== 0 };
  }
}

export function clampToRange(reg: Register, n: number): number {
  if (reg.min !== null && n < reg.min) return reg.min;
  if (reg.max !== null && n > reg.max) return reg.max;
  return n;
}

export function numberStep(dtype: DType): number {
  return dtype === "float" ? 0.1 : 1;
}

/** Anzeige im Eingabefeld: f32-Rauschen weg, aber keine echten Stellen verlieren. */
export function fieldDisplay(dtype: DType, v: number): string {
  if (dtype !== "float") return String(v);
  const r = Number(v.toFixed(3));
  return Number.isInteger(r) ? r.toFixed(1) : String(r);
}

export type FieldAction =
  | { kind: "ignore" }
  | { kind: "discard" }
  | { kind: "stage"; value: RegValue }
  | { kind: "error"; message: string };

/**
 * Entscheidet, was eine Feldeingabe auslöst. Leere/unlesbare Eingaben tun nichts
 * (`Number("")` wäre 0 → min), außerhalb des Bereichs gibt es einen Fehler statt
 * stillem Klemmen — so wird nie ein Wert vorgemerkt, den der Nutzer nicht getippt hat.
 * `badInput` ist `input.validity.badInput` (WebView liefert dann `value === ""`).
 */
export function parseFieldInput(reg: Register, text: string, current: RegValue, badInput: boolean): FieldAction {
  const t = text.trim().replace(",", ".");
  if (badInput || t === "") return { kind: "ignore" };
  const n = Number(t);
  if (!Number.isFinite(n)) return { kind: "ignore" };
  if (reg.dtype !== "float" && !Number.isInteger(n)) {
    return { kind: "error", message: `${reg.label}: nur ganze Zahlen erlaubt` };
  }
  if ((reg.min !== null && n < reg.min) || (reg.max !== null && n > reg.max)) {
    return { kind: "error", message: `${reg.label}: Wert ${t} außerhalb ${reg.min ?? "–∞"} … ${reg.max ?? "∞"}` };
  }
  return isChanged(reg.dtype, n, current) ? { kind: "stage", value: toRegValue(reg, n) } : { kind: "discard" };
}
