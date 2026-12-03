import { useEffect } from "react";
import { watchService } from "../../services/watch/watch.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watch/watchStore";

const refresh = () => watchService.getSavedWatch().then(useConnectionStore.getState().setSaved);

export function useSavedWatchSync() {
  const status = useWatchStore((s) => s.status);
  useEffect(() => void refresh(), [status]);
  // each window has its own state: the menu bar panel only learns of a removal from this
  useEffect(() => {
    const unlisten = watchService.onWatchRemoved(() => {
      useWatchStore.getState().forget();
      refresh();
    });
    return () => void unlisten.then((stop) => stop());
  }, []);
}

export const forgetSavedKey = () =>
  watchService.forgetKey()
    .catch((error) => useWatchStore.getState().fail(String(error)))
    .then(refresh);
