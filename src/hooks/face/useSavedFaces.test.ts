import { beforeEach, describe, expect, it, vi } from "vitest";
import { repositories } from "../../database/repositories";
import { watchService } from "../../services/watch/watch.service";
import { useWatchStore } from "../../stores/watch/watchStore";
import { removeFace, sendFace } from "./useSavedFaces";

vi.mock("../../database/repositories", () => ({ repositories: { faces: { faceBin: vi.fn(), deleteFace: vi.fn() } } }));
vi.mock("../../services/watch/watch.service", () => ({ watchService: { installWatchface: vi.fn() } }));

const face = { id: "990000000001", name: "Teste", createdAt: 1, preview: "" };
const upload = () => useWatchStore.getState().upload;

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(repositories.faces.faceBin).mockResolvedValue([1, 2]);
  useWatchStore.setState({ upload: null });
});

describe("enviar um mostrador desenhado", () => {
  it("manda o arquivo do banco e deixa o envio em andamento", async () => {
    expect(await sendFace(face)).toBeNull();
    expect(watchService.installWatchface).toHaveBeenCalledWith([1, 2]);
    expect(upload()).toMatchObject({ state: "sending", percent: 0, id: face.id });
  });

  it("recusa do módulo: devolve o motivo e libera o botão", async () => {
    vi.mocked(watchService.installWatchface).mockRejectedValue("O relógio não está conectado.");
    expect(await sendFace(face)).toBe("O relógio não está conectado.");
    expect(upload()).toBeNull();
  });

  it("arquivo que não está no banco: nada vai ao relógio", async () => {
    vi.mocked(repositories.faces.faceBin).mockRejectedValue("Mostrador não encontrado.");
    expect(await sendFace(face)).toContain("não encontrado");
    expect(watchService.installWatchface).not.toHaveBeenCalled();
    expect(upload()).toBeNull();
  });
});

describe("excluir um mostrador desenhado", () => {
  it("devolve o motivo quando o banco falha", async () => {
    expect(await removeFace(face.id)).toBeNull();
    vi.mocked(repositories.faces.deleteFace).mockRejectedValue("disco cheio");
    expect(await removeFace(face.id)).toBe("disco cheio");
  });
});
