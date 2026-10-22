import { formatValue } from "../lib/format";
import { S } from "../lib/strings";
import { useLive } from "../store/live";
import { useRegistry } from "../store/registry";
import type { Register } from "../ipc/bindings/Register";

function MetricTile({ reg }: { reg: Register }) {
  const outcome = useLive((s) => s.values[reg.key]);
  const failed = outcome !== undefined && outcome.value === null;
  return (
    <div className={`tile${failed ? " failed" : ""}`} title={outcome?.error ?? undefined}>
      <div className="label">{reg.label}</div>
      <div className="value">{formatValue(outcome?.value ?? null, reg)}</div>
    </div>
  );
}

function GroupPanel({ group }: { group: string }) {
  const regs = useRegistry((s) => s.registers).filter((r) => r.group === group);
  if (regs.length === 0) return null;
  return (
    <div className="group">
      <h3>{group}</h3>
      <div className="tiles">
        {regs.map((r) => (
          <MetricTile key={r.key} reg={r} />
        ))}
      </div>
    </div>
  );
}

export function LiveOverview() {
  const groups = useRegistry((s) => s.layout.live);
  return (
    <section className="panel">
      <h2>{S.liveOverview}</h2>
      {groups.map((g) => (
        <GroupPanel key={g} group={g} />
      ))}
    </section>
  );
}
