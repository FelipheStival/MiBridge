import { useEffect } from "react";
import { useSelectedWatch } from "../../hooks/watch/useSelectedWatch";
import { watchActions } from "../../hooks/watch/useWatch";
import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import { DevicePicker } from "./DevicePicker";

export function ConnectStep() {
  const scanning = useWatchStore((s) => s.scanning);
  const busy = useWatchStore((s) => s.status !== "disconnected");
  const { key, showAll, setSelected, setShowAll } = useConnectionStore();
  const { watches, chosen, hasSavedKey, hasFetchedKey } = useSelectedWatch();
  const go = useUiStore((s) => s.go);
  const hasKey = !!key.trim() || hasSavedKey || hasFetchedKey;

  // search as soon as the step opens
  useEffect(() => void (busy || watchActions.scan()), []);

  const connect = () => {
    watchActions.connect(chosen!, key);
    go("device");
  };

  return (
    <>
      <p className="lead">Desligue o Bluetooth do celular e deixe o relógio perto do Mac.</p>
      <div className="panel">
        <DevicePicker watches={watches} chosen={chosen} scanning={scanning} busy={busy} onSelect={setSelected} onScan={watchActions.scan} />
        <label className="check">
          <input type="checkbox" checked={showAll} onChange={(e) => setShowAll(e.target.checked)} />
          Mostrar todos os aparelhos Bluetooth
        </label>
        {chosen && !hasKey && <p className="muted">Falta a chave deste relógio: volte ao passo anterior.</p>}
      </div>
      <button className="primary" title="Conectar ao relógio escolhido e baixar os dados" disabled={!chosen || !hasKey || busy} onClick={connect}>
        Conectar e sincronizar
      </button>
      {busy && <p className="muted">Há uma conexão ativa. Desconecte o relógio atual antes.</p>}
    </>
  );
}
