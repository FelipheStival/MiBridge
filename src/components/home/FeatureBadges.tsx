import { Icon } from "../ui/Icon";

export function FeatureBadges() {
  return (
    <p className="badges label">
      <span>
        <Icon name="bluetooth" size={14} /> Bluetooth clássico
      </span>
      <span>•</span>
      <span>
        <Icon name="lock" size={14} /> Criptografia AES
      </span>
    </p>
  );
}
