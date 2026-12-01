import { watchActions } from "../../hooks/useWatch";
import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { useWatchStore } from "../../stores/watchStore";
import type { Status } from "../../types/watch";
import { Icon } from "../ui/Icon";
import { StatusDot } from "../ui/StatusDot";
import { RemoveWatch } from "./RemoveWatch";
import { UpdateButton } from "./UpdateButton";

const STATUS_TEXT: Record<Status, string> = {
  disconnected: "Desconectado",
  connecting: "Conectando...",
  negotiating: "Negociando protocolo...",
  authenticating: "Autenticando...",
  authenticated: "Sincronização ativa",
};

/** Nome e estado do relógio, com os botões de sincronizar e remover. */
export function DeviceHeader() {
  const status = useWatchStore((s) => s.status);
  const model = useWatchStore((s) => s.info?.model);
  const device = useConnectionStore((s) => s.target ?? s.saved);
  const addDevice = useUiStore((s) => s.addDevice);
  const saved = useConnectionStore((s) => s.saved);
  const key = useConnectionStore((s) => s.key);
  const busy = status !== "disconnected";

  const sync = () => {
    // without a usable key the setup has to run again
    if (!device || (device.address !== saved?.address && !key.trim())) return addDevice();
    watchActions.connect(device, key);
  };

  return (
    <div className="title">
      <div>
        <p className="label">
          <StatusDot on={status === "authenticated"} busy={busy} />
          {STATUS_TEXT[status]}
        </p>
        <h1>{device?.name ?? "Nenhum relógio"}</h1>
      </div>
      {model && (
        <p className="chip">
          <span className="label">Modelo</span> <code>{model}</code>
        </p>
      )}
      {/* "negotiating" também é a espera entre tentativas de reconexão */}
      {(status === "authenticated" || status === "negotiating") && <UpdateButton />}
      <button
        onClick={busy ? watchActions.disconnect : sync}
        title={busy ? "Encerrar a conexão e apagar os logs e o histórico com mais de 7 dias" : "Conectar ao relógio e baixar os dados"}
      >
        <Icon name="sync" size={15} />
        {busy ? "Desconectar" : "Sincronizar"}
      </button>
      {device && <RemoveWatch key={device.address} device={device} />}
    </div>
  );
}
