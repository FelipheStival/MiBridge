import type { Upload } from "../../types/watch";

export type FaceFile = { id: string; name: string };

const MAGIC = [0x5a, 0xa5, 0x34, 0x12];
const ID_AT = 0x28;
const NAME_AT = 0x68;
const MIN_SIZE = 0x250;

export class WatchfaceHelper {
  /**
   * Um campo de texto do arquivo, até o primeiro zero.
   */
  private text(bytes: Uint8Array, at: number, length: number) {
    const field = bytes.subarray(at, at + length);
    const end = field.indexOf(0);
    return new TextDecoder().decode(end < 0 ? field : field.subarray(0, end));
  }

  /**
   * O id e o nome gravados no arquivo, ou `null` se ele não for um mostrador.
   */
  readFace(bytes: Uint8Array): FaceFile | null {
    if (bytes.length < MIN_SIZE || MAGIC.some((b, i) => bytes[i] !== b)) return null;
    const id = this.text(bytes, ID_AT, 12);
    if (!/^\d+$/.test(id)) return null;
    return { id, name: this.text(bytes, NAME_AT, 64) };
  }

  /**
   * O que a tela diz sobre o andamento do envio.
   */
  uploadLabel(upload: Upload): string {
    switch (upload.state) {
      case "sending":
        return `Enviando… ${upload.percent}%`;
      case "installed":
        return "Instalado no relógio.";
      case "unconfirmed":
        return upload.message ?? "Enviado, mas o relógio não confirmou.";
      case "failed":
        return upload.message ?? "O envio falhou.";
    }
  }
}

export const watchfaceHelper = new WatchfaceHelper();
