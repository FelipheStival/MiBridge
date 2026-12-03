import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Icon, ICONS, type IconName } from "./Icon";

describe("ícones", () => {
  it("todo nome desenha um ícone do Lucide, no tamanho pedido e escondido do leitor de tela", () => {
    for (const name of Object.keys(ICONS) as IconName[]) {
      const html = renderToStaticMarkup(<Icon name={name} size={15} />);
      expect(html, name).toContain('class="lucide');
      expect(html, name).toContain('width="15"');
      expect(html, name).toContain('stroke-width="1.7"');
      expect(html, name).toContain('aria-hidden="true"');
    }
  });
});
