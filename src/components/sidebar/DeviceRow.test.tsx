import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DeviceRow } from "./DeviceRow";

const row = (name: string) =>
  renderToStaticMarkup(<DeviceRow device={{ address: "AA:BB:CC:00:12:34", name }} current={false} online={false} onOpen={() => {}} onAlarms={() => {}} onFaces={() => {}} />);
const facesButton = (html: string) => html.match(/<button[^>]*aria-label="Mostradores"[^>]*>/)![0];

describe("botão de mostradores na lista de relógios", () => {
  it("fica ativo no Redmi Watch 5 Lite", () => {
    expect(facesButton(row("Redmi Watch 5 Lite 1234"))).not.toContain("aria-disabled=\"true\"");
  });

  it("fica desabilitado nos outros modelos e o balão diz por quê", () => {
    const button = facesButton(row("Xiaomi Watch S3 1234"));
    expect(button).toContain("aria-disabled=\"true\"");
    expect(button).toContain("Mostradores ainda sem suporte para este modelo");
  });
});
