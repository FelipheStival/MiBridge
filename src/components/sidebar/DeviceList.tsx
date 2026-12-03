import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { Device } from "../../types/watch";
import { Icon } from "../ui/Icon";
import { DeviceRow } from "./DeviceRow";

export function DeviceList({ onAlarms, onFaces }: { onAlarms: () => void; onFaces: () => void }) {
  const { screen, go } = useUiStore();
  const saved = useConnectionStore((s) => s.saved);
  const target = useConnectionStore((s) => s.target);
  const status = useWatchStore((s) => s.status);

  const devices = [target, saved].filter(
    (d, i, all) => d && all.findIndex((o) => o?.address === d.address) === i,
  ) as Device[];
  const current = target ?? saved;

  const open = (device: Device) => {
    // switching the watch in use needs the connection closed first
    if (status === "disconnected") useConnectionStore.getState().setTarget(device);
    go("device");
  };

  return (
    <>
      {devices.length === 0 && (
        <p className="no-devices">
          <Icon name="watch" size={16} /> Nenhum relógio ainda
        </p>
      )}
      <nav>
        {devices.map((d) => (
          <DeviceRow
            key={d.address}
            device={d}
            current={screen === "device" && d.address === current?.address}
            online={status === "authenticated" && d.address === current?.address}
            onOpen={() => open(d)}
            onAlarms={onAlarms}
            onFaces={onFaces}
          />
        ))}
      </nav>
    </>
  );
}
