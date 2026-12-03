import { create } from "zustand";

export type LoginStep = "idle" | "opening" | "waiting";

type XiaomiStore = {
  step: LoginStep;
  fetched: string[];
  error: string;
};

export const useXiaomiStore = create<XiaomiStore>()(() => ({ step: "idle", fetched: [], error: "" }));
