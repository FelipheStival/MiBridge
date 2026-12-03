import type { SavedFace } from "../../types/watch";

export class FaceLibraryHelper {
  /**
   * A miniatura de um mostrador do relógio, se ele foi desenhado aqui (o id é o mesmo).
   */
  previewOf(id: string, saved: SavedFace[]): string | null {
    return saved.find((s) => s.id === id)?.preview ?? null;
  }

  /**
   * Quando o mostrador foi criado, em português (ex.: "2 de dez. de 2026").
   */
  createdLabel(createdAt: number): string {
    return new Date(createdAt * 1000).toLocaleDateString("pt-BR", { day: "numeric", month: "short", year: "numeric" });
  }
}

export const faceLibraryHelper = new FaceLibraryHelper();
