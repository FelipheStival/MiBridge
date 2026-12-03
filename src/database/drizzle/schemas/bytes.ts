import { customType } from "drizzle-orm/sqlite-core";

/**
 * Coluna binária. O `blob` do Drizzle usa `Buffer`, que não existe na webview; entre o Rust e a
 * interface os bytes viajam como lista de números.
 */
export const bytes = customType<{ data: Uint8Array; driverData: number[] }>({
  dataType: () => "blob",
  toDriver: (value) => Array.from(value),
  fromDriver: (value) => Uint8Array.from(value),
});
