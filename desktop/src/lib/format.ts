import type { Register } from "../ipc/bindings/Register";
import type { RegValue } from "../ipc/bindings/RegValue";

export function optionsMap(options: Register["options"]): Map<number, string> {
  return new Map(options ?? []);
}

function withUnit(text: string, unit: string | null): string {
  return unit ? `${text} ${unit}` : text;
}

/** Port von `_fmt` aus app.py: Anzeige eines Live-Werts in einer Kachel. */
export function formatValue(value: RegValue | null, reg: Register): string {
  if (value === null) return "—";
  switch (value.kind) {
    case "bool":
      return value.v ? "Ein" : "Aus";
    case "float":
      return withUnit(value.v.toFixed(1), reg.unit);
    case "uint":
    case "int": {
      const name = reg.options?.find(([code]) => code === value.v)?.[1];
      if (name !== undefined) return `${name} (${value.v})`;
      return withUnit(String(value.v), reg.unit);
    }
  }
}
