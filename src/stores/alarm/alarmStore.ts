import { create } from "zustand";
import { alarmService } from "../../services/alarm/alarm.service";
import type { AlarmEvent, AlarmRule, AlarmState } from "../../types/alarm";

const HISTORY_LIMIT = 200;

export function reduceAlarm(state: AlarmState, event: AlarmEvent): AlarmState {
  const history = [event, ...state.history].slice(0, HISTORY_LIMIT);
  return { ...state, history, unread: state.unread + 1 };
}

type AlarmStore = AlarmState & {
  load: () => Promise<void>;
  fire: (events: AlarmEvent[]) => Promise<void>;
  saveRule: (rule: AlarmRule) => Promise<void>;
  deleteRule: (id: string) => Promise<void>;
  merge: (rules: AlarmRule[], history: AlarmEvent[]) => Promise<number>;
  markRead: () => Promise<void>;
  clearHistory: () => Promise<void>;
};

async function persist(state: AlarmState) {
  const { rules, history, unread } = state;
  await alarmService.saveAlarmState({ rules, history, unread }).catch(() => {});
  await alarmService.setTrayAlert(unread > 0).catch(() => {});
  await alarmService.announceAlarmsChanged().catch(() => {});
}

export const useAlarmStore = create<AlarmStore>()((set, get) => ({
  rules: [],
  history: [],
  unread: 0,
  load: async () => {
    set(await alarmService.loadAlarmState());
  },
  fire: async (events) => {
    set((s) => events.reduce(reduceAlarm, s));
    await persist(get());
  },
  saveRule: async (rule) => {
    if (!(rule.intervalMinutes >= 1)) return;
    const rules = get().rules;
    set({ rules: rules.some((r) => r.id === rule.id) ? rules.map((r) => (r.id === rule.id ? rule : r)) : [...rules, rule] });
    await persist(get());
  },
  deleteRule: async (id) => {
    set({ rules: get().rules.filter((r) => r.id !== id) });
    await persist(get());
  },
  // de um backup: só entra o que não existe; devolve quantas regras são novas
  merge: async (rules, history) => {
    const state = get();
    const newRules = rules.filter((r) => !state.rules.some((mine) => mine.id === r.id));
    const newHistory = history.filter((h) => !state.history.some((mine) => mine.id === h.id));
    set({
      rules: [...state.rules, ...newRules],
      history: [...state.history, ...newHistory].sort((a, b) => b.timestamp - a.timestamp).slice(0, HISTORY_LIMIT),
    });
    await persist(get());
    return newRules.length;
  },
  markRead: async () => {
    set({ unread: 0 });
    await persist(get());
  },
  clearHistory: async () => {
    set({ history: [], unread: 0 });
    await persist(get());
  },
}));
