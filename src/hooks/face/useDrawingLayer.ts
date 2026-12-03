import { useRef, useState } from "react";
import { faceRenderHelper } from "../../helpers/face/faceRender.helper";

export type Pen = { tool: "pen" | "eraser"; color: string; size: number };
type Point = { x: number; y: number };

const MAX_UNDO = 20;

export function useDrawingLayer() {
  const layer = useRef<HTMLCanvasElement>(null as unknown as HTMLCanvasElement);
  if (!layer.current) layer.current = faceRenderHelper.newLayer();
  const undoStack = useRef<ImageData[]>([]);
  // muda a cada alteração, para a tela redesenhar
  const [version, setVersion] = useState(0);
  const touch = () => setVersion((v) => v + 1);
  const ctx = () => layer.current.getContext("2d")!;

  const begin = () => {
    undoStack.current.push(ctx().getImageData(0, 0, layer.current.width, layer.current.height));
    if (undoStack.current.length > MAX_UNDO) undoStack.current.shift();
  };

  const stroke = (from: Point, to: Point, pen: Pen) => {
    const c = ctx();
    c.save();
    c.globalCompositeOperation = pen.tool === "eraser" ? "destination-out" : "source-over";
    c.strokeStyle = pen.color;
    c.fillStyle = pen.color;
    c.lineWidth = pen.size;
    c.lineCap = "round";
    c.lineJoin = "round";
    c.beginPath();
    c.moveTo(from.x, from.y);
    c.lineTo(to.x, to.y);
    c.stroke();
    // um toque sem arrastar também deixa um ponto
    c.beginPath();
    c.arc(to.x, to.y, pen.size / 2, 0, Math.PI * 2);
    c.fill();
    c.restore();
  };

  const end = () => touch();

  const undo = () => {
    const last = undoStack.current.pop();
    if (last) ctx().putImageData(last, 0, 0);
    touch();
  };

  const clear = () => {
    begin();
    ctx().clearRect(0, 0, layer.current.width, layer.current.height);
    touch();
  };

  return { layer: layer.current, version, begin, stroke, end, undo, clear, canUndo: undoStack.current.length > 0 };
}
