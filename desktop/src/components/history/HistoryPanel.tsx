import { useEffect, useMemo, useState } from "react";
import uPlot from "uplot";
import { api, errorMessage } from "../../ipc/commands";
import type { Series } from "../../ipc/bindings/Series";
import { S } from "../../lib/strings";
import { alignSeries, deltas, rangeFor, sumValues, type RangeKey } from "../../lib/uplotData";
import { useLive } from "../../store/live";
import { useRegistry } from "../../store/registry";
import { cssVar, UPlotChart } from "./UPlotChart";

const RANGES: [RangeKey, string][] = [
  ["today", "Heute"],
  ["week", "Letzte 7 Tage"],
  ["month", "Aktueller Monat"],
  ["lastMonth", "Letzter Monat"],
];

const TEMP_KEYS = ["at_aktuell", "puffer", "vl_wp", "hka_vl", "hka_raum"];
const WATER_KEYS = ["ww_oben", "frischwasser_zapf", "frischwasser_soll"];
const ENERGY_KEYS = ["leistung", "energie_heizen", "energie_kuehlen", "sg_status"];
const ALL_KEYS = [...new Set([...TEMP_KEYS, ...WATER_KEYS, "verdichter", ...ENERGY_KEYS])];

/** Serien vom Backend; verwirft Antworten, die von einem neueren Request überholt wurden. */
function useSeries(range: RangeKey, reloadToken: number) {
  const [state, setState] = useState<{ series: Series[]; error: string | null; loading: boolean }>({
    series: [],
    error: null,
    loading: true,
  });
  useEffect(() => {
    let stale = false;
    const { from, to, bucketS } = rangeFor(range, new Date());
    setState((s) => ({ ...s, loading: true }));
    api.querySeries(ALL_KEYS, from, to, bucketS).then(
      (series) => !stale && setState({ series, error: null, loading: false }),
      (e) => !stale && setState({ series: [], error: errorMessage(e), loading: false }),
    );
    return () => {
      stale = true;
    };
  }, [range, reloadToken]);
  return state;
}

const axisStyle = (): Partial<uPlot.Axis> => ({
  stroke: cssVar("--text-dim"),
  grid: { stroke: cssVar("--border"), width: 1 },
  ticks: { stroke: cssVar("--border"), width: 1 },
});

const fmtTime = new Intl.DateTimeFormat("de-DE", { hour: "2-digit", minute: "2-digit" });
const fmtDay = new Intl.DateTimeFormat("de-DE", { day: "2-digit", month: "2-digit" });
const fmtFull = new Intl.DateTimeFormat("de-DE", { dateStyle: "short", timeStyle: "short" });

/** X-Achse in deutscher Schreibweise: Uhrzeit bei kurzen, Datum bei langen Spannen. */
const timeAxis = (): uPlot.Axis => ({
  ...axisStyle(),
  values: (u, splits) => {
    const span = (u.scales.x.max ?? 0) - (u.scales.x.min ?? 0);
    const f = span > 2 * 86_400 ? fmtDay : fmtTime;
    return splits.map((t) => f.format(new Date(t * 1000)));
  },
});

const timeSeries: uPlot.Series = { label: "Zeit", value: (_u, t) => (t == null ? "—" : fmtFull.format(new Date(t * 1000))) };

/** Skala ab 0, mindestens bis 1 — konstante Nullen sollen nicht 0..100 zeigen. */
const fromZero: uPlot.Scale = { range: (_u, _min, max) => [0, Math.max(1, max ?? 1)] };

function lineSeries(label: string, color: string, extra: Partial<uPlot.Series> = {}): uPlot.Series {
  return { label, stroke: color, width: 1.5, spanGaps: false, ...extra };
}

function Chart({ title, opts, data, footer }: { title: string; opts: uPlot.Options | null; data: uPlot.AlignedData; footer?: string }) {
  const empty = data[0].length === 0;
  return (
    <div className="chart">
      <h3>{title}</h3>
      {empty || !opts ? <p className="muted">{title}: keine Daten im Zeitraum.</p> : <UPlotChart opts={opts} data={data} />}
      {footer && !empty && <p className="muted">{footer}</p>}
    </div>
  );
}

function formatDuration(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.round((seconds % 3600) / 60);
  return `${h} h ${m} min`;
}

