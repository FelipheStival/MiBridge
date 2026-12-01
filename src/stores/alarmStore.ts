import { create } from "zustand";
import * as alarm from "../services/alarm";
import type { AlarmEvent, AlarmRule, AlarmState } from "../types/alarm";

const HISTORY_LIMIT = 200;

/** Põe o novo disparo no topo do histórico e incrementa as não-lidas. */
export function reduceAlarm(state: AlarmState, event: AlarmEvent): AlarmState {
  const history = [event, ...state.history].slice(0, HISTORY_LIMIT);
  return { ...state, history, unread: state.unread + 1 };
}

type AlarmStore = AlarmState & {
  load: () => Promise<void>;
  applyAlarm: (event: AlarmEvent) => void;
  saveRule: (rule: AlarmRule) => Promise<void>;
  deleteRule: (id: string) => Promise<void>;
  markRead: () => Promise<void>;
  clearHistory: () => Promise<void>;
};

export const useAlarmStore = create<AlarmStore>()((set, get) => ({
  rules: [],
  history: [],
  unread: 0,
  load: async () => {
    try {
      set(await alarm.getAlarmState());
    } catch {
      // mantém o estado atual se o backend falhar
    }
  },
  applyAlarm: (event) => set((s) => reduceAlarm(s, event)),
  saveRule: async (rule) => {
    await alarm.saveAlarm(rule).catch(() => {});
    await get().load();
  },
  deleteRule: async (id) => {
    await alarm.deleteAlarm(id).catch(() => {});
    await get().load();
  },
  markRead: async () => {
    await alarm.markAlarmsRead().catch(() => {});
    set({ unread: 0 });
  },
  clearHistory: async () => {
    await alarm.clearAlarmHistory().catch(() => {});
    set({ history: [], unread: 0 });
  },
}));
