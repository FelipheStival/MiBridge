import { useWatchStore } from "../../stores/watch/watchStore";
import { Sparkline } from "../charts/Sparkline";
import { DayDetail } from "./DayDetail";

const bpm = (value: number | null) => (value == null ? null : `${value} bpm`);

export function HeartDetail() {
  const history = useWatchStore((s) => s.heartHistory);

  return (
    <DayDetail
      value={(d) => d.heartAvg}
      unit="bpm em média"
      facts={(d) => [
        ["Média", bpm(d.heartAvg)],
        ["Mínimo", bpm(d.heartMin)],
        ["Máximo", bpm(d.heartMax)],
        ["Repouso", bpm(d.heartResting)],
      ]}
    >
      {history.length > 1 && (
        <div className="live">
          <p className="label">
            Ao vivo · {history.length} leituras, de {Math.min(...history)} a {Math.max(...history)} bpm
          </p>
          <Sparkline values={history} height={60} label="Leituras ao vivo" format={(bpm) => `${bpm} bpm`} />
        </div>
      )}
    </DayDetail>
  );
}
