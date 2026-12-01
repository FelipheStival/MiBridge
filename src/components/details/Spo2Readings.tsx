import { moment } from "../../helpers/format";
import type { Spo2Reading } from "../../types/watch";

/** As últimas medições de SpO2 feitas no relógio. */
export function Spo2Readings({ readings }: { readings: Spo2Reading[] }) {
  if (readings.length === 0) return null;
  return (
    <div className="readings">
      <p className="label">Medições de SpO2 no relógio</p>
      <ul>
        {readings.slice(0, 10).map((r) => (
          <li key={r.timestamp}>
            <span>{moment(r.timestamp)}</span>
            <strong>{r.value}%</strong>
          </li>
        ))}
      </ul>
    </div>
  );
}
