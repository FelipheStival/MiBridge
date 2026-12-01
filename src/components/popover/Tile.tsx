import type { ReactNode } from "react";
import { Icon, type IconName } from "../ui/Icon";

export function Tile({ icon, name, value, note }: { icon: IconName; name: string; value: ReactNode; note?: string }) {
  return (
    <div className="tile">
      <p className="label">
        <Icon name={icon} size={14} /> {name}
      </p>
      <strong>{value ?? "—"}</strong>
      <small>{note}</small>
    </div>
  );
}
