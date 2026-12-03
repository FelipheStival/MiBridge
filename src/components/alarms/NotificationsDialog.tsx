import { useEffect } from "react";
import { useNow } from "../../hooks/ui/useNow";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import { DetailDialog } from "../ui/DetailDialog";
import { EmptyState } from "../ui/EmptyState";
import { NotificationCard } from "./NotificationCard";

export function NotificationsDialog({ onClose }: { onClose: () => void }) {
  const history = useAlarmStore((s) => s.history);
  const markRead = useAlarmStore((s) => s.markRead);
  const clearHistory = useAlarmStore((s) => s.clearHistory);
  const now = useNow();

  // abrir o painel zera as não-lidas (e limpa o ícone da bandeja)
  useEffect(() => {
    void markRead();
  }, [markRead]);

  return (
    <DetailDialog title="Notificações" onClose={onClose}>
      {history.length === 0 && (
        <EmptyState icon="alarm" title="Nenhuma notificação ainda">
          Quando um alarme disparar, ele aparece aqui.
        </EmptyState>
      )}
      <ul className="notes">
        {history.map((h) => (
          <NotificationCard key={h.id} event={h} now={now} />
        ))}
      </ul>
      {history.length > 0 && (
        <div className="notes-actions">
          <button title="Zerar o contador e o ponto vermelho na barra de menu" onClick={() => void markRead()}>Marcar como lidas</button>
          <button title="Apagar todo o histórico de notificações; os alarmes continuam" onClick={() => void clearHistory()}>Limpar</button>
        </div>
      )}
    </DetailDialog>
  );
}
