import { KIND_LABEL, type Widget } from "../../helpers/face/faceDesign.helper";

type Props = {
  widgets: Widget[];
  selected: string | null;
  onSelect: (id: string) => void;
  onMove: (id: string, direction: -1 | 1) => void;
  onDuplicate: (id: string) => void;
  onRemove: (id: string) => void;
};

export function LayerList({ widgets, selected, onSelect, onMove, onDuplicate, onRemove }: Props) {
  if (widgets.length === 0) return <p className="muted">Nenhum elemento ainda. Use a barra da esquerda.</p>;
  return (
    <ul className="layers">
      {[...widgets].reverse().map((w) => (
        <li key={w.id} className={w.id === selected ? "on" : undefined}>
          <button className="name" title="Selecionar este elemento" onClick={() => onSelect(w.id)}>
            {KIND_LABEL[w.kind]}
            {w.kind === "text" && <small> {w.text}</small>}
          </button>
          <button title="Subir uma camada (para a frente)" onClick={() => onMove(w.id, 1)}>↑</button>
          <button title="Descer uma camada (para trás)" onClick={() => onMove(w.id, -1)}>↓</button>
          <button title="Duplicar o elemento" onClick={() => onDuplicate(w.id)}>⧉</button>
          <button title="Excluir o elemento" onClick={() => onRemove(w.id)}>✕</button>
        </li>
      ))}
    </ul>
  );
}
