import { faceLibraryHelper } from "../../../helpers/face/faceLibrary.helper";
import { useSavedFaces } from "../../../hooks/face/useSavedFaces";
import { useState } from "react";
import type { SavedFace } from "../../../types/watch";
import { ConfirmDialog } from "../../ui/ConfirmDialog";
import { EmptyState } from "../../ui/EmptyState";
import { FaceCard } from "./FaceCard";

export function SavedFaceGrid({ onCreate, revision }: { onCreate: () => void; revision: number }) {
  const { faces, error, canSend, send, remove } = useSavedFaces(revision);
  const [asking, setAsking] = useState<SavedFace | null>(null);

  if (faces === null) return <p className="muted">Carregando…</p>;
  return (
    <>
      {error && <p className="error" role="alert">{error}</p>}
      {faces.length === 0 ? (
        <EmptyState
          icon="watch"
          title="Nenhum mostrador ainda"
          action={
            <button className="primary" title="Abrir o editor para desenhar um mostrador" onClick={onCreate}>
              Criar novo mostrador
            </button>
          }
        >
          Desenhe o seu primeiro mostrador e envie-o para o relógio.
        </EmptyState>
      ) : (
        <div className="face-grid">
          {faces.map((face) => (
            <FaceCard key={face.id} name={face.name} preview={face.preview} note={faceLibraryHelper.createdLabel(face.createdAt)}>
              <button
                className="primary"
                title={canSend ? "Enviar este mostrador ao relógio" : "Conecte o relógio e espere a sincronização terminar"}
                disabled={!canSend}
                onClick={() => void send(face)}
              >
                Enviar
              </button>
              <button title="Excluir este mostrador do Mac" onClick={() => setAsking(face)}>Excluir</button>
            </FaceCard>
          ))}
        </div>
      )}
      {asking && (
        <ConfirmDialog
          title="Excluir mostrador"
          confirmLabel="Excluir"
          onCancel={() => setAsking(null)}
          onConfirm={() => {
            void remove(asking.id);
            setAsking(null);
          }}
        >
          “{asking.name}” será excluído deste Mac. Se já estiver no relógio, ele continua lá. Isso não pode ser desfeito.
        </ConfirmDialog>
      )}
    </>
  );
}
