import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { SavedFaceGrid } from "./SavedFaceGrid";
import { WatchFaceList } from "./WatchFaceList";

const watch = vi.hoisted(() => ({ ready: true }));
vi.mock("../../../hooks/face/useSavedFaces", () => ({ useSavedFaces: () => ({ faces: [], error: null, canSend: false }) }));
vi.mock("../../../hooks/face/useWatchFaces", () => ({ useWatchFaces: () => ({ faces: [], ready: watch.ready, busy: null, error: null }) }));

describe("mostradores sem nada para listar", () => {
  it("nenhum desenhado: ícone, título e o botão de criar", () => {
    const html = renderToStaticMarkup(<SavedFaceGrid onCreate={() => {}} revision={0} />);
    expect(html).toContain("empty-state-icon");
    expect(html).toContain("Nenhum mostrador ainda");
    expect(html).toContain("Criar novo mostrador");
  });

  it("lista vazia não deixa uma grade vazia embaixo do aviso, que criaria uma barra de rolagem", () => {
    expect(renderToStaticMarkup(<WatchFaceList />)).not.toContain("face-grid");
  });

  it("relógio sem mostradores ou desconectado usa o mesmo padrão", () => {
    expect(renderToStaticMarkup(<WatchFaceList />)).toContain("empty-state-icon");
    watch.ready = false;
    expect(renderToStaticMarkup(<WatchFaceList />)).toContain("Aguardando o relógio");
  });
});
