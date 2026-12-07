import type { ReactNode } from "react";
import type { IconName } from "../ui/Icon";
import { IconTile } from "../ui/IconTile";

export function DataItem({ icon, title, children }: { icon: IconName; title: string; children: ReactNode }) {
  return (
    <li className="data-item">
      <IconTile icon={icon} size={17} />
      <div>
        <strong>{title}</strong>
        <span>{children}</span>
      </div>
    </li>
  );
}
