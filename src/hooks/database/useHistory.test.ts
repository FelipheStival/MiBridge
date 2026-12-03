import { beforeEach, describe, expect, it, vi } from "vitest";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { initialWatchData, useWatchStore } from "../../stores/watch/watchStore";
import { startHistory } from "./useHistory";

const bus = vi.hoisted(() => ({ changed: () => {}, event: (_: unknown) => {}, saved: null as null | { address: string; name: string } }));

vi.mock("../../database/drizzle/migrate/migrate", () => ({ migrate: vi.fn(async () => {}) }));
vi.mock("../../database/repositories", () => ({ repositories: { history: { loadHistory: vi.fn() } } }));
vi.mock("../../services/history/history.service", () => ({
  historyService: { onHistoryChanged: vi.fn(async (handler: () => void) => ((bus.changed = handler), () => {})) },
}));
vi.mock("../../services/watch/watch.service", () => ({
  watchService: {
    getSavedWatch: vi.fn(async () => bus.saved),
    onWatchEvent: vi.fn(async (handler: (event: unknown) => void) => ((bus.event = handler), () => {})),
  },
}));

const load = vi.mocked(repositories.history.loadHistory);
const settled = () => databaseQueue(async () => {});

beforeEach(() => {
  vi.clearAllMocks();
  load.mockResolvedValue([{ kind: "battery", level: 70, charging: false }]);
  bus.saved = { address: "AA:BB:CC:00:12:34", name: "Relógio de teste" };
  useWatchStore.setState({ ...initialWatchData, error: null });
});

describe("mostrar o histórico do banco", () => {
  it("lê ao abrir e põe na tela", async () => {
    startHistory();
    await settled();
    expect(load).toHaveBeenCalledExactlyOnceWith("AA:BB:CC:00:12:34");
    expect(useWatchStore.getState().battery?.level).toBe(70);
  });

  it("relê quando o histórico muda e quando o relógio autentica, não a cada evento", async () => {
    startHistory();
    await settled();
    bus.changed();
    bus.event({ kind: "status", state: "authenticated", error: null });
    bus.event({ kind: "status", state: "connecting", error: null });
    bus.event({ kind: "battery", level: 1, charging: false });
    await settled();
    expect(load).toHaveBeenCalledTimes(3);
  });

  it("sem relógio salvo não lê nada", async () => {
    bus.saved = null;
    startHistory();
    await settled();
    expect(load).not.toHaveBeenCalled();
  });

  it("leitura que falha aparece na tela, e a próxima ainda acontece", async () => {
    load.mockRejectedValueOnce("banco corrompido");
    startHistory();
    await settled();
    await settled();
    expect(useWatchStore.getState().error).toContain("Não consegui ler o histórico");
    bus.changed();
    await settled();
    expect(load).toHaveBeenCalledTimes(2);
  });
});
