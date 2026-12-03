import { useState, type MouseEvent } from "react";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";

const WIDTH = 360;
const MARGIN = 2;

type Props = {
  values: number[];
  height: number;
  label: string;
  format?: (value: number, index: number) => string;
};

export function Sparkline({ values, height, label, format }: Props) {
  const [hover, setHover] = useState<number | null>(null);
  // a linha fica longe do topo e da base, para o ponto e o texto caberem
  const points = metricsHelper.sparkPoints(values, WIDTH, height, Math.round(height * 0.15));
  if (points.length === 0) return null;

  const move = (event: MouseEvent<HTMLDivElement>) => {
    const box = event.currentTarget.getBoundingClientRect();
    setHover(metricsHelper.nearestIndex((event.clientX - box.left) / box.width, values.length));
  };
  const at = hover === null ? null : points[hover];
  // o SVG estica para a caixa; o ponto e o texto usam a mesma proporção, em porcentagem
  const left = at ? ((at[0] + MARGIN) / (WIDTH + 2 * MARGIN)) * 100 : 0;
  const top = at ? ((at[1] + MARGIN) / (height + 2 * MARGIN)) * 100 : 0;

  return (
    <div className="spark" onMouseMove={format ? move : undefined} onMouseLeave={() => setHover(null)}>
      <svg viewBox={`${-MARGIN} ${-MARGIN} ${WIDTH + 2 * MARGIN} ${height + 2 * MARGIN}`} preserveAspectRatio="none" role="img" aria-label={label}>
        <polyline points={points.map(([x, y]) => `${x},${y}`).join(" ")} />
      </svg>
      {format && at && hover !== null && (
        <>
          <i className="spark-dot" style={{ left: `${left}%`, top: `${top}%` }} />
          <span className={`spark-tip${left < 15 ? " start" : left > 85 ? " end" : ""}`} style={{ left: `${left}%`, top: `${top}%` }}>
            {format(values[hover], hover)}
          </span>
        </>
      )}
    </div>
  );
}
