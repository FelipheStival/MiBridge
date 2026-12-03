import { modelsHelper } from "../../helpers/models/models.helper";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Icon } from "../ui/Icon";
import { StatusDot } from "../ui/StatusDot";

export function PopoverHeader() {
  const status = useWatchStore((s) => s.status);
  const saved = useConnectionStore((s) => s.saved);
  const connected = status === "authenticated";
  const idle = status === "disconnected";

  return (
    <header>
      <Icon name="watch" size={22} />
      <div>
        <h1>{saved ? modelsHelper.displayName(saved.name) : "Nenhum relógio"}</h1>
        <small>
          <StatusDot on={connected} busy={!idle} />
          {connected ? "Conectado" : idle ? "Desconectado" : status === "collecting" ? "Buscando dados..." : "Conectando..."}
        </small>
      </div>
    </header>
  );
}
