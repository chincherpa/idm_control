// Transformation Backend-Serien → uPlot-AlignedData und Zeitraum-Logik der Historie.
import type { Series } from "../ipc/bindings/Series";

export type Point = [number, number | null];
export type RangeKey = "today" | "week" | "month" | "lastMonth";
/** `null` = Lücke (Linie bricht), `undefined` = kein Messpunkt (Linie läuft durch). */
export type Column = (number | null | undefined)[];

/** Vereinigt die Zeitachsen aller Serien. Ergebnis: `[xs, ...werte je key]`. */
export function alignSeries(series: Series[], keys: string[]): Column[] {
  const byKey = new Map(series.map((s) => [s.key, s.points]));
  const xs = [...new Set(series.flatMap((s) => s.points.map(([t]) => t)))].sort((a, b) => a - b);
  const index = new Map(xs.map((t, i) => [t, i]));
  const cols = keys.map((k) => {
    const col: Column = new Array(xs.length).fill(undefined);
    for (const [t, v] of byKey.get(k) ?? []) col[index.get(t)!] = v;
    return col;
  });
  return [xs, ...cols];
}

/** Zählerstand → Zuwachs je Punkt. Lücken und negative Sprünge ergeben `null`. */
export function deltas(points: Point[]): Point[] {
  return points.map(([t, v], i) => {
    const prev = i > 0 ? points[i - 1][1] : null;
    if (v === null || prev === null || v < prev) return [t, null];
    return [t, v - prev];
  });
}

export function sumValues(series: Series | undefined): number {
  return (series?.points ?? []).reduce((acc, [, v]) => acc + (v ?? 0), 0);
}

const sec = (d: Date) => Math.floor(d.getTime() / 1000);

/** Zeitraum in lokaler Zeit; Bucket-Größe so, dass Serien handlich bleiben. */
export function rangeFor(range: RangeKey, now: Date): { from: number; to: number; bucketS: number | null } {
  const y = now.getFullYear();
  const m = now.getMonth();
  const d = now.getDate();
  switch (range) {
    case "today":
      return { from: sec(new Date(y, m, d)), to: sec(now), bucketS: null };
    case "week":
      return { from: sec(new Date(y, m, d - 6)), to: sec(now), bucketS: 300 };
    case "month":
      return { from: sec(new Date(y, m, 1)), to: sec(now), bucketS: 3600 };
    case "lastMonth":
      return { from: sec(new Date(y, m - 1, 1)), to: sec(new Date(y, m, 1)) - 1, bucketS: 3600 };
  }
}
