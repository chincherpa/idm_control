// Logik der Einstellungsfelder (Port der Widget-Regeln aus app.py).
import type { DType } from "../ipc/bindings/DType";
import type { Register } from "../ipc/bindings/Register";
import type { RegValue } from "../ipc/bindings/RegValue";

const FLOAT_EPS = 1e-6;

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
