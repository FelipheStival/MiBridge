/** Barra horizontal preenchida de 0 a 100. */
export function Meter({ percent }: { percent: number }) {
  return (
    <div className="meter">
      <i style={{ width: `${percent}%` }} />
    </div>
  );
}
