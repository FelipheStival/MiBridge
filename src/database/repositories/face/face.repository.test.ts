import { beforeEach, describe, expect, it, vi } from "vitest";
import { migrate } from "../../drizzle/migrate/migrate";
import { reset } from "../../testing/sqlite";
import { repositories } from "..";

vi.mock("../../../services/database/database.service", () => import("../../testing/sqlite"));

const face = (id: string, name: string) => ({ id, name, bin: [1, 2, 3], previewPng: btoa("\x89PNG") });

beforeEach(async () => {
  reset();
  await migrate();
});

describe("mostradores no banco", () => {
  it("guarda e lista o mais novo primeiro, com a miniatura pronta para a tela", async () => {
    await repositories.faces.saveFace(face("990000000001", "Primeiro"), 100);
    await repositories.faces.saveFace(face("990000000002", "Segundo"), 200);
    expect(await repositories.faces.listFaces()).toEqual([
      { id: "990000000002", name: "Segundo", createdAt: 200, preview: `data:image/png;base64,${btoa("\x89PNG")}` },
      { id: "990000000001", name: "Primeiro", createdAt: 100, preview: `data:image/png;base64,${btoa("\x89PNG")}` },
    ]);
    expect(await repositories.faces.faceBin("990000000001")).toEqual([1, 2, 3]);
  });

  it("salvar de novo o mesmo id atualiza e mantém a data de criação", async () => {
    await repositories.faces.saveFace(face("990000000001", "Antes"), 100);
    await repositories.faces.saveFace({ ...face("990000000001", "Depois"), bin: [9] }, 999);
    expect((await repositories.faces.listFaces()).map((f) => [f.name, f.createdAt])).toEqual([["Depois", 100]]);
    expect(await repositories.faces.faceBin("990000000001")).toEqual([9]);
  });

  it("excluir tira da lista, e enviar o que não existe é um erro", async () => {
    await repositories.faces.saveFace(face("990000000001", "Meu"), 100);
    await repositories.faces.deleteFace("990000000001");
    expect(await repositories.faces.listFaces()).toEqual([]);
    await expect(repositories.faces.faceBin("990000000001")).rejects.toThrow("não está mais salvo");
  });

  it("importar das pastas não passa por cima do que já está no banco, e confere o resultado", async () => {
    await repositories.faces.saveFace(face("990000000001", "No banco"), 100);
    await repositories.faces.importFaces([
      { id: "990000000001", name: "Da pasta", createdAt: 5, bin: [7], preview: [1] },
      { id: "990000000002", name: "Outro", createdAt: 6, bin: [8], preview: [2] },
    ]);
    expect((await repositories.faces.listFaces()).map((f) => f.name)).toEqual(["No banco", "Outro"]);
  });
});