export function HistoryPanel() {
  const [range, setRange] = useState<RangeKey>("today");
  const lastTs = useLive((s) => s.snapshot?.ts ?? 0);
  // "Heute" bei jedem neuen Snapshot nachladen; die anderen Zeiträume ändern sich kaum.
  const { series, error, loading } = useSeries(range, range === "today" ? lastTs : 0);
  const byKey = useRegistry((s) => s.byKey);
  const pollIntervalS = useLive((s) => s.poll?.intervalS ?? 30);
  const label = (k: string) => byKey.get(k)?.label ?? k;
  const colors = useMemo(() => [1, 2, 3, 4, 5].map((i) => cssVar(`--series-${i}`)), []);

  const temp = useMemo(() => {
    const opts: uPlot.Options = {
      width: 0, height: 0,
      series: [timeSeries, ...TEMP_KEYS.map((k, i) => lineSeries(label(k), colors[i]))],
      axes: [timeAxis(), { ...axisStyle(), label: "°C" }],
    };
    return { opts, data: alignSeries(series, TEMP_KEYS) as uPlot.AlignedData };
  }, [series, byKey, colors]);

  const water = useMemo(() => {
    const opts: uPlot.Options = {
      width: 0, height: 0,
      series: [
        timeSeries,
        lineSeries(label("ww_oben"), colors[0]),
        lineSeries(label("frischwasser_zapf"), colors[1]),
        lineSeries(label("frischwasser_soll"), colors[2], { dash: [6, 4], width: 1 }),
      ],
      axes: [timeAxis(), { ...axisStyle(), label: "°C" }],
    };
    return { opts, data: alignSeries(series, WATER_KEYS) as uPlot.AlignedData };
  }, [series, byKey, colors]);

  const compressor = useMemo(() => {
    const opts: uPlot.Options = {
      width: 0, height: 0,
      scales: { y: fromZero },
      series: [timeSeries, lineSeries("Verdichter", colors[0], { paths: uPlot.paths.stepped!({ align: 1 }) })],
      axes: [timeAxis(), axisStyle()],
    };
    const v = series.find((s) => s.key === "verdichter");
    // Jeder Ein-Messpunkt steht für ein Poll-Intervall Laufzeit (Buckets sind Summen).
    const runtime = sumValues(v) * pollIntervalS;
    return {
      opts,
      data: alignSeries(series, ["verdichter"]) as uPlot.AlignedData,
      footer: `Laufzeit im Zeitraum ≈ ${formatDuration(runtime)} (bei ${pollIntervalS} s Poll-Intervall)`,
    };
  }, [series, colors, pollIntervalS]);

  const energy = useMemo(() => {
    const derived: Series[] = series.map((s) =>
      s.key === "energie_heizen" || s.key === "energie_kuehlen" ? { key: s.key, points: deltas(s.points) } : s,
    );
    const opts: uPlot.Options = {
      width: 0, height: 0,
      scales: { kw: fromZero, kwh: fromZero, sg: { range: [0, 10] } },
      series: [
        timeSeries,
        lineSeries(`${label("leistung")} [kW]`, colors[0], { scale: "kw" }),
        lineSeries("Δ Wärme Heizen [kWh]", colors[1], { scale: "kwh" }),
        lineSeries("Δ Wärme Kühlen [kWh]", colors[4], { scale: "kwh" }),
        lineSeries(label("sg_status"), colors[3], { scale: "sg", paths: uPlot.paths.stepped!({ align: 1 }), width: 1 }),
      ],
      axes: [
        timeAxis(),
        { ...axisStyle(), scale: "kw", label: "kW" },
        { ...axisStyle(), scale: "kwh", label: "kWh", side: 1, grid: { show: false } },
      ],
    };
    return { opts, data: alignSeries(derived, ENERGY_KEYS) as uPlot.AlignedData };
  }, [series, byKey, colors]);

  return (
    <section className="panel">
      <h2>{S.history}</h2>
      <div className="tabs" role="tablist">
        {RANGES.map(([k, text]) => (
          <button key={k} role="tab" aria-selected={range === k} className={range === k ? "tab active" : "tab"} onClick={() => setRange(k)}>
            {text}
          </button>
        ))}
        {loading && <span className="muted">lädt…</span>}
      </div>
      {error && <p className="error-text">{error}</p>}
      <div className="charts">
        <Chart title="Temperaturen" {...temp} />
        <Chart title="Warmwasser" {...water} />
        <Chart title="Verdichter" {...compressor} />
        <Chart title="Energie" {...energy} />
      </div>
    </section>
  );
}
