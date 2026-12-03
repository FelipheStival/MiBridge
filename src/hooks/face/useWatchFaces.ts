import { useEffect, useState } from "react";
import { watchService } from "../../services/watch/watch.service";
import { useWatchStore } from "../../stores/watch/watchStore";

// devolve o que mostrar se falhar, ou `null`
export async function deleteFromWatch(id: string): Promise<string | null> {
  try {
    await watchService.deleteWatchface(id);
    return null;
  } catch (e) {
    return String(e);
  }
}

export function useWatchFaces() {
  const status = useWatchStore((s) => s.status);
  const faces = useWatchStore((s) => s.faces);
  const installed = useWatchStore((s) => s.upload?.state === "installed");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const ready = status === "authenticated";

  const refresh = () => watchService.listWatchfaces().catch((e) => setError(String(e)));

  useEffect(() => {
    if (ready) void refresh();
  }, [ready, installed]);

  // a lista nova chegou: o que estava sendo apagado já saiu
  useEffect(() => setBusy(null), [faces]);

  const remove = async (id: string) => {
    setError(null);
    setBusy(id);
    const failed = await deleteFromWatch(id);
    if (!failed) return;
    // deu certo, o "Apagando…" fica até a lista nova chegar; falhou, volta já
    setBusy(null);
    setError(failed);
  };

  return { faces, ready, busy, error, remove, refresh };
}
