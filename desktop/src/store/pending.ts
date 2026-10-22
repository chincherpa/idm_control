// Spiegel des Rust-PendingStore plus Commit-Status. Die Wahrheit liegt in Rust.
import { create } from "zustand";
import type { CommitResult } from "../ipc/bindings/CommitResult";
import type { PendingChange } from "../ipc/bindings/PendingChange";

interface PendingState {
  pending: PendingChange[];
  results: CommitResult[];
  committing: boolean;
  progress: { index: number; total: number; key: string } | null;
  error: string | null;
}

export const usePending = create<PendingState>(() => ({
  pending: [],
  results: [],
  committing: false,
  progress: null,
  error: null,
}));
