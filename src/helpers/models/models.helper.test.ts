import { describe, expect, it } from "vitest";
import { modelsHelper } from "./models.helper";

describe("device names on the list", () => {
  it("drops the unit suffix", () => {
    expect(modelsHelper.displayName("Redmi Watch 5 Lite 1234")).toBe("Redmi Watch 5 Lite");
    expect(modelsHelper.displayName("Xiaomi Watch S3 0a1f")).toBe("Xiaomi Watch S3");
  });

  it("keeps names without one", () => {
    for (const name of ["Redmi Watch 5", "Redmi Watch Move", "Fone"]) expect(modelsHelper.displayName(name)).toBe(name);
  });
});

describe("modelos com mostradores customizados", () => {
  it("só o Redmi Watch 5 Lite, com ou sem o sufixo da unidade", () => {
    for (const name of ["Redmi Watch 5 Lite 1234", "Redmi Watch 5 Lite"]) expect(modelsHelper.supportsFaces(name)).toBe(true);
    for (const name of ["Redmi Watch 5 1234", "Redmi Watch 5 Active 1234", "Xiaomi Watch S3 0A1F", "Fone"]) expect(modelsHelper.supportsFaces(name)).toBe(false);
  });
});
