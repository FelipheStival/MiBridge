import { useWatchStore } from "../../stores/watch/watchStore";
import { Icon } from "../ui/Icon";

export function FirmwareBadge() {
  const info = useWatchStore((s) => s.info);

  return (
    <div className="badge bottom right">
      <div>
        <p className="label">Firmware</p>
        <p>
          <code>{info ? `v${info.firmware}` : "—"}</code>
        </p>
      </div>
      <Icon name="chip" />
    </div>
  );
}
