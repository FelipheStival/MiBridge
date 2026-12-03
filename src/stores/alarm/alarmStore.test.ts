import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AlarmEvent } from "../../types/alarm";
import { alarmService as service } from "../../services/alarm/alarm.service";
import { reduceAlarm, useAlarmStore } from "./alarmStore";

vi.mock("../../services/alarm/alarm.service", () => ({
  alarmService: {
    loadAlarmState: vi.fn(),
    saveAlarmState: vi.fn(async () => {}),
    setTrayAlert: vi.fn(async () => {}),
    announceAlarmsChanged: vi.fn(async () => {}),
  },
}));

const event = (id: string): AlarmEvent => ({ id, ruleId: "r", metric: "heartRate", message: "x", timestamp: 2 });

describe("alarmStore", () => {
  it("prepends a new alarm and increments unread", () => {
    const state = { rules: [], history: [event("a0")], unread: 2 };
    const next = reduceAlarm(state, event("a1"));
    expect(next.history[0].id).toBe("a1");
    expect(next.history).toHaveLength(2);
    expect(next.unread).toBe(3);
  });

  it("caps history at 200 entries", () => {
    const history = Array.from({ length: 200 }, (_, i) => event(`old-${i}`));
    const state = { rules: [], history, unread: 0 };
    const next = reduceAlarm(state, event("new"));
    expect(next.history).toHaveLength(200);
    expect(next.history[0].id).toBe("new");
    expect(next.history.some((h) => h.id === "old-199")).toBe(false);
  });
});

const rule = (id: string, threshold = 100) => ({ id, metric: "heartRate" as const, op: "above" as const, threshold, intervalMinutes: 10, enabled: true });

describe("alarmStore actions", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useAlarmStore.setState({ rules: [], history: [], unread: 0 });
  });

  it("loads what is saved", async () => {
    vi.mocked(service.loadAlarmState).mockResolvedValueOnce({ rules: [rule("a")], history: [event("h")], unread: 1 });
    await useAlarmStore.getState().load();
    expect(useAlarmStore.getState()).toMatchObject({ rules: [rule("a")], unread: 1 });
  });

  it("a firing is saved, lights the tray dot and tells the other windows", async () => {
    await useAlarmStore.getState().fire([event("a1")]);
    expect(service.saveAlarmState).toHaveBeenCalledWith({ rules: [], history: [event("a1")], unread: 1 });
    expect(service.setTrayAlert).toHaveBeenCalledWith(true);
    expect(service.announceAlarmsChanged).toHaveBeenCalledOnce();
  });

  it("saves a new rule, replaces one with the same id and deletes", async () => {
    const { saveRule, deleteRule } = useAlarmStore.getState();
    await saveRule(rule("a"));
    await saveRule(rule("b"));
    await saveRule(rule("a", 150));
    expect(useAlarmStore.getState().rules).toEqual([rule("a", 150), rule("b")]);
    await deleteRule("a");
    expect(useAlarmStore.getState().rules).toEqual([rule("b")]);
    expect(service.saveAlarmState).toHaveBeenLastCalledWith({ rules: [rule("b")], history: [], unread: 0 });
  });

  it("refuses an interval below one minute", async () => {
    await useAlarmStore.getState().saveRule({ ...rule("a"), intervalMinutes: 0 });
    expect(useAlarmStore.getState().rules).toEqual([]);
    expect(service.saveAlarmState).not.toHaveBeenCalled();
  });

  it("marking as read and clearing turn the tray dot off", async () => {
    useAlarmStore.setState({ rules: [rule("a")], history: [event("h")], unread: 2 });
    await useAlarmStore.getState().markRead();
    expect(service.setTrayAlert).toHaveBeenLastCalledWith(false);
    expect(useAlarmStore.getState()).toMatchObject({ unread: 0, history: [event("h")] });
    await useAlarmStore.getState().clearHistory();
    expect(service.saveAlarmState).toHaveBeenLastCalledWith({ rules: [rule("a")], history: [], unread: 0 });
  });
});
