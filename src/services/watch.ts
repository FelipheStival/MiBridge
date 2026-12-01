import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { WatchEvent } from "../types/events";
import type { SavedWatch } from "../types/watch";

export const onWatchEvent = (handler: (event: WatchEvent) => void) =>
  listen<WatchEvent>("relogio", (e) => handler(e.payload));

export const listDevices = () => invoke<void>("list_devices");
export const scanDevices = () => invoke<void>("scan");
export const showSavedHistory = () => invoke<void>("show_saved");
export const connectWatch = (address: string, name: string, key: string) =>
  invoke<void>("connect", { address, name, key });
export const disconnectWatch = () => invoke<void>("disconnect");
/** Reconecta para buscar o que há de novo, sem limpar a tela. */
export const refreshWatch = () => invoke<void>("refresh_watch");
export const getSavedWatch = () => invoke<SavedWatch>("saved_watch");
export const forgetKey = () => invoke<void>("forget_key");
export const eraseWatchData = () => invoke<void>("erase_watch_data");
export const openMainWindow = () => invoke<void>("open_main");
/** A chave salva foi apagada, em qualquer das janelas. */
export const onWatchRemoved = (handler: () => void) => listen("relogio-removido", handler);
