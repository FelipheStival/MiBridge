import { describe, expect, it } from "vitest";
import { faceDesignHelper, type Rendered } from "./faceDesign.helper";

const glyph = (tag: string) => ({ w: 1, h: 1, rgba: tag });
const rendered = (key: string, n: number): Rendered => ({ key, cell: { w: 1, h: 1 }, glyphs: Array.from({ length: n }, (_, i) => glyph(`${key}${i}`)) });

describe("glyphChars", () => {
  it("usa dígitos, os 7 dias ou o texto fixo", () => {
    expect(faceDesignHelper.glyphChars({ kind: "hour", text: "" })).toHaveLength(10);
    expect(faceDesignHelper.glyphChars({ kind: "weekday", text: "" })).toHaveLength(7);
    expect(faceDesignHelper.glyphChars({ kind: "text", text: "/" })).toEqual(["/"]);
    expect(faceDesignHelper.glyphChars({ kind: "text", text: "" })).toEqual([" "]);
  });
});

describe("sampleGlyphs", () => {
  it("mostra 09:28 sexta 8/16", () => {
    expect(faceDesignHelper.sampleGlyphs({ kind: "hour", text: "" })).toEqual([0, 9]);
    expect(faceDesignHelper.sampleGlyphs({ kind: "minute", text: "" })).toEqual([2, 8]);
    expect(faceDesignHelper.sampleGlyphs({ kind: "weekday", text: "" })).toEqual([5]);
    expect(faceDesignHelper.sampleGlyphs({ kind: "month", text: "" })).toEqual([8]);
    expect(faceDesignHelper.sampleGlyphs({ kind: "text", text: "x" })).toEqual([0]);
  });
});

describe("newFaceId", () => {
  it("tem 12 dígitos e muda com o tempo", () => {
    const a = faceDesignHelper.newFaceId(1_800_000_000_000);
    expect(a).toMatch(/^99\d{10}$/);
    expect(faceDesignHelper.newFaceId(1_800_000_001_000)).not.toBe(a);
    expect(faceDesignHelper.newFaceId(5000)).toMatch(/^99\d{10}$/);
  });
});

describe("fontKey", () => {
  it("é igual para o mesmo estilo e diferente quando algo muda", () => {
    const a = faceDesignHelper.newWidget("hour");
    expect(faceDesignHelper.fontKey(a)).toBe(faceDesignHelper.fontKey(faceDesignHelper.newWidget("minute")));
    expect(faceDesignHelper.fontKey(a)).not.toBe(faceDesignHelper.fontKey(faceDesignHelper.newWidget("minute", { color: "#ff0000" })));
    expect(faceDesignHelper.fontKey(a)).not.toBe(faceDesignHelper.fontKey(faceDesignHelper.newWidget("weekday")));
  });
});

describe("assemble", () => {
  it("compartilha a fonte de hora e minuto e transforma texto fixo em imagem", () => {
    const hour = faceDesignHelper.newWidget("hour", { x: 41, y: 82 });
    const minute = faceDesignHelper.newWidget("minute", { x: 41, y: 268 });
    const slash = faceDesignHelper.newWidget("text", { x: 100, y: 10, text: "/" });
    const week = faceDesignHelper.newWidget("weekday", { size: 30 });
    const widgets = [hour, minute, slash, week];
    const out = faceDesignHelper.assemble(widgets, [rendered("d", 10), rendered("d", 10), rendered("t", 1), rendered("w", 7)]);
    expect(out.fonts).toHaveLength(2);
    expect(out.images).toHaveLength(1);
    expect(out.items).toEqual([
      { kind: "hour", x: 41, y: 82, index: 0 },
      { kind: "minute", x: 41, y: 268, index: 0 },
      { kind: "image", x: 100, y: 10, index: 0 },
      { kind: "weekday", x: 40, y: 80, index: 1 },
    ]);
  });

  it("mantém a posição dentro da tela", () => {
    const w = faceDesignHelper.newWidget("hour", { x: -5, y: 9999 });
    expect(faceDesignHelper.assemble([w], [rendered("d", 10)]).items[0]).toMatchObject({ x: 0, y: 501 });
  });
});

