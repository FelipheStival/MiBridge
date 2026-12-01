import { describe, expect, it } from "vitest";
import { displayName } from "./models";

describe("device names on the list", () => {
  it("drops the unit suffix", () => {
    expect(displayName("Redmi Watch 5 Lite 1234")).toBe("Redmi Watch 5 Lite");
    expect(displayName("Xiaomi Watch S3 0a1f")).toBe("Xiaomi Watch S3");
  });

  it("keeps names without one", () => {
    for (const name of ["Redmi Watch 5", "Redmi Watch Move", "Fone"]) expect(displayName(name)).toBe(name);
  });
});
