import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import { useNow } from "../../hooks/ui/useNow";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Icon } from "../ui/Icon";

export function LastSyncBadge() {
  const lastSync = useWatchStore((s) => s.lastSync);
  const now = useNow();

  return (
    <div className="badge bottom left">
      <Icon name="clock" />
      <div>
        <p className="label">Última sincronização</p>
        <p>{lastSync ? metricsHelper.since(lastSync, now) : "Nesta sessão, nenhuma"}</p>
      </div>
    </div>
  );
}
