import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { watchService } from "../../services/watch/watch.service";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import { useXiaomiStore } from "../../stores/xiaomiStore";
import type { Device } from "../../types/watch";

/**
 * Takes a watch off the app: closes its connection, permanently deletes its history, logs
 * and notifications, then its key. Alarm rules and the macOS pairing stay.
 */
export async function removeWatch(device: Device): Promise<void> {
  const { saved, target } = useConnectionStore.getState();
  const inUse = (target ?? saved)?.address === device.address;
  try {
    if (inUse && useWatchStore.getState().status !== "disconnected") await watchService.disconnectWatch();
    if (saved?.address === device.address) {
      // data first: if it fails the watch stays, and removing can be tried again
      await watchService.eraseWatchData();
      // na fila: um arquivo ainda sendo gravado não pode recriar o relógio depois
      await databaseQueue(() => repositories.watch.deleteWatchData(device.address));
      await useAlarmStore.getState().clearHistory();
      await watchService.forgetKey();
      useXiaomiStore.setState({ fetched: [], error: "" });
    }
    useConnectionStore.setState({
      saved: await watchService.getSavedWatch(),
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
