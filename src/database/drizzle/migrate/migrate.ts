import { databaseService } from "../../../services/database/database.service";

export type Migration = { tag: string; sql: string };

// os `.sql` do drizzle-kit entram no pacote da interface; o nome (0000_…) dá a ordem
const files = import.meta.glob<string>("../migrations/*.sql", { query: "?raw", import: "default", eager: true });
const bundled: Migration[] = Object.keys(files)
  .sort()
  .map((path) => ({ tag: path.slice(path.lastIndexOf("/") + 1, -".sql".length), sql: files[path] }));

const applied = async () => new Set((await databaseService.databaseQuery("SELECT tag FROM __migrations", [])).map(([tag]) => tag));

export async function migrate(migrations: Migration[] = bundled) {
  await databaseService.databaseQuery("CREATE TABLE IF NOT EXISTS __migrations (tag TEXT PRIMARY KEY)", []);
  const done = await applied();
  for (const { tag, sql } of migrations.filter((m) => !done.has(m.tag))) {
    const statements = sql
      .split("--> statement-breakpoint")
      .map((part) => ({ sql: part.trim(), params: [] as unknown[] }))
      .filter((s) => s.sql);
    try {
      await databaseService.databaseBatch([...statements, { sql: "INSERT INTO __migrations (tag) VALUES (?)", params: [tag] }]);
    } catch (error) {
      // outra chamada pode ter aplicado esta no meio do caminho
      if (!(await applied()).has(tag)) throw error;
    }
  }
}
