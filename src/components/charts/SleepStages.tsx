import { duration } from "../../helpers/format";
import { sleepShares } from "../../helpers/metrics";
import type { Night } from "../../types/watch";

/** Proporção das fases de uma noite, com a legenda. */
export function SleepStages({ night }: { night: Night }) {
  const shares = sleepShares(night);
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
            <i className={id} /> {name} {duration(minutes)}
          </small>
        ))}
      </div>
    </>
  );
}
