import { useState } from "react";
import { api, errorMessage } from "../ipc/commands";
import { S } from "../lib/strings";
import { setSnapshot, useLive } from "../store/live";
import { useConfig } from "../store/config";

function ConnBadge() {
  const status = useLive((s) => s.status);
  const state = status?.state ?? "unknown";
  const text = state === "connected" ? S.connected : state === "error" ? S.connError : S.connUnknown;
  return (
    <span className={`badge ${state}`} title={status?.message ?? undefined}>
      {text}
    </span>
  );
}

function PollControl() {
  const poll = useLive((s) => s.poll);
  const [draft, setDraft] = useState<string | null>(null);
  if (!poll) return null;
  const apply = (enabled: boolean, interval?: number) =>
    api.setPolling(enabled, interval).then(
      (p) => useLive.setState({ poll: p, refreshError: null }),
      (e) => useLive.setState({ refreshError: errorMessage(e) }),
    );
  const commitDraft = () => {
    if (draft === null) return;
    const n = Number(draft);
    setDraft(null);
    if (Number.isFinite(n) && n !== poll.intervalS) apply(poll.enabled, n);
  };
  return (
    <span className="poll">
      <label>
        <input type="checkbox" checked={poll.enabled} onChange={(e) => apply(e.target.checked)} /> {S.autoPoll}
      </label>
      <input
        type="number"
        min={5}
        value={draft ?? poll.intervalS}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={commitDraft}
        onKeyDown={(e) => e.key === "Enter" && commitDraft()}
      />
      {S.everySeconds}
    </span>
  );
}

export function AppHeader() {
  const snapshot = useLive((s) => s.snapshot);
  const refreshing = useLive((s) => s.refreshing);
  const refreshError = useLive((s) => s.refreshError);
  const status = useLive((s) => s.status);

  const refresh = async () => {
    useLive.setState({ refreshing: true, refreshError: null });
    try {
      setSnapshot(await api.refreshNow());
    } catch (e) {
      useLive.setState({ refreshError: errorMessage(e) });
    } finally {
      useLive.setState({ refreshing: false });
    }
  };

  const ts = snapshot ? new Date(snapshot.ts * 1000).toLocaleString("de-DE") : null;
  const error = refreshError ?? (status?.state === "error" ? status.message : null);

  return (
    <header className="header">
      <h1>🔥 {S.appTitle}</h1>
      {error && <span className="error-text">❌ {error}</span>}
      <ConnBadge />
      <span className="ts">{ts ? `${S.lastRead}: ${ts}` : S.noReadYet}</span>
      <PollControl />
      <button className="primary" onClick={refresh} disabled={refreshing}>
        {refreshing ? S.refreshing : S.refreshNow}
      </button>
      <button onClick={() => useConfig.setState({ dialogOpen: true })} title={S.connDialogTitle}>
        {S.settings}
      </button>
    </header>
  );
}
