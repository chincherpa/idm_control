import { describe, expect, it } from "vitest";
import { alignSeries, deltas, rangeFor, sumValues } from "./uplotData";
import type { Series } from "../ipc/bindings/Series";

describe("alignSeries", () => {
  it("vereinigt Zeitachsen; fehlende Punkte undefined, Lücken null", () => {
    const s: Series[] = [
      { key: "a", points: [[0, 1], [10, 2], [11, null], [100, 3]] },
      { key: "b", points: [[10, 5], [50, 6]] },
    ];
    const [xs, a, b] = alignSeries(s, ["a", "b"]);
    expect(xs).toEqual([0, 10, 11, 50, 100]);
    expect(a).toEqual([1, 2, null, undefined, 3]);
    expect(b).toEqual([undefined, 5, undefined, 6, undefined]);
  });

  it("ordnet nach gewünschter Key-Reihenfolge, fehlende Serie leer", () => {
    const [xs, first, second] = alignSeries([{ key: "b", points: [[1, 2]] }], ["a", "b"]);
    expect(xs).toEqual([1]);
    expect(first).toEqual([undefined]);
    expect(second).toEqual([2]);
  });

  it("leere Eingabe", () => {
    expect(alignSeries([], ["a"])).toEqual([[], []]);
  });
});

describe("deltas", () => {
  it("Differenz zum Vorgänger, null über Lücken", () => {
    expect(deltas([[0, 10], [1, 12], [2, null], [5, 15], [6, 16.5]])).toEqual([
      [0, null], [1, 2], [2, null], [5, null], [6, 1.5],
    ]);
  });
  it("negative Sprünge (Zählerreset) werden null", () => {
    expect(deltas([[0, 10], [1, 2]])).toEqual([[0, null], [1, null]]);
  });
});

describe("sumValues", () => {
  it("summiert und ignoriert null", () => {
    expect(sumValues({ key: "v", points: [[0, 1], [1, null], [2, 2]] })).toBe(3);
    expect(sumValues(undefined)).toBe(0);
  });
});

describe("rangeFor", () => {
  const now = new Date(2026, 9, 22, 14, 30); // 22.10.2026 14:30 lokal
  it("Heute: ab Mitternacht, roh", () => {
    const r = rangeFor("today", now);
    expect(r.from).toBe(new Date(2026, 9, 22).getTime() / 1000);
    expect(r.to).toBe(now.getTime() / 1000);
    expect(r.bucketS).toBeNull();
  });
  it("Letzte 7 Tage: 5-min-Buckets", () => {
    const r = rangeFor("week", now);
    expect(r.from).toBe(new Date(2026, 9, 16).getTime() / 1000);
    expect(r.bucketS).toBe(300);
  });
  it("Letzter Monat: kompletter Vormonat, Stunden-Buckets", () => {
    const r = rangeFor("lastMonth", now);
    expect(r.from).toBe(new Date(2026, 8, 1).getTime() / 1000);
    expect(r.to).toBe(new Date(2026, 9, 1).getTime() / 1000 - 1);
    expect(r.bucketS).toBe(3600);
  });
  it("liefert ganze Sekunden (Backend erwartet i64)", () => {
    const r = rangeFor("today", new Date(2026, 9, 22, 14, 30, 5, 354));
    expect(Number.isInteger(r.from) && Number.isInteger(r.to)).toBe(true);
  });
  it("Letzter Monat im Januar springt ins Vorjahr", () => {
    expect(rangeFor("lastMonth", new Date(2027, 0, 5)).from).toBe(new Date(2026, 11, 1).getTime() / 1000);
  });
});
