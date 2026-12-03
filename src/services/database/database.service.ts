import { invoke } from "@tauri-apps/api/core";

export type Statement = { sql: string; params: unknown[] };
export type Rows = unknown[][];

class DatabaseService {
	/**
	 * Executa um comando e devolve as linhas.
	 */
	databaseQuery(sql: string, params: unknown[]) {
		return invoke<Rows>("db_query", { sql, params });
	}

	/**
	 * Executa todos os comandos numa transação: ou todos valem, ou nenhum.
	 */
	databaseBatch(statements: Statement[]) {
		return invoke<Rows[]>("db_batch", { statements });
	}
}

export const databaseService = new DatabaseService();
