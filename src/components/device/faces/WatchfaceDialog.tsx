import type { FaceTab } from "../../../helpers/face/faceFlow.helper";
import { watchService } from "../../../services/watch/watch.service";
import { useWatchStore } from "../../../stores/watch/watchStore";
import { DetailDialog } from "../../ui/DetailDialog";
import { Toast } from "../../ui/Toast";
import { FaceProgress } from "./FaceProgress";
import { SavedFaceGrid } from "./SavedFaceGrid";
import { WatchFaceList } from "./WatchFaceList";

type Props = { tab: FaceTab; onTab: (tab: FaceTab) => void; revision: number; onClose: () => void; onCreate: () => void; notice: string | null };

export function WatchfaceDialog({ tab, onTab, revision, onClose, onCreate, notice }: Props) {
  const upload = useWatchStore((s) => s.upload);
  const ready = useWatchStore((s) => s.status === "authenticated");

  return (
    <DetailDialog
      title="Mostradores"
      wide
      onClose={onClose}
      actions={
        <>
          {tab === "watch" && (
            <button title={ready ? "Pedir a lista de novo ao relógio" : "Conecte o relógio primeiro"} disabled={!ready} onClick={() => void watchService.listWatchfaces().catch(() => {})}>
              Atualizar lista
            </button>
          )}
          <button className="primary" title="Abrir o editor para desenhar um mostrador novo" onClick={onCreate}>
            Criar novo mostrador
          </button>
        </>
      }
    >
      <div className="seg tabs" role="tablist">
        <button role="tab" aria-selected={tab === "drawn"} aria-pressed={tab === "drawn"} title="Os mostradores que você desenhou neste app" onClick={() => onTab("drawn")}>
          Mostradores desenhados
        </button>
        <button role="tab" aria-selected={tab === "watch"} aria-pressed={tab === "watch"} title="Os mostradores que estão no relógio" onClick={() => onTab("watch")}>
          No relógio
        </button>
      </div>
      <div className="pane" key={tab}>
        {tab === "drawn" ? <SavedFaceGrid onCreate={onCreate} revision={revision} /> : <WatchFaceList />}
      </div>
      <footer className="face-footer">{upload && <FaceProgress upload={upload} compact />}</footer>
      <Toast message={notice} />
    </DetailDialog>
  );
}
