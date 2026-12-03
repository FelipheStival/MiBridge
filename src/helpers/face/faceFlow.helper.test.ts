import { describe, expect, it } from "vitest";
import { faceFlowHelper, closedFaceFlow, type FaceFlowAction } from "./faceFlow.helper";

const run = (...actions: FaceFlowAction[]) => actions.reduce<typeof closedFaceFlow>((state, action) => faceFlowHelper.faceFlow(state, action), closedFaceFlow);

describe("fluxo dos mostradores", () => {
  it("mantém o modal aberto por baixo do editor, para ele não entrar de novo na volta", () => {
    expect(run("open", "create")).toMatchObject({ dialog: true, studio: true });
    expect(run("open", "create", "back")).toMatchObject({ dialog: true, studio: false });
    expect(run("open", "create", "saved")).toMatchObject({ dialog: true, studio: false });
  });

  it("voltar mantém a aba; salvar mostra a dos desenhados e pede a lista de novo", () => {
    expect(run("open", { tab: "watch" }, "create", "back")).toMatchObject({ tab: "watch", revision: 0 });
    expect(run("open", { tab: "watch" }, "create", "saved")).toMatchObject({ tab: "drawn", revision: 1 });
  });

  it("reabrir o modal começa na aba dos desenhados", () => {
    expect(run("open", { tab: "watch" }, "close", "open")).toMatchObject({ dialog: true, tab: "drawn" });
  });
});
