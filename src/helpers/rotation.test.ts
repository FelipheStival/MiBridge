import { describe, expect, it } from "vitest";
import { drag, MAX_PITCH } from "./rotation";

describe("dragging the watch", () => {
  it("turns freely sideways and follows the pointer", () => {
    expect(drag({ yaw: 0, pitch: 0 }, 100, 20)).toEqual({ yaw: 1, pitch: 0.2 });
    expect(drag({ yaw: 6, pitch: 0 }, 1000, 0).yaw).toBe(16);
  });

  it("limits the tilt so the watch never flips", () => {
    expect(drag({ yaw: 0, pitch: 0 }, 0, 500).pitch).toBe(MAX_PITCH);
    expect(drag({ yaw: 0, pitch: 0 }, 0, -500).pitch).toBe(-MAX_PITCH);
  });
});
