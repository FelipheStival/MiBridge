import { faceDesignHelper, PREVIEW, SCREEN, type Drawing, type ImageIn, type Rendered, type Widget } from "./faceDesign.helper";

export type Glyphs = { key: string; cell: { w: number; h: number }; canvases: HTMLCanvasElement[]; truecolor?: boolean };
export type Bitmaps = Map<string, ImageBitmap>;
export type Background = { color: string; image: ImageBitmap | null };

export class FaceRenderHelper {
  /**
   * Um canvas do tamanho pedido.
   */
  private newCanvas(w: number, h: number) {
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    return c;
  }

  /**
   * A fonte do elemento, no formato do canvas.
   */
  private fontOf(w: Pick<Widget, "bold" | "size" | "font">) {
    return `${w.bold ? 700 : 400} ${w.size}px "${w.font}", sans-serif`;
  }

  /**
   * Os glifos de um elemento, reaproveitando os já desenhados com o mesmo estilo.
   */
  cachedGlyphs(w: Widget, cache: Map<string, Glyphs>, bitmaps: Bitmaps): Glyphs {
    const key = faceDesignHelper.fontKey(w);
    let g = cache.get(key);
    if (!g) {
      g = this.renderGlyphs(w, bitmaps);
      cache.set(key, g);
    }
    return g;
  }

  /**
   * Desenha os glifos de um elemento.
   */
  renderGlyphs(w: Widget, bitmaps: Bitmaps): Glyphs {
    if (w.kind === "shape" || w.kind === "image") return this.renderBox(w, bitmaps);
    const probe = this.newCanvas(1, 1).getContext("2d")!;
    probe.font = this.fontOf(w);
    const chars = faceDesignHelper.glyphChars(w);
    const width = Math.min(SCREEN.w, Math.max(2, Math.ceil(Math.max(...chars.map((c) => probe.measureText(c).width))) + 2));
    const height = Math.min(SCREEN.h, Math.ceil(w.size * 1.2));
    const canvases = chars.map((ch) => {
      const c = this.newCanvas(width, height);
      const ctx = c.getContext("2d")!;
      ctx.font = this.fontOf(w);
      ctx.fillStyle = w.color;
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(ch, width / 2, height / 2);
      return c;
    });
    return { key: faceDesignHelper.fontKey(w), cell: { w: width, h: height }, canvases };
  }

