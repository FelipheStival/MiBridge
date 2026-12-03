import { drizzle } from "drizzle-orm/sqlite-proxy";
import { databaseService, type Rows } from "../../../services/database/database.service";

// para uma linha só, o Drizzle espera a própria linha (ou `undefined`), não uma lista
const answer = (rows: Rows, method: string) => ({ rows: (method === "get" ? rows[0] : rows) as unknown[] });

/**
 * O banco do app, executado no Rust (`database.rs`).
 *
 * Para gravar várias coisas de uma vez use `db.batch([...])`: é uma transação de verdade.
 * `db.transaction()` não funciona aqui (o Rust recusa o `BEGIN` solto).
 * Dentro de um lote, não use `db.get(sql...)`: o Drizzle lê essa resposta de outro jeito.
 */
export const db = drizzle(
  async (sql, params, method) => answer(await databaseService.databaseQuery(sql, params), method),
  async (queries) => {
    const results = await databaseService.databaseBatch(queries.map(({ sql, params }) => ({ sql, params })));
    return results.map((rows, i) => answer(rows, queries[i].method));
  },
);
