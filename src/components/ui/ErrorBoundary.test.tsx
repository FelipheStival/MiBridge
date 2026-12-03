// @vitest-environment jsdom
import { act, useEffect } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../../App";

const app = vi.hoisted(() => ({ broken: { screen: false, sidebar: false }, started: 0, stopped: 0 }));

vi.mock("../../hooks/database/useDatabase", () => ({
  useDatabase: () => useEffect(() => (app.started++, () => void app.stopped++), []),
}));
vi.mock("../../hooks/database/useBackgroundProbe", () => ({ useBackgroundProbe: () => {} }));
vi.mock("../../hooks/watch/useWatch", () => ({ useWatchEvents: () => {} }));
vi.mock("../../hooks/database/useHistory", () => ({ useHistory: () => {} }));
vi.mock("../../hooks/watch/useSavedWatch", () => ({ useSavedWatchSync: () => {} }));
vi.mock("../../hooks/alarm/useAlarms", () => ({ useAlarms: () => {} }));
vi.mock("../../hooks/alarm/useAlarmEngine", () => ({ useAlarmEngine: () => {} }));
vi.mock("../watch3d/PulseWaves", () => ({ PulseWaves: () => null }));
vi.mock("../home/HomeScreen", () => ({
  HomeScreen: () => {
    if (app.broken.screen) throw new Error("tela quebrada");
    return <p>início</p>;
  },
}));
vi.mock("../sidebar/Sidebar", () => ({
  Sidebar: () => {
    if (app.broken.sidebar) throw new Error("barra quebrada");
    return <aside>barra</aside>;
  },
}));

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.spyOn(console, "error").mockImplementation(() => {});
  app.broken = { screen: false, sidebar: false };
  app.started = app.stopped = 0;
  host = document.body.appendChild(document.createElement("div"));
  root = createRoot(host, { onCaughtError: () => {} });
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.restoreAllMocks();
});

const show = () => act(() => root.render(<App />));
const retry = () => act(() => void [...host.querySelectorAll("button")].find((b) => b.textContent === "Tentar de novo")!.click());

describe("um erro ao desenhar", () => {
  it("numa tela não para o recebimento dos arquivos, avisa e deixa tentar de novo", () => {
    app.broken.screen = true;
    show();
    expect(host.textContent).toContain("Algo deu errado");
    expect(host.textContent).toContain("barra");
    expect([app.started, app.stopped]).toEqual([1, 0]);

    app.broken.screen = false;
    retry();
    expect(host.textContent).toContain("início");
    expect([app.started, app.stopped]).toEqual([1, 0]);
  });

  it("na barra lateral não derruba a tela nem o recebimento", () => {
    app.broken.sidebar = true;
    show();
    expect(host.textContent).toContain("Algo deu errado");
    expect(host.textContent).toContain("início");
    expect([app.started, app.stopped]).toEqual([1, 0]);
  });
});
