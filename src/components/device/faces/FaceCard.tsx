import type { ReactNode } from "react";
import { Icon } from "../../ui/Icon";

type Props = { name: string; preview: string | null; note?: string; children?: ReactNode };

export function FaceCard({ name, preview, note, children }: Props) {
  return (
    <figure className="face-card">
      <div className="mini-watch">
        {preview ? (
          <img src={preview} alt={`Prévia de ${name}`} draggable={false} />
        ) : (
          <div className="no-preview" title="O relógio não envia a imagem dos mostradores de fábrica">
            <Icon name="watch" size={30} />
            <small>Sem prévia</small>
          </div>
        )}
      </div>
      <figcaption>
        <strong title={name}>{name || "Sem nome"}</strong>
        {note && <small>{note}</small>}
      </figcaption>
      <div className="face-actions">{children}</div>
    </figure>
  );
}
