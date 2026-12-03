import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import type { Day } from "../../types/watch";

export function StepBars({ days }: { days: Day[] }) {
  return (
    <div className="bars">
      {metricsHelper.stepBars(days).map(({ day, height }) => (
        <span key={day.timestamp} title={`${formatHelper.dayDate(day)}: ${day.steps ?? "—"} passos`}>
          <b>
            <i style={{ height: `${Math.max(height * 100, 4)}%` }} />
          </b>
          <small>{formatHelper.dayDate(day).slice(0, 5)}</small>
        </span>
      ))}
    </div>
  );
}