  /**
   * Forma ou imagem: uma única "figura" do tamanho do elemento.
   */
  private renderBox(w: Widget, bitmaps: Bitmaps): Glyphs {
    const width = this.clampSize(w.w, SCREEN.w);
    const height = this.clampSize(w.h, SCREEN.h);
    const c = this.newCanvas(width, height);
    const ctx = c.getContext("2d")!;
    if (w.kind === "image") {
      const bitmap = bitmaps.get(w.imageId);
      if (bitmap) ctx.drawImage(bitmap, 0, 0, width, height);
    } else {
      ctx.fillStyle = w.color;
      ctx.beginPath();
      if (w.shape === "ellipse") ctx.ellipse(width / 2, height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
      else ctx.roundRect(0, 0, width, height, Math.min(w.radius, width / 2, height / 2));
      ctx.fill();
    }
    return { key: faceDesignHelper.fontKey(w), cell: { w: width, h: height }, canvases: [c], truecolor: w.kind === "image" };
  }

  /**
   * O tamanho preso entre 2 e o máximo.
   */
  private clampSize(v: number, max: number) {
    return Math.min(max, Math.max(2, Math.round(v)));
  }

  /**
   * O retângulo que o elemento ocupa na tela (para arrastar).
   */
  widgetBounds(w: Widget, g: Glyphs) {
    return { x: w.x, y: w.y, w: g.cell.w * faceDesignHelper.maxGlyphs(w.kind), h: g.cell.h };
  }

  /**
   * Pinta o fundo: a cor e, por cima, a imagem.
   */
  drawBackground(ctx: CanvasRenderingContext2D, bg: Background) {
    ctx.fillStyle = bg.color;
    ctx.fillRect(0, 0, SCREEN.w, SCREEN.h);
    if (!bg.image) return;
    // cobre a tela inteira, centralizando e cortando o excesso
    const scale = Math.max(SCREEN.w / bg.image.width, SCREEN.h / bg.image.height);
    const w = bg.image.width * scale;
    const h = bg.image.height * scale;
    ctx.drawImage(bg.image, (SCREEN.w - w) / 2, (SCREEN.h - h) / 2, w, h);
  }

  /**
   * Desenha os elementos com os valores de exemplo.
   */
  drawWidgets(ctx: CanvasRenderingContext2D, widgets: Widget[], glyphs: Glyphs[]) {
    widgets.forEach((w, i) => {
      const g = glyphs[i];
      faceDesignHelper.sampleGlyphs(w).forEach((n, k) => ctx.drawImage(g.canvases[n], w.x + k * g.cell.w, w.y));
    });
  }

  /**
   * Os bytes em base64.
   */
  private toBase64(bytes: Uint8ClampedArray) {
    let s = "";
    for (let i = 0; i < bytes.length; i += 0x2000) s += String.fromCharCode(...bytes.subarray(i, i + 0x2000));
    return btoa(s);
  }

  /**
   * O canvas como imagem para o Rust.
   */
  toImage(c: HTMLCanvasElement): ImageIn {
    const data = c.getContext("2d")!.getImageData(0, 0, c.width, c.height).data;
    return { w: c.width, h: c.height, rgba: this.toBase64(data) };
  }

  /**
   * Os glifos como imagens para o Rust.
   */
  toRendered(g: Glyphs): Rendered {
    return { key: g.key, cell: g.cell, glyphs: g.canvases.map((canvas) => this.toImage(canvas)), truecolor: g.truecolor };
  }

  /**
   * Uma camada de desenho livre do tamanho da tela.
   */
  newLayer() {
    return this.newCanvas(SCREEN.w, SCREEN.h);
  }

  /**
   * O menor retângulo que contém tudo o que foi desenhado, ou `null` se a camada está vazia.
   */
  drawingBounds(layer: HTMLCanvasElement) {
    const { data, width, height } = layer.getContext("2d")!.getImageData(0, 0, layer.width, layer.height);
    let [x0, y0, x1, y1] = [width, height, -1, -1];
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++)
        if (data[(y * width + x) * 4 + 3] > 0) {
          x0 = Math.min(x0, x);
          x1 = Math.max(x1, x);
          y0 = Math.min(y0, y);
          y1 = Math.max(y1, y);
        }
    return x1 < 0 ? null : { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 };
  }

  /**
   * A camada recortada na área desenhada, pronta para o pedido.
   */
  exportDrawing(layer: HTMLCanvasElement): Drawing | null {
    const box = this.drawingBounds(layer);
    if (!box) return null;
    const crop = this.newCanvas(box.w, box.h);
    crop.getContext("2d")!.drawImage(layer, box.x, box.y, box.w, box.h, 0, 0, box.w, box.h);
    return { x: box.x, y: box.y, image: this.toImage(crop) };
  }

  /**
   * O fundo sozinho e a miniatura com tudo desenhado, como o relógio pede.
   */
  exportImages(bg: Background, widgets: Widget[], glyphs: Glyphs[], layer: HTMLCanvasElement) {
    const back = this.newCanvas(SCREEN.w, SCREEN.h);
    this.drawBackground(back.getContext("2d")!, bg);
    const full = this.newCanvas(SCREEN.w, SCREEN.h);
    const fctx = full.getContext("2d")!;
    fctx.drawImage(back, 0, 0);
    fctx.drawImage(layer, 0, 0);
    this.drawWidgets(fctx, widgets, glyphs);
    const small = this.newCanvas(PREVIEW.w, PREVIEW.h);
    small.getContext("2d")!.drawImage(full, 0, 0, PREVIEW.w, PREVIEW.h);
    // a miniatura também vai como PNG, para a lista de mostradores mostrá-la
    return { background: this.toImage(back), preview: this.toImage(small), previewPng: small.toDataURL("image/png").split(",")[1] };
  }
}

export const faceRenderHelper = new FaceRenderHelper();
