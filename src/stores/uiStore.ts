import { create } from "zustand";

export type Screen = "home" | "setup" | "device";
export type SetupStep = 1 | 2 | 3;

type UiStore = {
  screen: Screen;
  step: SetupStep;
  go: (screen: Screen) => void;
  setStep: (step: SetupStep) => void;
  addDevice: () => void;
};

export const useUiStore = create<UiStore>()((set) => ({
  screen: "home",
  step: 1,
  go: (screen) => set({ screen }),
  setStep: (step) => set({ step }),
  addDevice: () => set({ screen: "setup", step: 1 }),
}));
