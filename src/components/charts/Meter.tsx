export function Meter({ percent }: { percent: number }) {
  return (
    <div className="meter">
      <i style={{ width: `${percent}%` }} />
    </div>
  );
}
