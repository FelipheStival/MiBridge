import { clock } from "../../helpers/format";
import { hypnogram, STAGES } from "../../helpers/metrics";
import type { Night } from "../../types/watch";

/** As fases ao longo da noite. */
export function Hypnogram({ night }: { night: Night }) {
  const blocks = hypnogram(night.stages);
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
        <small>{clock(night.start)}</small>
        <small>{clock(night.end)}</small>
      </figcaption>
    </figure>
  );
}
