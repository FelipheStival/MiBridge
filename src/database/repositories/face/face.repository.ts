import { asc, desc, eq, inArray } from "drizzle-orm";
import type { FaceFile } from "../../../types/export";
import type { SavedFace } from "../../../types/watch";
import { db } from "../../drizzle/connection/connection";
import { watchFaces } from "../../drizzle/schemas";

const base64 = (bytes: Uint8Array) => btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(""));
const fromBase64 = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

export class FaceRepository {
	/**
	 * O mais novo primeiro, com a miniatura pronta para a tela. O `.bin` só é lido na hora
	 * de enviar.
	 */
	async listFaces(): Promise<SavedFace[]> {
		const rows = await db
			.select({ id: watchFaces.id, name: watchFaces.name, createdAt: watchFaces.created_at, preview: watchFaces.preview })
			.from(watchFaces)
			.orderBy(desc(watchFaces.created_at), asc(watchFaces.id));
		return rows.map((f) => ({ ...f, preview: `data:image/png;base64,${base64(f.preview)}` }));
	}

	/**
	 * Guarda ou atualiza; salvar de novo o mesmo id mantém a data de criação.
	 *
	 * @param now em segundos Unix.
	 */
	async saveFace(face: { id: string; name: string; bin: number[]; previewPng: string }, now: number) {
		const content = { name: face.name.trim(), bin: Uint8Array.from(face.bin), preview: fromBase64(face.previewPng) };
		await db
			.insert(watchFaces)
			.values({ id: face.id, created_at: now, ...content })
			.onConflictDoUpdate({ target: watchFaces.id, set: content });
	}

	/**
	 * Exclui um mostrador guardado.
	 */
	async deleteFace(id: string) {
		await db.delete(watchFaces).where(eq(watchFaces.id, id));
	}

	/**
	 * O `.bin` de um mostrador, para enviar ao relógio.
	 *
	 * @throws se ele não está mais salvo.
	 */
	async faceBin(id: string): Promise<number[]> {
		const [face] = await db.select({ bin: watchFaces.bin }).from(watchFaces).where(eq(watchFaces.id, id));
		if (!face) throw new Error("Esse mostrador não está mais salvo.");
		return Array.from(face.bin);
	}

	/**
	 * Traz os que estavam em pastas. Só volta sem erro se todos estiverem mesmo no banco.
	 */
	async importFaces(faces: FaceFile[]) {
		if (!faces.length) return;
		for (const f of faces) {
			await db
				.insert(watchFaces)
				.values({ id: f.id, name: f.name, created_at: f.createdAt, bin: Uint8Array.from(f.bin), preview: Uint8Array.from(f.preview) })
				.onConflictDoNothing();
		}
		const ids = faces.map((f) => f.id);
		const stored = await db.select({ id: watchFaces.id }).from(watchFaces).where(inArray(watchFaces.id, ids));
		if (stored.length !== new Set(ids).size) throw new Error("Nem todos os mostradores entraram no banco.");
	}
}
