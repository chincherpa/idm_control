import { describe, expect, it } from "vitest";
import { formatValue, optionsMap } from "./format";
import type { Register } from "../ipc/bindings/Register";

const base: Register = {
  key: "x", addr: 1, dtype: "float", access: "R", label: "X", group: "G",
  unit: "°C", min: null, max: null, options: null,
};

describe("formatValue (Port von app.py _fmt)", () => {
  it("null wird zu Gedankenstrich", () => {
    expect(formatValue(null, base)).toBe("—");
  });
  it("float: eine Nachkommastelle plus Einheit", () => {
    expect(formatValue({ kind: "float", v: 9.394 }, base)).toBe("9.4 °C");
    expect(formatValue({ kind: "float", v: 0.55 }, { ...base, unit: null })).toBe("0.6");
  });
  it("enum: Name mit Code in Klammern", () => {
    const reg: Register = { ...base, dtype: "uint", unit: null, options: [[0, "AUS"], [1, "Automatik"]] };
    expect(formatValue({ kind: "uint", v: 1 }, reg)).toBe("Automatik (1)");
  });
  it("enum mit unbekanntem Code fällt auf Zahl zurück", () => {
    const reg: Register = { ...base, dtype: "uint", unit: null, options: [[0, "Aus"]] };
    expect(formatValue({ kind: "uint", v: 3 }, reg)).toBe("3");
  });
  it("int/uint ohne Nachkommastellen, mit Einheit", () => {
    expect(formatValue({ kind: "int", v: -10 }, { ...base, dtype: "int" })).toBe("-10 °C");
    expect(formatValue({ kind: "uint", v: 60 }, { ...base, dtype: "uint" })).toBe("60 °C");
  });
  it("bool als Ein/Aus", () => {
    const reg: Register = { ...base, dtype: "bool", unit: null };
    expect(formatValue({ kind: "bool", v: true }, reg)).toBe("Ein");
    expect(formatValue({ kind: "bool", v: false }, reg)).toBe("Aus");
  });
});

describe("optionsMap", () => {
  it("baut Map aus Paaren", () => {
    expect(optionsMap([[1, "a"], [4, "b"]]).get(4)).toBe("b");
    expect(optionsMap(null).size).toBe(0);
  });
});
