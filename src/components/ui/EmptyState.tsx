import type { ReactNode } from "react";
import { Icon, type IconName } from "./Icon";

/** O que aparece no lugar de uma lista vazia. */
export function EmptyState({ icon, title, children }: { icon: IconName; title: string; children: ReactNode }) {
  return (
    <div className="empty-state">
      <span className="empty-state-icon">
        <Icon name={icon} size={28} />
      </span>
      <strong>{title}</strong>
      <small>{children}</small>
    </div>
  );
}
