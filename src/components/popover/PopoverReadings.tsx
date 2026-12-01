import { duration } from "../../helpers/format";
import { useWatchStore } from "../../stores/watchStore";
import { Tile } from "./Tile";

/** Os últimos valores lidos do relógio. */
export function PopoverReadings() {
  const battery = useWatchStore((s) => s.battery);
  const live = useWatchStore((s) => s.heartHistory.at(-1));
  const day = useWatchStore((s) => s.days[0]);
  const night = useWatchStore((s) => s.nights[0]);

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
        value={night ? duration(night.total) : null}
        note={night ? `profundo ${duration(night.deep)}` : undefined}
      />
      <Tile icon="flame" name="Calorias" value={day?.activeCalories} note="kcal ativas" />
      <Tile icon="clock" name="Em pé" value={day?.standingHours != null ? `${day.standingHours} h` : null} />
    </div>
  );
}
