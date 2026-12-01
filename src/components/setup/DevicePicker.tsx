import type { Device } from "../../types/watch";

type Props = {
  watches: Device[];
  chosen: Device | undefined;
  scanning: boolean;
  /** Há uma conexão em andamento: não dá para procurar. */
  busy: boolean;
  onSelect: (address: string) => void;
  onScan: () => void;
};

/** A lista de relógios encontrados e o botão de procurar. */
export function DevicePicker({ watches, chosen, scanning, busy, onSelect, onScan }: Props) {
  return (
    <div className="row">
      <select value={chosen?.address ?? ""} onChange={(e) => onSelect(e.target.value)}>
        {watches.length === 0 && <option value="">Nenhum relógio encontrado ainda</option>}
        {watches.map((d) => (
          <option key={d.address} value={d.address}>
            {d.name || "(sem nome)"} — {d.address}
          </option>
        ))}
      </select>
      <button title="Procurar relógios por Bluetooth perto do Mac" onClick={onScan} disabled={scanning || busy}>
        {scanning ? "Procurando..." : "Procurar"}
      </button>
    </div>
  );
}
