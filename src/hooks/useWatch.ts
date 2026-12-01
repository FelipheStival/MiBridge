import { useEffect } from "react";
import * as watch from "../services/watch";
import { useConnectionStore } from "../stores/connectionStore";
import { useWatchStore } from "../stores/watchStore";
import type { Device } from "../types/watch";

const report = (request: Promise<unknown>) =>
  request.catch((error) => useWatchStore.getState().fail(String(error)));

/** Feeds the store with the events from Rust. Use once, in `App`. */
export function useWatchEvents() {
  useEffect(() => {
    const unlisten = watch.onWatchEvent(useWatchStore.getState().apply);
    unlisten.then(() => {
      watch.listDevices();
      watch.showSavedHistory();
    });
    return () => void unlisten.then((stop) => stop());
  }, []);
}

export const watchActions = {
  scan: () => {
    useWatchStore.getState().startScan();
    report(watch.listDevices());
    report(watch.scanDevices());
  },
  connect: (device: Device, key: string) => {
    useConnectionStore.getState().setTarget(device);
    report(watch.connectWatch(device.address, device.name, key));
  },
  disconnect: () => report(watch.disconnectWatch()),
  refresh: () => {
    useWatchStore.getState().startUpdate();
    report(watch.refreshWatch().catch((error) => {
      useWatchStore.getState().endUpdate("failed");
      throw error;
    }));
  },
};
