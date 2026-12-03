import { describe, expect, it } from "vitest";
import { rotationHelper, MAX_PITCH } from "./rotation.helper";

describe("dragging the watch", () => {
  it("turns freely sideways and follows the pointer", () => {
    expect(rotationHelper.drag({ yaw: 0, pitch: 0 }, 100, 20)).toEqual({ yaw: 1, pitch: 0.2 });
    expect(rotationHelper.drag({ yaw: 6, pitch: 0 }, 1000, 0).yaw).toBe(16);
  });

  it("limits the tilt so the watch never flips", () => {
    expect(rotationHelper.drag({ yaw: 0, pitch: 0 }, 0, 500).pitch).toBe(MAX_PITCH);
    expect(rotationHelper.drag({ yaw: 0, pitch: 0 }, 0, -500).pitch).toBe(-MAX_PITCH);
  });
});
