export type Column = { key: number; label: string; value: number | null; text: string };

/** One selectable bar per day or night, oldest first. */
export function Columns({ items, selected, onSelect }: { items: Column[]; selected: number; onSelect: (key: number) => void }) {
  const most = Math.max(1, ...items.map((i) => i.value ?? 0));
  return (
    <div className="columns">
      {items.map((item) => (
        <button
          key={item.key}
          className={item.key === selected ? "column current" : "column"}
          aria-pressed={item.key === selected}
          title={`${item.label}: ${item.text}`}
          onClick={() => onSelect(item.key)}
        >
          <b>
            <i style={{ height: `${item.value ? Math.max((item.value / most) * 100, 4) : 2}%` }} />
          </b>
          <small>{item.label}</small>
        </button>
      ))}
    </div>
  );
}
