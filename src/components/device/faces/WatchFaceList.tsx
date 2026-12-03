import { faceLibraryHelper } from "../../../helpers/face/faceLibrary.helper";
import { useSavedFaces } from "../../../hooks/face/useSavedFaces";
import { useWatchFaces } from "../../../hooks/face/useWatchFaces";
import { useState } from "react";
import { ConfirmDialog } from "../../ui/ConfirmDialog";
import { EmptyState } from "../../ui/EmptyState";
import { FaceCard } from "./FaceCard";

export function WatchFaceList() {
  const { faces, ready, busy, error, remove } = useWatchFaces();
  const [asking, setAsking] = useState<{ id: string; name: string } | null>(null);
  const { faces: saved } = useSavedFaces();

  if (!ready)
    return (
      <EmptyState icon="bluetooth" title="Aguardando o relógio">
        Conecte o relógio e espere a sincronização terminar para ver os mostradores.
      </EmptyState>
    );
  return (
    <>
      {error && <p className="error" role="alert">{error}</p>}
      {faces === null && <p className="muted">Pedindo a lista ao relógio…</p>}
      {faces?.length === 0 && (
        <EmptyState icon="watch" title="Nenhum mostrador no relógio">
          O relógio não informou nenhum mostrador. Use “Atualizar lista” para pedir de novo.
        </EmptyState>
      )}
      {!!faces?.length && (
        <div className="face-grid">
          {faces.map((f) => (
            <FaceCard key={f.id} name={f.name} preview={faceLibraryHelper.previewOf(f.id, saved ?? [])} note={f.active ? "Em uso" : f.canDelete ? undefined : "De fábrica"}>
              {f.canDelete && !f.active ? (
                <button title="Apagar este mostrador do relógio" disabled={busy !== null} onClick={() => setAsking(f)}>{busy === f.id ? "Apagando…" : "Apagar"}</button>
              ) : (
                <small>{f.active ? "Não dá para apagar o que está em uso" : "Não dá para apagar o de fábrica"}</small>
              )}
            </FaceCard>
          ))}
        </div>
      )}
      {asking && (
        <ConfirmDialog
          title="Apagar mostrador"
          confirmLabel="Apagar"
          onCancel={() => setAsking(null)}
          onConfirm={() => {
            void remove(asking.id);
            setAsking(null);
          }}
        >
          “{asking.name}” será apagado do relógio. Isso não pode ser desfeito.
        </ConfirmDialog>
      )}
    </>
  );
}
