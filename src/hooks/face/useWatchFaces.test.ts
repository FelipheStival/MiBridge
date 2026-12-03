import { describe, expect, it, vi } from "vitest";
import { watchService } from "../../services/watch/watch.service";
import { deleteFromWatch } from "./useWatchFaces";

vi.mock("../../services/watch/watch.service", () => ({ watchService: { deleteWatchface: vi.fn() } }));

describe("apagar um mostrador do relógio", () => {
  it("devolve o motivo quando o relógio recusa", async () => {
    vi.mocked(watchService.deleteWatchface).mockResolvedValueOnce(undefined).mockRejectedValueOnce("O relógio não está conectado.");
    expect(await deleteFromWatch("1")).toBeNull();
    expect(await deleteFromWatch("1")).toBe("O relógio não está conectado.");
  });
});
