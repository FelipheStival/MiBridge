import { dayDate } from "../../helpers/format";
import { stepBars } from "../../helpers/metrics";
import type { Day } from "../../types/watch";

/** Passos dos últimos dias em barras, o mais antigo primeiro. */
export function StepBars({ days }: { days: Day[] }) {
  return (
    <div className="bars">
      {stepBars(days).map(({ day, height }) => (
        <span key={day.timestamp} title={`${dayDate(day)}: ${day.steps ?? "—"} passos`}>
          <b>
            <i style={{ height: `${Math.max(height * 100, 4)}%` }} />
          </b>
          <small>{dayDate(day).slice(0, 5)}</small>
        </span>
      ))}
    </div>
  );
}
