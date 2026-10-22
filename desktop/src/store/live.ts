// Push-Zustand vom Backend: letzter Snapshot, Verbindungsstatus, Poll-Config.
import { create } from "zustand";
import type { ConnStatus } from "../ipc/bindings/ConnStatus";
import type { PollConfig } from "../ipc/bindings/PollConfig";
import type { ReadOutcome } from "../ipc/bindings/ReadOutcome";
import type { Snapshot } from "../ipc/bindings/Snapshot";

interface LiveState {
  snapshot: Snapshot | null;
  values: Record<string, ReadOutcome>;
  status: ConnStatus | null;
  poll: PollConfig | null;
  refreshing: boolean;
  refreshError: string | null;
}

export const useLive = create<LiveState>(() => ({
  snapshot: null,
  values: {},
  status: null,
  poll: null,
  refreshing: false,
  refreshError: null,
}));

export function setSnapshot(snapshot: Snapshot | null): void {
  if (!snapshot) return;
  const values: Record<string, ReadOutcome> = {};
  for (const o of snapshot.values) values[o.key] = o;
  useLive.setState({ snapshot, values });
}
