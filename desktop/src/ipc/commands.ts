// Typisierte Wrapper um die Tauri-Commands (siehe src-tauri/src/commands.rs).
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig } from "./bindings/AppConfig";
import type { ConnStatus } from "./bindings/ConnStatus";
import type { ImportReport } from "./bindings/ImportReport";
import type { AuditEntry } from "./bindings/AuditEntry";
import type { CommitResult } from "./bindings/CommitResult";
import type { PendingChange } from "./bindings/PendingChange";
import type { RegValue } from "./bindings/RegValue";
import type { GroupLayout } from "./bindings/GroupLayout";
import type { PollConfig } from "./bindings/PollConfig";
import type { ProbeResult } from "./bindings/ProbeResult";
import type { Register } from "./bindings/Register";
import type { Series } from "./bindings/Series";
import type { Snapshot } from "./bindings/Snapshot";

/** Fehlerform aller Commands (AppError in Rust). */
export interface AppError {
  code: string;
  message: string;
}

export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String((e as AppError).message);
  return String(e);
}

export const api = {
  getRegisters: () => invoke<Register[]>("get_registers"),
  getGroupLayout: () => invoke<GroupLayout>("get_group_layout"),
  getConfig: () => invoke<AppConfig>("get_config"),
  setConfig: (cfg: AppConfig) => invoke<AppConfig>("set_config", { cfg }),
  testConnection: (cfg: AppConfig) => invoke<ProbeResult>("test_connection", { cfg }),
  getSnapshot: () => invoke<Snapshot | null>("get_snapshot"),
  getConnStatus: () => invoke<ConnStatus>("get_conn_status"),
  refreshNow: () => invoke<Snapshot>("refresh_now"),
  getPollConfig: () => invoke<PollConfig>("get_poll_config"),
  setPolling: (enabled: boolean, intervalS?: number) =>
    invoke<PollConfig>("set_polling", { enabled, intervalS }),
  querySeries: (keys: string[], from: number, to: number, bucketS: number | null) =>
    invoke<Series[]>("query_series", { keys, from, to, bucketS }),
  importLegacyCsv: (dir: string, dryRun: boolean) =>
    invoke<ImportReport>("import_legacy_csv", { dir, dryRun }),
  getPending: () => invoke<PendingChange[]>("get_pending"),
  stageChange: (key: string, newValue: RegValue) => invoke<PendingChange[]>("stage_change", { key, newValue }),
  discardChange: (key: string) => invoke<PendingChange[]>("discard_change", { key }),
  discardAll: () => invoke<PendingChange[]>("discard_all"),
  commitAll: (forceExternal: boolean) => invoke<CommitResult[]>("commit_all", { forceExternal }),
  queryAudit: (from: number, to: number, limit: number) => invoke<AuditEntry[]>("query_audit", { from, to, limit }),
  pruneSamples: (olderThanDays: number) => invoke<number>("prune_samples", { olderThanDays }),
};
