import { useEffect, useMemo, useRef } from "react";
import { faceDesignHelper, SCREEN, type Widget } from "../../helpers/face/faceDesign.helper";
import { faceRenderHelper, type Background, type Glyphs } from "../../helpers/face/faceRender.helper";
import type { Pen } from "../../hooks/face/useDrawingLayer";

type Point = { x: number; y: number };
const HANDLE = 16;

type Props = {
  widgets: Widget[];
  glyphs: Glyphs[];
  background: Background;
  layer: HTMLCanvasElement;
  layerVersion: number;
  selected: string | null;
  pen: Pen | null;
  onSelect: (id: string | null) => void;
  onChange: (id: string, patch: Partial<Widget>) => void;
  onStrokeStart: () => void;
  onStroke: (from: Point, to: Point, pen: Pen) => void;
  onStrokeEnd: () => void;
};

type Drag = { kind: "move"; id: string; dx: number; dy: number } | { kind: "resize"; id: string };

export function FaceCanvas(props: Props) {
  const { widgets, glyphs, background, layer, layerVersion, selected, pen } = props;
  const canvas = useRef<HTMLCanvasElement>(null);
  const drag = useRef<Drag | null>(null);
  const last = useRef<Point | null>(null);
  const frame = useRef(0);
  const pending = useRef<{ id: string; patch: Partial<Widget> } | null>(null);
  // as props mais recentes, para o quadro agendado desenhar o que há de mais novo
  const latest = useRef(props);
  latest.current = props;

  // O fundo (às vezes uma foto grande) é desenhado uma vez, não a cada quadro.
  const backdrop = useMemo(() => {
    const c = faceRenderHelper.newLayer();
    faceRenderHelper.drawBackground(c.getContext("2d")!, background);
    return c;
  }, [background]);
  const backdropRef = useRef(backdrop);
  backdropRef.current = backdrop;

  const boundsOf = (i: number) => faceRenderHelper.widgetBounds(latest.current.widgets[i], latest.current.glyphs[i]);

  const paint = () => {
    frame.current = 0;
    const move = pending.current;
    if (move) {
      pending.current = null;
      latest.current.onChange(move.id, move.patch);
    }
    const { widgets, glyphs, layer, selected, pen } = latest.current;
    const ctx = canvas.current?.getContext("2d");
    if (!ctx) return;
    ctx.drawImage(backdropRef.current, 0, 0);
    ctx.drawImage(layer, 0, 0);
    faceRenderHelper.drawWidgets(ctx, widgets, glyphs);
    const current = pen ? -1 : widgets.findIndex((w) => w.id === selected);
    if (current >= 0) {
      const b = boundsOf(current);
      ctx.strokeStyle = "#4da3ff";
      ctx.fillStyle = "#4da3ff";
      ctx.lineWidth = 2;
      ctx.setLineDash([6, 4]);
      ctx.strokeRect(b.x, b.y, b.w, b.h);
      ctx.setLineDash([]);
      ctx.fillRect(b.x + b.w - HANDLE / 2, b.y + b.h - HANDLE / 2, HANDLE, HANDLE);
    }
  };

  const schedule = () => {
    if (!frame.current) frame.current = requestAnimationFrame(paint);
  };

  useEffect(schedule, [widgets, glyphs, backdrop, layer, layerVersion, selected, pen]);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);

  const point = (e: React.PointerEvent): Point => {
    const r = canvas.current!.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * SCREEN.w, y: ((e.clientY - r.top) / r.height) * SCREEN.h };
  };

  const down = (e: React.PointerEvent) => {
    const p = point(e);
    canvas.current!.setPointerCapture(e.pointerId);
    if (pen) {
      props.onStrokeStart();
      last.current = p;
      props.onStroke(p, p, pen);
      schedule();
      return;
    }
    // a alça de redimensionar do elemento selecionado vem primeiro
    const sel = widgets.findIndex((w) => w.id === selected);
    if (sel >= 0) {
      const b = boundsOf(sel);
      if (Math.abs(p.x - (b.x + b.w)) <= HANDLE && Math.abs(p.y - (b.y + b.h)) <= HANDLE) {
        drag.current = { kind: "resize", id: widgets[sel].id };
        return;
      }
    }
    // o de cima (último da lista) tem prioridade
    for (let i = widgets.length - 1; i >= 0; i--) {
      const b = boundsOf(i);
      if (p.x >= b.x && p.x <= b.x + b.w && p.y >= b.y && p.y <= b.y + b.h) {
        drag.current = { kind: "move", id: widgets[i].id, dx: p.x - b.x, dy: p.y - b.y };
        props.onSelect(widgets[i].id);
        return;
      }
    }
    props.onSelect(null);
  };

  const move = (e: React.PointerEvent) => {
    const p = point(e);
    if (pen && last.current) {
      props.onStroke(last.current, p, pen);
      last.current = p;
      schedule();
      return;
    }
    const d = drag.current;
    if (!d) return;
    const index = latest.current.widgets.findIndex((w) => w.id === d.id);
    if (index < 0) return;
    pending.current =
      d.kind === "move"
        ? { id: d.id, patch: { x: faceDesignHelper.clamp(Math.round(p.x - d.dx), 0, SCREEN.w - 1), y: faceDesignHelper.clamp(Math.round(p.y - d.dy), 0, SCREEN.h - 1) } }
        : { id: d.id, patch: faceDesignHelper.resizePatch(latest.current.widgets[index], boundsOf(index), p) };
    schedule();
  };

  const up = () => {
    if (last.current) props.onStrokeEnd();
    drag.current = null;
    last.current = null;
  };

  return (
    <canvas
      ref={canvas}
      className={`face-canvas${pen ? " drawing" : ""}`}
      width={SCREEN.w}
      height={SCREEN.h}
      title={pen ? "Desenhe com o mouse" : "Arraste para mover; o quadrado azul no canto muda o tamanho"}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
    />
  );
}
