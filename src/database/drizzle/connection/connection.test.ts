import { eq } from "drizzle-orm";
import { integer, sqliteTable, text } from "drizzle-orm/sqlite-core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { db } from "./connection";

const service = vi.hoisted(() => ({ query: vi.fn(), batch: vi.fn() }));
vi.mock("../../../services/database/database.service", () => ({ databaseService: { databaseQuery: service.query, databaseBatch: service.batch } }));

const items = sqliteTable("items", { id: integer("id").primaryKey(), name: text("name") });

describe("ligação do Drizzle com o banco no Rust", () => {
  beforeEach(() => vi.resetAllMocks());

  it("lê as linhas em lista, pela ordem das colunas", async () => {
    service.query.mockResolvedValue([[1, "a"], [2, "b"]]);
    expect(await db.select().from(items)).toEqual([{ id: 1, name: "a" }, { id: 2, name: "b" }]);
    expect(service.query).toHaveBeenCalledWith('select "id", "name" from "items"', []);
  });

  it("uma linha só: a primeira, ou nada", async () => {
    service.query.mockResolvedValueOnce([[1, "a"]]).mockResolvedValueOnce([]);
    const one = () => db.select().from(items).where(eq(items.id, 1)).get();
    expect(await one()).toEqual({ id: 1, name: "a" });
    expect(await one()).toBeUndefined();
  });

  it("um lote vai inteiro numa chamada só, para ser uma transação", async () => {
    service.batch.mockResolvedValue([[], [[1, "a"]], [[1, "a"]]]);
    const [, all, one] = await db.batch([
      db.insert(items).values({ id: 1, name: "a" }),
      db.select().from(items),
      db.select().from(items).where(eq(items.id, 1)).limit(1),
    ]);
    expect(all).toEqual([{ id: 1, name: "a" }]);
    expect(one).toEqual([{ id: 1, name: "a" }]);
    expect(service.query).not.toHaveBeenCalled();
    expect(service.batch).toHaveBeenCalledTimes(1);
    expect(service.batch.mock.calls[0][0]).toHaveLength(3);
    expect(service.batch.mock.calls[0][0][0]).toEqual({ sql: 'insert into "items" ("id", "name") values (?, ?)', params: [1, "a"] });
  });
});
