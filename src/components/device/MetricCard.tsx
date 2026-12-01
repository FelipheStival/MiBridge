import type { ReactNode } from "react";
import type { IconName } from "../ui/Icon";
import { IconTile } from "../ui/IconTile";

type Props = {
  icon: IconName;
  title: string;
  subtitle: string;
  tag?: string;
  value: ReactNode;
  unit: string;
  aside?: string;
  children?: ReactNode;
  onOpen: () => void;
};

export function MetricCard({ icon, title, subtitle, tag, value, unit, aside, children, onOpen }: Props) {
  return (
    <article
      className="metric"
      role="button"
      tabIndex={0}
      aria-label={`${title}: ver detalhes`}
      onClick={onOpen}
      onKeyDown={(e) => {
        if (e.key !== "Enter" && e.key !== " ") return;
        e.preventDefault();
        onOpen();
      }}
    >
      <header>
        <IconTile icon={icon} size={20} />
        <div>
          <h3>{title}</h3>
          <small>{subtitle}</small>
        </div>
        {tag && <span className="tag label">{tag}</span>}
      </header>
      <p className="figure">
        <strong>{value ?? "—"}</strong>
        <span className="label">{unit}</span>
        {aside && <small>{aside}</small>}
      </p>
      <div className="chart">{children}</div>
      <small className="more">Ver detalhes ›</small>
    </article>
  );
}
