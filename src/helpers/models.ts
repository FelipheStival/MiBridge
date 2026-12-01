export type WatchModel = { id: string; name: string; pattern: RegExp };

const model = (name: string, pattern: string): WatchModel => ({
  id: name,
  name,
  pattern: new RegExp(`^${pattern} [0-9A-F]{4}$`, "i"),
});

/**
 * Xiaomi watches that Gadgetbridge connects over Bluetooth Classic, with the names they
 * advertise. Only the Redmi Watch 5 Lite has been tested with this app.
 */
export const MODELS: WatchModel[] = [
  model("Redmi Watch 5 Lite", "Redmi Watch 5 Lite"),
  model("Redmi Watch 5 Active", "Redmi Watch 5 Active"),
  model("Redmi Watch 5", "Redmi Watch 5"),
  model("Redmi Watch 4", "Redmi Watch 4"),
  model("Redmi Watch 6", "Redmi Watch 6( NFC)?"),
  model("Xiaomi Watch S3", "Xiaomi Watch S3( eSIM)?"),
  model("Xiaomi Watch S4", "Xiaomi Watch S4( eSIM)?"),
  model("Xiaomi Smart Band 9", "Xiaomi Smart Band 9"),
  model("Xiaomi Smart Band 9 Pro", "Xiaomi Smart Band 9 Pro"),
  model("Xiaomi Smart Band 10", "Xiaomi Smart Band 10"),
];

/** The advertised name without the four characters that identify the unit. */
export const displayName = (name: string) => name.replace(/ [0-9A-F]{4}$/i, "");
