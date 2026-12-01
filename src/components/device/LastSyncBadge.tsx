import { since } from "../../helpers/metrics";
import { useNow } from "../../hooks/useNow";
import { useWatchStore } from "../../stores/watchStore";
import { Icon } from "../ui/Icon";

export function LastSyncBadge() {
  const lastSync = useWatchStore((s) => s.lastSync);
  const now = useNow();

  return (
    <div className="badge bottom left">
      <Icon name="clock" />
      <div>
        <p className="label">Última sincronização</p>
        <p>{lastSync ? since(lastSync, now) : "Nesta sessão, nenhuma"}</p>
      </div>
    </div>
  );
}
