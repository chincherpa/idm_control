// Schlanker React-Wrapper um uPlot: erzeugt/zerstört die Instanz, reicht Daten
// per setData durch und passt die Breite per ResizeObserver an.
import { useEffect, useRef } from "react";
import uPlot from "uplot";
import "uplot/dist/uPlot.min.css";

interface Props {
  /** Optionen ohne width/height; Änderung der Identität erzeugt die Instanz neu. */
  opts: Omit<uPlot.Options, "width" | "height">;
  data: uPlot.AlignedData;
  height?: number;
}

export function UPlotChart({ opts, data, height = 260 }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const plot = useRef<uPlot | null>(null);
  const latest = useRef(data);
  latest.current = data;

  useEffect(() => {
    const el = host.current;
    if (!el) return;
    const u = new uPlot({ ...opts, width: el.clientWidth || 600, height }, latest.current, el);
    plot.current = u;
    const ro = new ResizeObserver(([entry]) => {
      const w = Math.floor(entry.contentRect.width);
      if (w > 0 && w !== u.width) u.setSize({ width: w, height });
    });
    ro.observe(el);
    return () => {
      ro.disconnect();
      u.destroy();
      plot.current = null;
    };
  }, [opts, height]);

  useEffect(() => {
    plot.current?.setData(data);
  }, [data]);

  return <div ref={host} className="uplot-host" />;
}

/** Liest eine CSS-Custom-Property (z. B. Serienfarben aus theme.css). */
export function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}
