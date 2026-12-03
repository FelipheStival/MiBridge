import { DatabaseSync } from "node:sqlite";
import type { Rows, Statement } from "../../services/database/database.service";

let database = open();

function open() {
  const fresh = new DatabaseSync(":memory:");
  fresh.exec("PRAGMA foreign_keys = ON");
  return fresh;
}

export const reset = () => void (database = open());

function run(sql: string, params: unknown[]): Rows {
  const statement = database.prepare(sql);
  statement.setReturnArrays(true);
  // como no Rust: lista de números é binário, na ida e na volta
  const values = params.map((p) => (Array.isArray(p) ? Uint8Array.from(p) : typeof p === "boolean" ? Number(p) : p));
  return (statement.all(...values) as unknown[][]).map((row) => row.map((v) => (v instanceof Uint8Array ? Array.from(v) : v)));
}

export const databaseService = {
  databaseQuery: async (sql: string, params: unknown[]) => run(sql, params),
  databaseBatch: async (statements: Statement[]) => {
    database.exec("BEGIN");
    try {
      const results = statements.map((s) => run(s.sql, s.params));
      database.exec("COMMIT");
      return results;
    } catch (error) {
      database.exec("ROLLBACK");
      throw error;
    }
  },
};
