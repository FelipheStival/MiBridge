import { sparkline } from "../../helpers/metrics";

const WIDTH = 360;

/** Linha de uma série; não desenha nada com menos de duas leituras. */
export function Sparkline({ values, height, label }: { values: number[]; height: number; label: string }) {
  const points = sparkline(values, WIDTH, height);
  if (!points) return null;
  return (
    // 2 px de folga em volta para o traço não ser cortado
    <svg viewBox={`-2 -2 ${WIDTH + 4} ${height + 4}`} preserveAspectRatio="none" role="img" aria-label={label}>
      <polyline points={points} />
    </svg>
  );
}
