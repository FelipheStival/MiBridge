import { defineConfig } from "drizzle-kit";

// `npm run db:generate` cria a migração depois de mudar um schema; o app a aplica ao abrir
export default defineConfig({
  schema: "./src/database/drizzle/schemas/index.ts",
  out: "./src/database/drizzle/migrations",
  dialect: "sqlite",
});
