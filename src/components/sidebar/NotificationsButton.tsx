import { useAlarmStore } from "../../stores/alarm/alarmStore";
import { CountBadge } from "../ui/CountBadge";
import { Icon } from "../ui/Icon";

export function NotificationsButton({ onClick }: { onClick: () => void }) {
  const unread = useAlarmStore((s) => s.unread);

  return (
    <footer className="notifications">
      <button data-tip="Alarmes que dispararam. Para cadastrar, use o sino ao lado do relógio." onClick={onClick}>
        <Icon name="alarm" size={16} /> Notificações
        <CountBadge count={unread} />
      </button>
    </footer>
  );
}