describe("assemble com desenho livre", () => {
  it("põe o desenho como a primeira imagem, antes dos elementos", () => {
    const hour = faceDesignHelper.newWidget("hour", { x: 41, y: 82 });
    const drawing = { x: 10, y: 20, image: { w: 5, h: 5, rgba: "d" } };
    const out = faceDesignHelper.assemble([hour], [rendered("d", 10)], drawing);
    expect(out.images).toEqual([drawing.image]);
    expect(out.items).toEqual([
      { kind: "image", x: 10, y: 20, index: 0 },
      { kind: "hour", x: 41, y: 82, index: 0 },
    ]);
  });

  it("sem desenho, nada muda", () => {
    expect(faceDesignHelper.assemble([], [], null)).toEqual({ images: [], fonts: [], items: [] });
  });
});

describe("imagens e formas", () => {
  it("vão como imagem fixa; a foto leva o aviso de cor plena", () => {
    const shape = faceDesignHelper.newWidget("shape", { x: 5, y: 6, w: 50, h: 40 });
    const photo = faceDesignHelper.newWidget("image", { x: 7, y: 8, imageId: "a" });
    const out = faceDesignHelper.assemble([shape, photo], [rendered("s", 1), { ...rendered("i", 1), truecolor: true }]);
    expect(out.fonts).toHaveLength(0);
    expect(out.images).toHaveLength(2);
    expect(out.images[0].truecolor).toBeUndefined();
    expect(out.images[1].truecolor).toBe(true);
    expect(out.items).toEqual([
      { kind: "image", x: 5, y: 6, index: 0 },
      { kind: "image", x: 7, y: 8, index: 1 },
    ]);
  });

  it("o estilo da forma e a imagem entram na chave de cache", () => {
    expect(faceDesignHelper.fontKey(faceDesignHelper.newWidget("shape"))).not.toBe(faceDesignHelper.fontKey(faceDesignHelper.newWidget("shape", { color: "#ff0000" })));
    expect(faceDesignHelper.fontKey(faceDesignHelper.newWidget("image", { imageId: "a" }))).not.toBe(faceDesignHelper.fontKey(faceDesignHelper.newWidget("image", { imageId: "b" })));
  });

  it("não têm glifos de dado do relógio", () => {
    expect(faceDesignHelper.sampleGlyphs({ kind: "shape", text: "" })).toEqual([0]);
    expect(faceDesignHelper.sampleGlyphs({ kind: "image", text: "" })).toEqual([0]);
  });
});

describe("defaultWidgets e clamp", () => {
  it("traz hora, minuto e dia da semana", () => {
    expect(faceDesignHelper.defaultWidgets().map((w) => w.kind)).toEqual(["hour", "minute", "weekday"]);
    expect(faceDesignHelper.clamp(5, 0, 3)).toBe(3);
    expect(faceDesignHelper.clamp(-1, 0, 3)).toBe(0);
  });
});

describe("resizePatch", () => {
  const box = { x: 10, y: 20, w: 100, h: 60 };
  it("a imagem mantém a proporção", () => {
    const img = faceDesignHelper.newWidget("image", { w: 100, h: 50 });
    expect(faceDesignHelper.resizePatch(img, box, { x: 210, y: 999 })).toEqual({ w: 200, h: 100 });
  });
  it("a forma segue o ponteiro nos dois eixos", () => {
    expect(faceDesignHelper.resizePatch(faceDesignHelper.newWidget("shape"), box, { x: 60, y: 90 })).toEqual({ w: 50, h: 70 });
  });
  it("o texto muda de tamanho pela altura, dentro dos limites", () => {
    const text = faceDesignHelper.newWidget("hour", { size: 60 });
    expect(faceDesignHelper.resizePatch(text, box, { x: 0, y: 20 + 120 })).toEqual({ size: 120 });
    expect(faceDesignHelper.resizePatch(text, box, { x: 0, y: 21 })).toEqual({ size: 12 });
  });
});
