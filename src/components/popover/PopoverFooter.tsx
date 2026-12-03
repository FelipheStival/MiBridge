import { watchActions } from "../../hooks/watch/useWatch";
import { watchService } from "../../services/watch/watch.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watch/watchStore";

export function PopoverFooter() {
  const idle = useWatchStore((s) => s.status === "disconnected");
  const saved = useConnectionStore((s) => s.saved);

  const toggle = () => {
    if (!idle) return watchActions.disconnect();
    if (saved) return watchActions.connect(saved, "");
    watchService.openMainWindow();
  };

  return (
    <footer>
      <button
        onClick={toggle}
        title={!idle ? "Encerrar a conexão e apagar os logs" : saved ? "Conectar ao relógio e baixar os dados" : "Abrir o app para adicionar um relógio"}
      >
        {idle ? "Sincronizar" : "Desconectar"}
      </button>
      <button title="Abrir a janela principal do app" onClick={() => watchService.openMainWindow()}>
        Abrir o MiBridge
      </button>
    </footer>
  );
}
