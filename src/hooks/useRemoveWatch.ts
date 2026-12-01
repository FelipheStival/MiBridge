import { disconnectWatch, eraseWatchData, forgetKey, getSavedWatch } from "../services/watch";
import { useConnectionStore } from "../stores/connectionStore";
import { useUiStore } from "../stores/uiStore";
import { useWatchStore } from "../stores/watchStore";
import { useXiaomiStore } from "../stores/xiaomiStore";
import type { Device } from "../types/watch";

/**
 * Takes a watch off the app: closes its connection, permanently deletes its history, logs
 * and notifications, then its key. Alarm rules and the macOS pairing stay.
 */
export async function removeWatch(device: Device): Promise<void> {
  const { saved, target } = useConnectionStore.getState();
  const inUse = (target ?? saved)?.address === device.address;
  try {
    if (inUse && useWatchStore.getState().status !== "disconnected") await disconnectWatch();
    if (saved?.address === device.address) {
      // data first: if it fails the watch stays, and removing can be tried again
      await eraseWatchData();
      await forgetKey();
      useXiaomiStore.setState({ fetched: [], error: "" });
    }
    useConnectionStore.setState({
      saved: await getSavedWatch(),
      target: target?.address === device.address ? null : target,
      key: "",
      selected: "",
    });
    if (inUse) useWatchStore.getState().forget();
    useUiStore.getState().go("home");
  } catch (error) {
    useWatchStore.getState().fail(String(error));
  }
}
