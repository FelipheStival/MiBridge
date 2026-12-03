import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { FaceTitle } from "./FaceTitle";

describe("título do editor de mostradores", () => {
  const html = renderToStaticMarkup(<FaceTitle model="Redmi Watch 5 Lite · 410 × 502" name="Meu mostrador" onName={() => {}} />);

  it("mostra o modelo e, ao lado, o nome com o ícone de editar", () => {
    expect(html.indexOf("Redmi Watch 5 Lite")).toBeLessThan(html.indexOf("Meu mostrador"));
    expect(html.indexOf("Meu mostrador")).toBeLessThan(html.indexOf("<svg"));
  });

  it("o ícone faz parte do rótulo do campo: clicar nele edita o nome", () => {
    expect(html).toMatch(/<label[^>]*title="Clique para renomear[^>]*>.*<input[^>]*value="Meu mostrador"[^>]*>.*<svg.*<\/label>/);
  });
});
