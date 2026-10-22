import { create } from "zustand";
import type { AppConfig } from "../ipc/bindings/AppConfig";

export const useConfig = create<{ config: AppConfig | null; dialogOpen: boolean }>(() => ({
  config: null,
  dialogOpen: false,
}));
