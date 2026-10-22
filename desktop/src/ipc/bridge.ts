// Verdrahtet Backend-Events mit den Stores. Einmal vor dem ersten Render aufrufen.
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api } from "./commands";
import type { ConnStatus } from "./bindings/ConnStatus";
import type { PollConfig } from "./bindings/PollConfig";
import type { Snapshot } from "./bindings/Snapshot";
import { setSnapshot, useLive } from "../store/live";
import { useConfig } from "../store/config";

export async function initBridge(): Promise<() => void> {
  const unlisten: UnlistenFn[] = await Promise.all([
    listen<Snapshot>("live:update", (e) => setSnapshot(e.payload)),
    listen<ConnStatus>("conn:status", (e) => useLive.setState({ status: e.payload })),
    listen<PollConfig>("poll:config", (e) => useLive.setState({ poll: e.payload })),
  ]);
  // Erst nach dem Abonnieren den Ist-Zustand holen, damit nichts verloren geht.
  const [snap, status, poll, config] = await Promise.all([
    api.getSnapshot(),
    api.getConnStatus(),
    api.getPollConfig(),
    api.getConfig(),
  ]);
  setSnapshot(snap);
  useLive.setState({ status, poll });
  useConfig.setState({ config });
  return () => unlisten.forEach((f) => f());
}
