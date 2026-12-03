import { useEffect } from "react";
import { watchService } from "../../services/watch/watch.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { Device } from "../../types/watch";

const report = (request: Promise<unknown>) =>
  request.catch((error) => useWatchStore.getState().fail(String(error)));

export function useWatchEvents() {
  useEffect(() => {
    const unlisten = watchService.onWatchEvent(useWatchStore.getState().apply);
    unlisten.then(() => watchService.listDevices());
    return () => void unlisten.then((stop) => stop());
  }, []);
}

export const watchActions = {
  scan: () => {
    useWatchStore.getState().startScan();
    report(watchService.listDevices());
    report(watchService.scanDevices());
  },
  connect: (device: Device, key: string) => {
    useConnectionStore.getState().setTarget(device);
    report(watchService.connectWatch(device.address, device.name, key));
  },
  disconnect: () => report(watchService.disconnectWatch()),
};
