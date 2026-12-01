import { invoke } from "@tauri-apps/api/core";

/** Opens Xiaomi's login page; reuses the pending link, if any. */
export const openLogin = () => invoke<void>("xiaomi_open");
/** Resolves with the watch names once the user authorizes. Keys stay in Rust. */
export const waitLogin = () => invoke<string[]>("xiaomi_wait");
