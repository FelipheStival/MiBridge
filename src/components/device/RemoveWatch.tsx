import { useState } from "react";
import { removeWatch } from "../../hooks/watch/useRemoveWatch";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { Device } from "../../types/watch";

export function RemoveWatch({ device }: { device: Device }) {
  const [asking, setAsking] = useState(false);
  const status = useWatchStore((s) => s.status);
  // removing halfway through a connection could save the key again
  const connecting = status !== "disconnected" && status !== "authenticated" && status !== "collecting";

  if (!asking)
    return (
      <button className="remove" title="Tirar este relógio do app e apagar os dados dele" disabled={connecting} onClick={() => setAsking(true)}>
        Remover
      </button>
    );
  return (
    <div className="panel confirm" role="alertdialog" aria-label="Remover relógio">
      <p>
        Remover <b>{device.name}</b>? A chave, o histórico baixado, os registros e as notificações serão apagados deste
        Mac, <b>sem volta</b>. Para conectar de novo, será preciso obter a chave outra vez. Os alarmes cadastrados e o
        pareamento no macOS continuam.
      </p>
      <div className="row">
        <button className="danger" title="Apagar de vez a chave e os dados deste relógio" disabled={connecting} onClick={() => removeWatch(device)}>
          Remover relógio
        </button>
        <button onClick={() => setAsking(false)}>Cancelar</button>
      </div>
    </div>
  );
}
