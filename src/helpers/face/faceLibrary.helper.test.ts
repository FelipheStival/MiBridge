import { describe, expect, it } from "vitest";
import type { SavedFace } from "../../types/watch";
import { faceLibraryHelper } from "./faceLibrary.helper";

const saved: SavedFace[] = [{ id: "990000000001", name: "A", createdAt: 1_800_000_000, preview: "data:image/png;base64,AAAA" }];

describe("previewOf", () => {
  it("acha a miniatura pelo id do mostrador", () => {
    expect(faceLibraryHelper.previewOf("990000000001", saved)).toBe("data:image/png;base64,AAAA");
  });
  it("não inventa miniatura para um mostrador que não foi desenhado aqui", () => {
    expect(faceLibraryHelper.previewOf("120917344716", saved)).toBeNull();
    expect(faceLibraryHelper.previewOf("990000000001", [])).toBeNull();
  });
});

describe("createdLabel", () => {
  it("escreve a data em português", () => {
    expect(faceLibraryHelper.createdLabel(1_800_000_000)).toMatch(/2027/);
  });
});
