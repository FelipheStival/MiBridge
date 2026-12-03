import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RelogioEvent } from "../../types/events";
import { alarmService as alarm } from "../../services/alarm/alarm.service";
import { watchService as watch } from "../../services/watch/watch.service";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import { startAlarmEngine } from "./useAlarmEngine";

let emitEvent: (event: RelogioEvent) => void = () => {};

vi.mock("../../services/alarm/alarm.service", () => ({
  alarmService: {
    loadAlarmState: vi.fn(),
    saveAlarmState: vi.fn(async () => {}),
    setTrayAlert: vi.fn(async () => {}),
    announceAlarmsChanged: vi.fn(async () => {}),
    notify: vi.fn(async () => {}),
  },
}));
vi.mock("../../services/watch/watch.service", () => ({
  watchService: {
    onWatchEvent: vi.fn(async (handler: (event: RelogioEvent) => void) => {
      emitEvent = handler;
      return () => {};
    }),
  },
}));

const rule = { id: "r", metric: "heartRate" as const, op: "above" as const, threshold: 100, intervalMinutes: 10, enabled: true };
const stats = (heartRate: number): RelogioEvent => ({ kind: "stats", steps: null, calories: null, heartRate, standingHours: null });

async function mount() {
  startAlarmEngine();
  await vi.waitFor(() => expect(watch.onWatchEvent).toHaveBeenCalled());
}

const fire = async (event: RelogioEvent) => {
  emitEvent(event);
  await Promise.resolve();
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(alarm.loadAlarmState).mockResolvedValue({ rules: [rule], history: [], unread: 0 });
  useAlarmStore.setState({ rules: [], history: [], unread: 0 });
});

describe("alarm engine", () => {
  it("fires a notification and records it for a new reading over the limit", async () => {
    await mount();
    await fire(stats(120));
    expect(alarm.notify).toHaveBeenCalledWith("Alarme: Batimentos", "Batimentos: 120 bpm (acima de 100 bpm)");
    expect(useAlarmStore.getState().unread).toBe(1);
    expect(alarm.setTrayAlert).toHaveBeenCalledWith(true);
  });

  it("does nothing for a reading under the limit", async () => {
    await mount();
    await fire(stats(80));
    expect(alarm.notify).not.toHaveBeenCalled();
    expect(useAlarmStore.getState().unread).toBe(0);
  });

  it("does not repeat the notification inside the rule's interval", async () => {
    await mount();
    await fire(stats(120));
    await fire(stats(130));
    expect(alarm.notify).toHaveBeenCalledTimes(1);
  });
});
