import { useWatchStore } from "../../stores/watch/watchStore";
import { Watch3D } from "../watch3d/Watch3D";
import { BatteryBadge } from "./BatteryBadge";
import { ConnectionBadge } from "./ConnectionBadge";
import { FirmwareBadge } from "./FirmwareBadge";
import { LastSyncBadge } from "./LastSyncBadge";

export function Showcase() {
  const bpm = useWatchStore((s) => (s.status === "authenticated" ? s.heartHistory.at(-1) : undefined));

  return (
    <section className="showcase">
      <div className="watch">
        <Watch3D bpm={bpm} />
      </div>
      <BatteryBadge />
      <ConnectionBadge />
      <LastSyncBadge />
      <FirmwareBadge />
    </section>
  );
}
