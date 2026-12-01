import { useEffect } from "react";
import { watchActions } from "../../hooks/useWatch";
import { useWatchStore, type UpdateState } from "../../stores/watchStore";
import { Icon, type IconName } from "../ui/Icon";

/** Quanto esperar pelo relógio antes de desistir, e por quanto tempo mostrar o resultado. */
const TIMEOUT = 30_000;
const SHOWN = 5_000;

const LOOK: Record<UpdateState, { icon: IconName; label: string; title: string }> = {
  idle: { icon: "arrowDown", label: "Atualizar agora", title: "Reconectar agora para buscar os dados novos do relógio" },
  running: { icon: "spinner", label: "Atualizando...", title: "Esperando os dados chegarem do relógio" },
  done: { icon: "check", label: "Atualizado", title: "Chegaram dados do relógio" },
  failed: { icon: "help", label: "Não atualizou", title: "O relógio não entregou nada. Tente de novo." },
};

export function UpdateButton() {
  const update = useWatchStore((s) => s.update);
  const { icon, label, title } = LOOK[update];

  useEffect(() => {
    if (update === "idle") return;
    const { endUpdate } = useWatchStore.getState();
    const timer = setTimeout(
      () => endUpdate(update === "running" ? "failed" : "idle"),
      update === "running" ? TIMEOUT : SHOWN,
    );
    return () => clearTimeout(timer);
  }, [update]);

  return (
    <button className={`update ${update}`} onClick={watchActions.refresh} disabled={update === "running"} title={title} aria-live="polite">
      <Icon name={icon} size={15} />
      {label}
    </button>
  );
}
