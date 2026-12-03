import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper, STAGES } from "../../helpers/metrics/metrics.helper";
import type { Night } from "../../types/watch";

export function Hypnogram({ night }: { night: Night }) {
  const blocks = metricsHelper.hypnogram(night.stages);
  if (blocks.length === 0) return <p className="muted">O relógio não enviou os horários das fases desta noite.</p>;

  return (
    <figure className="hypnogram">
      <ol>
        {STAGES.map((s) => (
          <li key={s.id}>{s.name}</li>
        ))}
      </ol>
      <div className="plot">
        {blocks.map((b, i) => (
          <i key={i} className={b.stage} style={{ left: `${b.x}%`, width: `${b.width}%`, top: `${b.row * 25}%` }} />
        ))}
      </div>
      <figcaption>
        <small>{formatHelper.clock(night.start)}</small>
        <small>{formatHelper.clock(night.end)}</small>
      </figcaption>
    </figure>
  );
}
