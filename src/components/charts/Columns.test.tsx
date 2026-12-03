// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Columns } from "./Columns";

describe("gráfico de colunas com muitos dias", () => {
  it("abre mostrando o fim, onde está o mais novo", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    // o jsdom não calcula layout: a largura do conteúdo é fingida
    Object.defineProperty(HTMLElement.prototype, "scrollWidth", { configurable: true, get: () => 5000 });
    const host = document.body.appendChild(document.createElement("div"));
    const root = createRoot(host);
    const items = Array.from({ length: 90 }, (_, i) => ({ key: i, label: `${i}`, value: i, text: `${i}` }));
    act(() => root.render(<Columns items={items} selected={89} onSelect={() => {}} />));
    expect(host.querySelector(".columns")!.scrollLeft).toBe(5000);
    act(() => root.unmount());
  });
});
