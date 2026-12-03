import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Tile } from "./Tile";

export function PopoverReadings() {
  const battery = useWatchStore((s) => s.battery);
  const live = useWatchStore((s) => s.heartHistory.at(-1));
  const day = useWatchStore((s) => s.days[0]);
  const night = useWatchStore((s) => s.nights[0]);
  const pending = useWatchStore((s) => s.pendingNight);

  return (
    <div className="grid">
      <Tile
        icon="battery"
        name="Bateria"
        value={battery ? `${battery.level}%` : null}
        note={battery?.charging ? "carregando" : undefined}
      />
      <Tile icon="heart" name="Batimentos" value={live ?? day?.heartAvg} note={live ? "bpm ao vivo" : "bpm, média do dia"} />
      <Tile icon="steps" name="Passos" value={day?.steps?.toLocaleString("pt-BR")} />
      <Tile
        icon="moon"
        name="Sono"
        value={night ? formatHelper.duration(night.total) : pending ? formatHelper.duration(metricsHelper.inBedMinutes(pending)) : null}
        note={night ? `profundo ${formatHelper.duration(night.deep)}` : pending ? "na cama, calculando fases" : undefined}
      />
      <Tile icon="flame" name="Calorias" value={day?.activeCalories} note="kcal ativas" />
      <Tile icon="clock" name="Em pé" value={day?.standingHours != null ? `${day.standingHours} h` : null} />
    </div>
  );
}
