export type WatchModel = { id: string; name: string; pattern: RegExp };

export class ModelsHelper {
  /**
   * Um modelo e o padrão do nome que ele anuncia.
   */
  model(name: string, pattern: string): WatchModel {
    return {
      id: name,
      name,
      pattern: new RegExp(`^${pattern} [0-9A-F]{4}$`, "i"),
    };
  }

  /**
   * The advertised name without the four characters that identify the unit.
   */
  displayName(name: string) {
    return name.replace(/ [0-9A-F]{4}$/i, "");
  }

  /**
   * Se dá para criar e enviar mostradores: o formato do arquivo e o tamanho da tela só foram
   * conferidos no Redmi Watch 5 Lite.
   */
  supportsFaces(name: string) {
    return this.displayName(name).toLowerCase() === "redmi watch 5 lite";
  }
}

export const modelsHelper = new ModelsHelper();

/**
 * Xiaomi watches that Gadgetbridge connects over Bluetooth Classic, with the names they
 * advertise. Only the Redmi Watch 5 Lite has been tested with this app.
 */
export const MODELS: WatchModel[] = [
  modelsHelper.model("Redmi Watch 5 Lite", "Redmi Watch 5 Lite"),
  modelsHelper.model("Redmi Watch 5 Active", "Redmi Watch 5 Active"),
  modelsHelper.model("Redmi Watch 5", "Redmi Watch 5"),
  modelsHelper.model("Redmi Watch 4", "Redmi Watch 4"),
  modelsHelper.model("Redmi Watch 6", "Redmi Watch 6( NFC)?"),
  modelsHelper.model("Xiaomi Watch S3", "Xiaomi Watch S3( eSIM)?"),
  modelsHelper.model("Xiaomi Watch S4", "Xiaomi Watch S4( eSIM)?"),
  modelsHelper.model("Xiaomi Smart Band 9", "Xiaomi Smart Band 9"),
  modelsHelper.model("Xiaomi Smart Band 9 Pro", "Xiaomi Smart Band 9 Pro"),
  modelsHelper.model("Xiaomi Smart Band 10", "Xiaomi Smart Band 10"),
];
