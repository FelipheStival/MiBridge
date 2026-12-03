import { Icon, type IconName } from "./Icon";

export function IconTile({ icon, size }: { icon: IconName; size: number }) {
  return (
    <span className="symbol">
      <Icon name={icon} size={size} />
    </span>
  );
}
