import { useNow } from "../../hooks/useNow";
import { useAlarmStore } from "../../stores/alarmStore";
import { NotificationCard } from "../alarms/NotificationCard";
import { CountBadge } from "../ui/CountBadge";

/** Os últimos alarmes disparados. */
export function PopoverNotifications() {
  const now = useNow();
  const history = useAlarmStore((s) => s.history);
  const unread = useAlarmStore((s) => s.unread);

  return (
    <section className="notes">
      <header>
        <span className="label">Notificações</span>
        <CountBadge count={unread} />
      </header>
      {history.length === 0 ? (
        <p className="empty">Nenhuma notificação.</p>
      ) : (
        <ul className="notes-list">
          {history.slice(0, 5).map((h) => (
            <NotificationCard key={h.id} event={h} now={now} />
          ))}
        </ul>
      )}
    </section>
  );
}
