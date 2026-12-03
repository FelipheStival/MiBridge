import { eq } from "drizzle-orm";
import { db } from "../../drizzle/connection/connection";
import { watches } from "../../drizzle/schemas";

export class WatchRepository {
	/**
	 * Apaga o relógio; os dados dele vão junto (chaves estrangeiras em cascata).
	 */
	async deleteWatchData(address: string) {
		await db.delete(watches).where(eq(watches.address, address));
	}
}
