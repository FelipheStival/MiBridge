import { useCallback, useEffect, useState } from "react";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { watchService } from "../../services/watch/watch.service";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { SavedFace } from "../../types/watch";

// as duas devolvem o que mostrar se falhar, ou `null`
export async function sendFace(face: SavedFace): Promise<string | null> {
  // já em "enviando", para o botão não aceitar um segundo clique enquanto o arquivo é lido
  useWatchStore.setState({ upload: { state: "sending", percent: 0, id: face.id, name: face.name, message: null } });
  try {
    await watchService.installWatchface(await repositories.faces.faceBin(face.id));
    return null;
  } catch (e) {
    useWatchStore.setState({ upload: null });
    return String(e);
  }
}

export async function removeFace(id: string): Promise<string | null> {
  try {
    await databaseQueue(() => repositories.faces.deleteFace(id));
    return null;
  } catch (e) {
    return String(e);
  }
}

export function useSavedFaces(revision = 0) {
  const [faces, setFaces] = useState<SavedFace[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const sending = useWatchStore((s) => s.upload?.state === "sending");
  const ready = useWatchStore((s) => s.status === "authenticated");

  const refresh = useCallback(() => databaseQueue(() => repositories.faces.listFaces()).then(setFaces).catch((e) => setError(String(e))), []);
  useEffect(() => void refresh(), [refresh, revision]);

  const send = async (face: SavedFace) => {
    setError(null);
    setError(await sendFace(face));
  };

  const remove = async (id: string) => {
    setError(null);
    const failed = await removeFace(id);
    if (failed) setError(failed);
    else await refresh();
  };

  return { faces, error, canSend: ready && !sending, send, remove };
}
