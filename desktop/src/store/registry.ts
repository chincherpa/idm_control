// Registertabelle + Gruppenlayout: einmal beim Boot geladen, danach unveränderlich.
import { create } from "zustand";
import { api } from "../ipc/commands";
import type { GroupLayout } from "../ipc/bindings/GroupLayout";
import type { Register } from "../ipc/bindings/Register";

interface RegistryState {
  registers: Register[];
  byKey: Map<string, Register>;
  layout: GroupLayout;
  loaded: boolean;
}

export const useRegistry = create<RegistryState>(() => ({
  registers: [],
  byKey: new Map(),
  layout: { live: [], settings: [] },
  loaded: false,
}));

export async function loadRegistry(): Promise<void> {
  const [registers, layout] = await Promise.all([api.getRegisters(), api.getGroupLayout()]);
  useRegistry.setState({
    registers,
    byKey: new Map(registers.map((r) => [r.key, r])),
    layout,
    loaded: true,
  });
}
