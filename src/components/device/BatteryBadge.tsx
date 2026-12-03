import { useWatchStore } from "../../stores/watch/watchStore";
import { Meter } from "../charts/Meter";
import { Icon } from "../ui/Icon";

export function BatteryBadge() {
  const battery = useWatchStore((s) => s.battery);

  return (
    <div className="badge top left">
      <p className="label">
        <Icon name="battery" size={16} /> Bateria
      </p>
      <p className="reading">
        {battery ? `${battery.level}%` : "—"}
        <small>{battery?.charging === true ? " carregando" : battery?.charging === false ? " na bateria" : ""}</small>
      </p>
      <Meter percent={battery?.level ?? 0} />
    </div>
  );
}
