import { describe, expect, it } from "vitest";
import type { AlarmEvent } from "../types/alarm";
import { reduceAlarm } from "./alarmStore";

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
