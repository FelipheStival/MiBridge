import { useEffect } from "react";
import { forgetKey, getSavedWatch, onWatchRemoved } from "../services/watch";
import { useConnectionStore } from "../stores/connectionStore";
import { useWatchStore } from "../stores/watchStore";

const refresh = () => getSavedWatch().then(useConnectionStore.getState().setSaved);

/** Keeps the saved watch up to date. Use once in each window. */
export function useSavedWatchSync() {
  const status = useWatchStore((s) => s.status);
  useEffect(() => void refresh(), [status]);
  // each window has its own state: the menu bar panel only learns of a removal from this
  useEffect(() => {
    const unlisten = onWatchRemoved(() => {
      useWatchStore.getState().forget();
      refresh();
    });
    return () => void unlisten.then((stop) => stop());
  }, []);
}

export const forgetSavedKey = () =>
  forgetKey()
    .catch((error) => useWatchStore.getState().fail(String(error)))
    .then(refresh);
