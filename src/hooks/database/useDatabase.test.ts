import { beforeEach, describe, expect, it, vi } from "vitest";
import { db } from "../../database/drizzle/connection/connection";
import { activityFiles } from "../../database/drizzle/schemas";
import { databaseQueue } from "../../database/queue";
import { databaseService, reset } from "../../database/testing/sqlite";
import { exportService } from "../../services/export/export.service";
import { historyService } from "../../services/history/history.service";
import { watchService } from "../../services/watch/watch.service";
import { initialWatchData, useWatchStore } from "../../stores/watch/watchStore";
import type { ActivityFile } from "../../types/export";
import { startDatabase } from "./useDatabase";

const bus = vi.hoisted(() => ({ file: (_: unknown) => {}, stopped: 0 }));

vi.mock("../../services/database/database.service", () => import("../../database/testing/sqlite"));
vi.mock("../../services/export/export.service", () => ({
  exportService: { exportActivityFiles: vi.fn(), archiveActivityFiles: vi.fn(), exportSavedFaces: vi.fn() },
}));
vi.mock("../../services/faces/faces.service", () => ({ facesService: { archiveSavedFaces: vi.fn() } }));
vi.mock("../../services/history/history.service", () => ({ historyService: { announceHistory: vi.fn() } }));
vi.mock("../../services/watch/watch.service", () => ({
  watchService: {
    getSavedWatch: vi.fn(),
    rememberHistory: vi.fn(),
    confirmFile: vi.fn(),
    onActivityFile: vi.fn(async (handler: (file: unknown) => void) => {
      bus.file = handler;
      return () => void bus.stopped++;
    }),
  },
}));

const watch = { address: "AA:BB:CC:00:12:34", name: "Relógio de teste" };
const file = (id: number, patch: Partial<ActivityFile> = {}): ActivityFile => ({
  fileId: [id, 0, 0, 0, 0, 0, 0],
  recordedAt: 1_796_150_000,
  receivedAt: 1_796_150_060,
  content: [id],
  ready: true,
  data: { kind: "unknown" },
  ...patch,
});

const saved = async () => (await db.select().from(activityFiles)).map((f) => f.content[0]).sort();
// a fila do banco é uma só: quando esta tarefa roda, as anteriores terminaram
const settled = () => databaseQueue(async () => {});
const error = () => useWatchStore.getState().error;

async function start() {
  const stop = startDatabase();
  await settled();
  vi.mocked(watchService.rememberHistory).mockClear();
  return stop;
}

const receive = async (f: ActivityFile) => {
  bus.file(f);
  await settled();
};

beforeEach(() => {
  vi.restoreAllMocks();
  vi.clearAllMocks();
  reset();
  bus.stopped = 0;
  useWatchStore.setState({ ...initialWatchData, error: null });
  vi.mocked(watchService.getSavedWatch).mockResolvedValue(watch);
  vi.mocked(watchService.confirmFile).mockResolvedValue(undefined);
  vi.mocked(watchService.rememberHistory).mockResolvedValue(undefined);
  vi.mocked(exportService.exportActivityFiles).mockResolvedValue([]);
  vi.mocked(exportService.exportSavedFaces).mockResolvedValue([]);
});

