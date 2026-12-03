import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import type { Night } from "../../types/watch";

export function SleepStages({ night }: { night: Night }) {
  const shares = metricsHelper.sleepShares(night);
  const stages = [
    ["awake", "Acordado", night.awake],
    ["light", "Leve", night.light],
    ["deep", "Profundo", night.deep],
    ["rem", "REM", night.rem],
  ] as const;

  return (
    <>
      <div className="stages">
        {stages.map(([id, name]) => (
          <i key={id} className={id} style={{ width: `${shares[id]}%` }} title={`${name}: ${shares[id]}%`} />
        ))}
      </div>
      <div className="legend">
        {stages.map(([id, name, minutes]) => (
          <small key={id}>
            <i className={id} /> {name} {formatHelper.duration(minutes)}
          </small>
        ))}
      </div>
    </>
  );
}
