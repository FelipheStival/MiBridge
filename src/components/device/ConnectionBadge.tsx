import { useWatchStore } from "../../stores/watch/watchStore";
import { Icon } from "../ui/Icon";
import { StatusDot } from "../ui/StatusDot";

export function ConnectionBadge() {
  const connected = useWatchStore((s) => s.status === "authenticated");

  return (
    <div className="badge top right">
      <p className="label">
        <StatusDot on={connected} /> {connected ? "Conectado" : "Sem conexão"} <Icon name="bluetooth" size={16} />
      </p>
      <p className="reading">Bluetooth clássico</p>
      <small>{connected ? "Canal criptografado" : "—"}</small>
    </div>
  );
}
