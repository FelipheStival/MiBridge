import { useAlarmStore } from "../../stores/alarmStore";
import { CountBadge } from "../ui/CountBadge";
import { Icon } from "../ui/Icon";

/** Rodapé do menu lateral: abre os alarmes disparados. */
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
