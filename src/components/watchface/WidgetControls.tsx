import { faceDesignHelper, FONTS, KIND_LABEL, LIVE_KINDS, SCREEN, type Widget } from "../../helpers/face/faceDesign.helper";

type Props = { widget: Widget; onChange: (patch: Partial<Widget>) => void };

const Number_ = ({ label, value, min, max, title, onChange }: { label: string; value: number; min: number; max: number; title: string; onChange: (v: number) => void }) => (
  <label>
    {label}
    <input type="number" value={value} min={min} max={max} title={title} onChange={(e) => onChange(faceDesignHelper.clamp(Number(e.target.value) || 0, min, max))} />
  </label>
);

export function WidgetControls({ widget, onChange }: Props) {
  const hasFont = widget.kind !== "image" && widget.kind !== "shape";
  return (
    <div className="widget-controls">
      <p className="kind">{KIND_LABEL[widget.kind]}</p>
      {LIVE_KINDS.includes(widget.kind) && <small>O relógio atualiza este valor sozinho.</small>}
      {widget.kind === "text" && (
        <label>
          Texto
          <input value={widget.text} maxLength={16} title="O texto que aparece no mostrador" onChange={(e) => onChange({ text: e.target.value })} />
        </label>
      )}
      {hasFont && (
        <>
          <label>
            Fonte
            <select value={widget.font} title="A fonte das letras e dos números" onChange={(e) => onChange({ font: e.target.value })}>
              {FONTS.map((f) => (
                <option key={f} value={f} style={{ fontFamily: f }}>{f}</option>
              ))}
            </select>
          </label>
          <label>
            Tamanho
            <input type="range" min={12} max={220} value={widget.size} title="O tamanho das letras" onChange={(e) => onChange({ size: Number(e.target.value) })} />
          </label>
          <label className="check">
            <input type="checkbox" checked={widget.bold} onChange={(e) => onChange({ bold: e.target.checked })} /> Negrito
          </label>
        </>
      )}
      {widget.kind === "shape" && (
        <>
          <label>
            Forma
            <select value={widget.shape} title="O formato" onChange={(e) => onChange({ shape: e.target.value as Widget["shape"] })}>
              <option value="rect">Retângulo</option>
              <option value="ellipse">Elipse</option>
            </select>
          </label>
          {widget.shape === "rect" && (
            <label>
              Cantos arredondados
              <input type="range" min={0} max={200} value={widget.radius} title="O arredondamento dos cantos" onChange={(e) => onChange({ radius: Number(e.target.value) })} />
            </label>
          )}
        </>
      )}
      {widget.kind !== "image" && (
        <label>
          Cor
          <input type="color" value={widget.color} title="A cor" onChange={(e) => onChange({ color: e.target.value })} />
        </label>
      )}
      <div className="row">
        {(widget.kind === "image" || widget.kind === "shape") && (
          <>
            <Number_ label="Largura" value={widget.w} min={8} max={SCREEN.w} title="Largura em pixels" onChange={(w) => onChange(widget.kind === "image" ? { w, h: Math.round((w * widget.h) / Math.max(1, widget.w)) } : { w })} />
            <Number_ label="Altura" value={widget.h} min={8} max={SCREEN.h} title="Altura em pixels" onChange={(h) => onChange(widget.kind === "image" ? { h, w: Math.round((h * widget.w) / Math.max(1, widget.h)) } : { h })} />
          </>
        )}
        <Number_ label="X" value={widget.x} min={0} max={SCREEN.w - 1} title="Distância da borda esquerda" onChange={(x) => onChange({ x })} />
        <Number_ label="Y" value={widget.y} min={0} max={SCREEN.h - 1} title="Distância do topo" onChange={(y) => onChange({ y })} />
      </div>
    </div>
  );
}
