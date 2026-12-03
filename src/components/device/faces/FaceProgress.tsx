import { watchfaceHelper } from "../../../helpers/face/watchface.helper";
import type { Upload } from "../../../types/watch";
import { Icon } from "../../ui/Icon";

export function FaceProgress({ upload, compact }: { upload: Upload; compact?: boolean }) {
  // terminou bem: só a mensagem com o ícone, sem a barra
  if (upload.state === "installed")
    return (
      <div className={`face-progress done${compact ? " compact" : ""}`} role="status">
        <Icon name="check" size={16} />
        <p>Enviado com sucesso</p>
      </div>
    );
  return (
    <div className={`face-progress${compact ? " compact" : ""}`} role="status">
      <p className={upload.state === "failed" ? "error" : undefined}>{watchfaceHelper.uploadLabel(upload)}</p>
      <div className="bar" aria-hidden>
        <i style={{ width: `${upload.percent}%` }} />
      </div>
    </div>
  );
}
