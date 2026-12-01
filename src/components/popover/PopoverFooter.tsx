import { watchActions } from "../../hooks/useWatch";
import { openMainWindow } from "../../services/watch";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watchStore";

export function PopoverFooter() {
  const idle = useWatchStore((s) => s.status === "disconnected");
  const saved = useConnectionStore((s) => s.saved);

  const toggle = () => {
    if (!idle) return watchActions.disconnect();
    if (saved) return watchActions.connect(saved, "");
    openMainWindow();
  };

  return (
    <footer>
      <button
        onClick={toggle}
        title={!idle ? "Encerrar a conexão e apagar os logs e o histórico com mais de 7 dias" : saved ? "Conectar ao relógio e baixar os dados" : "Abrir o app para adicionar um relógio"}
      >
        {idle ? "Sincronizar" : "Desconectar"}
      </button>
      <button title="Abrir a janela principal do app" onClick={openMainWindow}>
        Abrir o MiBridge
      </button>
    </footer>
  );
}
