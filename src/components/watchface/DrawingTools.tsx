import type { Pen } from "../../hooks/face/useDrawingLayer";

type Props = {
  pen: Pen;
  onPen: (pen: Pen) => void;
  canUndo: boolean;
  onUndo: () => void;
  onClear: () => void;
};

const TOOLS = [
  { id: "pen", name: "Lápis", tip: "Desenhar à mão livre" },
  { id: "eraser", name: "Borracha", tip: "Apagar partes do desenho" },
] as const;

export function DrawingTools({ pen, onPen, canUndo, onUndo, onClear }: Props) {
  return (
    <>
      <section className="card">
        <h2 className="label">Ferramenta</h2>
        <div className="seg" role="group" aria-label="Ferramenta">
          {TOOLS.map((t) => (
            <button key={t.id} aria-pressed={pen.tool === t.id} title={t.tip} onClick={() => onPen({ ...pen, tool: t.id })}>
              {t.name}
            </button>
          ))}
        </div>
      </section>
      <section className="card">
        <h2 className="label">Traço</h2>
        {pen.tool === "pen" && (
          <label>
            Cor
            <input type="color" value={pen.color} title="A cor do lápis" onChange={(e) => onPen({ ...pen, color: e.target.value })} />
          </label>
        )}
        <label>
          Espessura
          <input type="range" min={1} max={60} value={pen.size} title="A espessura do traço" onChange={(e) => onPen({ ...pen, size: Number(e.target.value) })} />
          <small>{pen.size} px</small>
        </label>
        <div className="stroke-preview" aria-hidden>
          <i style={{ width: pen.size, height: pen.size, background: pen.tool === "pen" ? pen.color : "transparent", borderColor: pen.tool === "pen" ? pen.color : "var(--muted)" }} />
        </div>
      </section>
      <section className="card">
        <h2 className="label">Desenho</h2>
        <div className="row">
          <button title="Desfazer o último traço" disabled={!canUndo} onClick={onUndo}>Desfazer</button>
          <button title="Apagar todo o desenho" onClick={onClear}>Limpar</button>
        </div>
        <small>O desenho fica acima do fundo e abaixo dos elementos do compositor.</small>
      </section>
    </>
  );
}
