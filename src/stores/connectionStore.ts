import { create } from "zustand";
import { MODELS } from "../helpers/models";
import type { Device, SavedWatch } from "../types/watch";

type ConnectionStore = {
  /** Chosen model, used to filter the Bluetooth list. */
  model: string;
  /** Address picked in the list. */
  selected: string;
  /** Key typed by the user; empty means "use the fetched or saved one". */
  key: string;
  showAll: boolean;
  saved: SavedWatch;
  /** The watch of the latest connection attempt. */
  target: Device | null;
  setModel: (model: string) => void;
  setSelected: (selected: string) => void;
  setKey: (key: string) => void;
  setShowAll: (showAll: boolean) => void;
  setSaved: (saved: SavedWatch) => void;
  setTarget: (target: Device) => void;
};

export const useConnectionStore = create<ConnectionStore>()((set) => ({
  model: MODELS[0].id,
  selected: "",
  key: "",
  showAll: false,
  saved: null,
  target: null,
  setModel: (model) => set({ model, selected: "" }),
  setSelected: (selected) => set({ selected }),
  setKey: (key) => set({ key }),
  setShowAll: (showAll) => set({ showAll }),
  setSaved: (saved) => set({ saved }),
  setTarget: (target) => set({ target }),
}));
