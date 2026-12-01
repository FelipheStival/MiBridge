import { Icon, type IconName } from "./Icon";

/** Ícone dentro de um quadrado arredondado. */
export function IconTile({ icon, size }: { icon: IconName; size: number }) {
  return (
    <span className="symbol">
      <Icon name={icon} size={size} />
    </span>
  );
}
