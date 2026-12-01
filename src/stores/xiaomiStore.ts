import { create } from "zustand";

export type LoginStep = "idle" | "opening" | "waiting";

type XiaomiStore = {
  step: LoginStep;
  /** Names of the watches whose key came from the account. */
  fetched: string[];
  error: string;
};

/** Kept outside the panel so a login survives the panel being hidden. */
export const useXiaomiStore = create<XiaomiStore>()(() => ({ step: "idle", fetched: [], error: "" }));
