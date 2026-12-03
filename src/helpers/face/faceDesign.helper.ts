export const SCREEN = { w: 410, h: 502 } as const;
export const PREVIEW = { w: 244, h: 298 } as const;

export type WidgetKind = "hour" | "minute" | "month" | "day" | "weekday" | "text" | "image" | "shape";

export const LIVE_KINDS: WidgetKind[] = ["hour", "minute", "month", "day", "weekday"];

export type Widget = {
  id: string;
  kind: WidgetKind;
  x: number;
  y: number;
  font: string;
  size: number;
  bold: boolean;
  color: string;
  text: string;
  w: number;
  h: number;
  shape: "rect" | "ellipse";
  radius: number;
  imageId: string;
};

export const KIND_LABEL: Record<WidgetKind, string> = {
  hour: "Hora",
  minute: "Minuto",
  month: "Mês",
  day: "Dia",
  weekday: "Dia da semana",
  text: "Texto",
  image: "Imagem",
  shape: "Forma",
};

export const WEEKDAYS = ["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"];

export const FONTS = [
  "Helvetica Neue",
  "Arial Black",
  "Avenir Next",
  "Futura",
  "Georgia",
  "Menlo",
  "Courier New",
  "Impact",
  "Chalkboard SE",
  "Trebuchet MS",
];

const SAMPLE: Record<"hour" | "minute" | "month" | "day" | "weekday", string> = { hour: "09", minute: "28", month: "8", day: "16", weekday: "5" };

let counter = 0;

export type ImageIn = { w: number; h: number; rgba: string; truecolor?: boolean };
export type Rendered = { key: string; cell: { w: number; h: number }; glyphs: ImageIn[]; truecolor?: boolean };
export type SpecItem = { kind: "image" | "hour" | "minute" | "month" | "day" | "weekday"; x: number; y: number; index: number };
export type Spec = {
  id: string;
  name: string;
  background: ImageIn;
  preview: ImageIn;
  images: ImageIn[];
  fonts: ImageIn[][];
  items: SpecItem[];
};

export type Drawing = { x: number; y: number; image: ImageIn };

export class FaceDesignHelper {
  /**
   * Os caracteres que viram um glifo cada um: dígitos de 0 a 9, os 7 dias ou o texto fixo.
   */
  glyphChars(w: Pick<Widget, "kind" | "text">): string[] {
    if (w.kind === "weekday") return WEEKDAYS;
    if (w.kind !== "hour" && w.kind !== "minute" && w.kind !== "month" && w.kind !== "day") return [w.text || " "];
    return "0123456789".split("");
  }

  /**
   * O que a pré-visualização mostra: índices dos glifos a desenhar, da esquerda para a direita.
   */
  sampleGlyphs(w: Pick<Widget, "kind" | "text">): number[] {
    if (!LIVE_KINDS.includes(w.kind)) return [0];
    return SAMPLE[w.kind as keyof typeof SAMPLE].split("").map(Number);
  }

  /**
   * Quantos glifos largos o elemento ocupa no máximo (hora e minuto sempre têm 2 dígitos).
   */
  maxGlyphs(kind: WidgetKind): number {
    return kind === "hour" || kind === "minute" || kind === "month" || kind === "day" ? 2 : 1;
  }

  /**
   * Elementos com o mesmo estilo compartilham a mesma fonte no arquivo.
   */
  fontKey(w: Widget): string {
    if (w.kind === "image") return ["i", w.imageId, w.w, w.h].join("|");
    if (w.kind === "shape") return ["s", w.shape, w.w, w.h, w.radius, w.color].join("|");
    return [w.kind === "weekday" ? "w" : w.kind === "text" ? `t:${w.text}` : "d", w.font, w.size, w.bold, w.color].join("|");
  }

  /**
   * Um elemento novo, com os valores iniciais.
   */
  newWidget(kind: WidgetKind, patch: Partial<Widget> = {}): Widget {
    return { id: `w${++counter}`, kind, x: 40, y: 80, font: "Helvetica Neue", size: 96, bold: true, color: "#ffffff", text: kind === "text" ? "Texto" : "", w: 120, h: 120, shape: "rect", radius: 0, imageId: "", ...patch };
  }

  /**
   * Os elementos com que o editor começa.
   */
  defaultWidgets(): Widget[] {
    return [
      this.newWidget("hour", { x: 41, y: 90 }),
      this.newWidget("minute", { x: 41, y: 230 }),
      this.newWidget("weekday", { x: 41, y: 380, size: 36, bold: false }),
    ];
  }

  /**
   * Id de 12 dígitos novo a cada envio: o relógio recusa um id que já está instalado.
   */
  newFaceId(now: number): string {
    return `99${String(Math.floor(now / 1000) % 1e10).padStart(10, "0")}`;
  }

  /**
   * Prende o valor entre o mínimo e o máximo.
   */
  clamp(v: number, min: number, max: number) {
    return Math.min(max, Math.max(min, v));
  }

  /**
   * Junta os elementos e seus glifos num pedido: texto fixo vira imagem, o resto vira fonte (sem repetir).
   */
  assemble(widgets: Widget[], rendered: Rendered[], drawing?: Drawing | null): Pick<Spec, "images" | "fonts" | "items"> {
    const images: ImageIn[] = [];
    const fonts: ImageIn[][] = [];
    const fontOf = new Map<string, number>();
    // o desenho livre fica logo acima do fundo, sob os elementos
    const items: SpecItem[] = drawing ? [{ kind: "image", x: drawing.x, y: drawing.y, index: images.push(drawing.image) - 1 }] : [];
    items.push(...widgets.map((w, i): SpecItem => {
      const r = rendered[i];
      const x = this.clamp(Math.round(w.x), 0, SCREEN.w - 1);
      const y = this.clamp(Math.round(w.y), 0, SCREEN.h - 1);
      if (!LIVE_KINDS.includes(w.kind)) {
        images.push(r.truecolor ? { ...r.glyphs[0], truecolor: true } : r.glyphs[0]);
        return { kind: "image", x, y, index: images.length - 1 };
      }
      let index = fontOf.get(r.key);
      if (index === undefined) {
        index = fonts.push(r.glyphs) - 1;
        fontOf.set(r.key, index);
      }
      return { kind: w.kind as SpecItem["kind"], x, y, index };
    }));
    return { images, fonts, items };
  }

  /**
   * O que muda num elemento quando o canto inferior direito é arrastado até `p`.
   */
  resizePatch(w: Widget, box: { x: number; y: number; w: number; h: number }, p: { x: number; y: number }): Partial<Widget> {
    if (w.kind === "image") {
      const width = this.clamp(Math.round(p.x - box.x), 8, SCREEN.w);
      return { w: width, h: this.clamp(Math.round((width * w.h) / Math.max(1, w.w)), 8, SCREEN.h) };
    }
    if (w.kind === "shape") return { w: this.clamp(Math.round(p.x - box.x), 8, SCREEN.w), h: this.clamp(Math.round(p.y - box.y), 8, SCREEN.h) };
    return { size: this.clamp(Math.round((w.size * (p.y - box.y)) / Math.max(1, box.h)), 12, 220) };
  }
}

export const faceDesignHelper = new FaceDesignHelper();
