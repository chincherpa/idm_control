import { describe, expect, it } from "vitest";
import { clampToRange, fieldDisplay, isChanged, numberStep, toRegValue } from "./fields";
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
