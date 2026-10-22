import { describe, expect, it } from "vitest";
import { clampToRange, fieldDisplay, isChanged, numberStep, parseFieldInput, toRegValue } from "./fields";
import type { Register } from "../ipc/bindings/Register";

const reg = (over: Partial<Register>): Register => ({
  key: "k", addr: 1, dtype: "float", access: "RW", label: "L", group: "G",
  unit: null, min: 15, max: 30, options: null, ...over,
});

describe("isChanged (Spiegel von app.py:285-290)", () => {
  it("float mit Toleranz", () => {
    expect(isChanged("float", 19.6, { kind: "float", v: 19.600000381469727 })).toBe(false);
    expect(isChanged("float", 19.7, { kind: "float", v: 19.6 })).toBe(true);
  });
  it("Gerätewert 19.000019… gilt als 19.0, 0.01-Schritte bleiben sichtbar", () => {
    expect(isChanged("float", 19.0, { kind: "float", v: 19.000019073486328 })).toBe(false);
    expect(isChanged("float", 0.56, { kind: "float", v: 0.55 })).toBe(true);
  });
  it("int/uint exakt", () => {
    expect(isChanged("uint", 2, { kind: "uint", v: 2 })).toBe(false);
    expect(isChanged("int", -9, { kind: "int", v: -10 })).toBe(true);
  });
});

describe("toRegValue", () => {
  it("baut getaggten Wert passend zum dtype", () => {
    expect(toRegValue(reg({ dtype: "float" }), 19.6000003)).toEqual({ kind: "float", v: 19.6 });
    // Heizkurve 0.55 darf nicht auf 0.6 gerundet werden
    expect(toRegValue(reg({ dtype: "float" }), 0.55)).toEqual({ kind: "float", v: 0.55 });
    expect(toRegValue(reg({ dtype: "uint" }), 3.4)).toEqual({ kind: "uint", v: 3 });
    expect(toRegValue(reg({ dtype: "int" }), -10)).toEqual({ kind: "int", v: -10 });
  });
});

describe("clampToRange / numberStep", () => {
  it("klemmt auf min/max", () => {
    expect(clampToRange(reg({}), 0)).toBe(15);
    expect(clampToRange(reg({}), 99)).toBe(30);
    expect(clampToRange(reg({ min: null, max: null }), 99)).toBe(99);
  });
  it("Schrittweite 0.1 bei float, sonst 1", () => {
    expect(numberStep("float")).toBe(0.1);
    expect(numberStep("int")).toBe(1);
  });
});

describe("fieldDisplay", () => {
  it("zeigt Floats ohne Informationsverlust, mind. eine Nachkommastelle", () => {
    expect(fieldDisplay("float", 0.55)).toBe("0.55");
    expect(fieldDisplay("float", 19.600000381469727)).toBe("19.6");
    expect(fieldDisplay("float", 20)).toBe("20.0");
    expect(fieldDisplay("uint", 60)).toBe("60");
  });
});

describe("parseFieldInput (nie einen ungewollten Wert vormerken)", () => {
  const cur = { kind: "float", v: 0.55 } as const;
  const heizkurve = reg({ dtype: "float", min: 0.1, max: 3.5 });
  it("leeres oder unlesbares Feld wird ignoriert, nicht zu min", () => {
    expect(parseFieldInput(heizkurve, "", cur, false)).toEqual({ kind: "ignore" });
    expect(parseFieldInput(heizkurve, "  ", cur, false)).toEqual({ kind: "ignore" });
    expect(parseFieldInput(heizkurve, "0.6", cur, true)).toEqual({ kind: "ignore" });
    expect(parseFieldInput(heizkurve, "-", cur, false)).toEqual({ kind: "ignore" });
  });
  it("außerhalb min/max: Fehler statt still klemmen", () => {
    const r = parseFieldInput(reg({}), "220", { kind: "float", v: 22 }, false);
    expect(r.kind).toBe("error");
    expect(r.kind === "error" && r.message).toContain("30");
  });
  it("Nachkommastellen bei int/uint: Fehler statt abschneiden", () => {
    expect(parseFieldInput(reg({ dtype: "uint", min: 20, max: 90 }), "20.7", { kind: "uint", v: 60 }, false).kind).toBe("error");
  });
  it("gültige Änderung wird gestaged, Komma erlaubt", () => {
    expect(parseFieldInput(heizkurve, "0,6", cur, false)).toEqual({ kind: "stage", value: { kind: "float", v: 0.6 } });
  });
  it("Rückkehr zum aktuellen Wert verwirft", () => {
    expect(parseFieldInput(heizkurve, "0.55", cur, false)).toEqual({ kind: "discard" });
  });
});
