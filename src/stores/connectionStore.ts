import { create } from "zustand";
import { MODELS } from "../helpers/models/models.helper";
import type { Device, SavedWatch } from "../types/watch";

type ConnectionStore = {
  model: string;
  selected: string;
  key: string;
  showAll: boolean;
  saved: SavedWatch;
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