describe("receber um arquivo do relógio", () => {
  it("só confirma depois que o arquivo está no banco", async () => {
    await start();
    let inDatabaseWhenConfirming: number[] = [];
    vi.mocked(watchService.confirmFile).mockImplementation(async () => void (inDatabaseWhenConfirming = await saved()));
    await receive(file(1));
    expect(inDatabaseWhenConfirming).toEqual([1]);
    expect(watchService.confirmFile).toHaveBeenCalledExactlyOnceWith([1, 0, 0, 0, 0, 0, 0]);
    expect(watchService.rememberHistory).toHaveBeenCalled();
  });

  it("gravação que falha: não confirma, avisa e não conta ao módulo que tem o arquivo", async () => {
    await start();
    vi.spyOn(databaseService, "databaseBatch").mockRejectedValueOnce("disco cheio");
    await receive(file(1));
    expect(watchService.confirmFile).not.toHaveBeenCalled();
    expect(watchService.rememberHistory).not.toHaveBeenCalled();
    expect(error()).toContain("continua lá");
    expect(await saved()).toEqual([]);
  });

  it("uma falha não impede o arquivo seguinte", async () => {
    await start();
    vi.spyOn(databaseService, "databaseBatch").mockRejectedValueOnce("disco cheio");
    await receive(file(1));
    await receive(file(2));
    expect(await saved()).toEqual([2]);
    expect(watchService.confirmFile).toHaveBeenCalledExactlyOnceWith([2, 0, 0, 0, 0, 0, 0]);
  });

  it("sem relógio salvo, não grava nem confirma", async () => {
    await start();
    vi.mocked(watchService.getSavedWatch).mockResolvedValue(null as never);
    await receive(file(1));
    expect(watchService.confirmFile).not.toHaveBeenCalled();
    expect(error()).toContain("nenhum relógio cadastrado");
  });

  it("arquivo que o relógio não terminou é gravado, mas continua nele", async () => {
    await start();
    await receive(file(1, { ready: false }));
    expect(await saved()).toEqual([1]);
    expect(watchService.confirmFile).not.toHaveBeenCalled();
  });

  it("conexão que cai antes da confirmação: fica gravado, sem erro na tela, e o reenvio não duplica", async () => {
    await start();
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.mocked(watchService.confirmFile).mockRejectedValueOnce("O relógio não está conectado");
    await receive(file(1));
    expect(await saved()).toEqual([1]);
    expect(error()).toBeNull();
    expect(watchService.rememberHistory).toHaveBeenCalled();

    await receive(file(1));
    expect(await saved()).toEqual([1]);
    expect(watchService.confirmFile).toHaveBeenCalledTimes(2);
  });

  it("falhar ao avisar o módulo não desfaz nada nem vira erro", async () => {
    await start();
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.mocked(watchService.rememberHistory).mockRejectedValue("módulo parado");
    await receive(file(1));
    expect(watchService.confirmFile).toHaveBeenCalled();
    expect(error()).toBeNull();
  });
});

describe("abrir o banco", () => {
  it("o que chega enquanto o banco é preparado espera as tabelas", async () => {
    const stop = startDatabase();
    await Promise.resolve();
    await receive(file(1));
    expect(await saved()).toEqual([1]);
    stop();
  });

  it("importa a pasta antiga e só então a arquiva", async () => {
    vi.mocked(exportService.exportActivityFiles).mockResolvedValue([file(1)]);
    await start();
    expect(await saved()).toEqual([1]);
    expect(exportService.archiveActivityFiles).toHaveBeenCalledOnce();
    expect(historyService.announceHistory).toHaveBeenCalledOnce();
  });

  it("importação que falha não arquiva a pasta e avisa", async () => {
    vi.mocked(exportService.exportActivityFiles).mockResolvedValue([file(1)]);
    // as migrações passam; falha o lote do arquivo
    const batch = databaseService.databaseBatch;
    vi.spyOn(databaseService, "databaseBatch").mockImplementation(async (statements) => {
      if (statements.some((s) => s.sql.includes("insert into \"activity_files\""))) throw "disco cheio";
      return batch(statements);
    });
    await start();
    expect(exportService.archiveActivityFiles).not.toHaveBeenCalled();
    expect(error()).toContain("Não consegui preparar o banco");
  });

  it("limpar os logs não apaga nada do banco, e desmontar para de ouvir", async () => {
    const stop = await start();
    await receive(file(1, { recordedAt: 1 }));
    stop();
    await vi.waitFor(() => expect(bus.stopped).toBe(1));
    expect(await saved()).toEqual([1]);
  });
});
