import { eq } from "drizzle-orm";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { databaseService, reset } from "../../testing/sqlite";
import { db } from "../connection/connection";
import { migrate } from "./migrate";
import { activityFiles, sleepNights, sleepStages, watches, watchFaces } from "../schemas";

vi.mock("../../../services/database/database.service", () => import("../../testing/sqlite"));

const tables = async () =>
  (await databaseService.databaseQuery("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '\\_\\_%' ESCAPE '\\' ORDER BY name", [])).map(([name]) => name);

describe("migrações", () => {
  beforeEach(reset);

  it("criam as tabelas", async () => {
    await migrate();
    expect(await tables()).toEqual(["activity_files", "daily_summaries", "sleep_nights", "sleep_stages", "spo2_readings", "watch_faces", "watches", "workouts"]);
  });

  it("rodar de novo, ou ao mesmo tempo, não repete nada", async () => {
    await Promise.all([migrate(), migrate()]);
    await migrate();
    expect(await databaseService.databaseQuery("SELECT count(*) FROM __migrations", [])).toEqual([[1]]);
  });

  it("uma migração que falha não deixa nada pela metade, e o erro aparece", async () => {
    const broken = [{ tag: "0000_ruim", sql: "CREATE TABLE a (x);\n--> statement-breakpoint\nCREATE TABLE a (x);" }];
    await expect(migrate(broken)).rejects.toThrow(/already exists/);
    expect(await tables()).toEqual([]);
    expect(await databaseService.databaseQuery("SELECT count(*) FROM __migrations", [])).toEqual([[0]]);
  });
});

describe("tabelas", () => {
  beforeEach(async () => {
    reset();
    await migrate();
    await db.insert(watches).values({ id: 1, address: "AA:BB:CC:00:12:34", name: "Relógio de teste" });
  });

  const bytes = Uint8Array.from([0, 127, 255]);

  it("guardam bytes e os devolvem iguais, sem duplicar o mesmo arquivo", async () => {
    const file = { watch_id: 1, file_id: Uint8Array.from([1, 2, 3, 4, 5, 6, 7]), recorded_at: 1_796_156_022, received_at: 1_796_156_030 };
    for (const content of [Uint8Array.from([9]), bytes]) {
      await db
        .insert(activityFiles)
        .values({ ...file, content })
        .onConflictDoUpdate({ target: [activityFiles.watch_id, activityFiles.file_id], set: { content } });
    }
    expect(await db.select().from(activityFiles)).toEqual([{ ...file, content: bytes }]);
    expect(await db.select().from(activityFiles).where(eq(activityFiles.file_id, file.file_id))).toHaveLength(1);
  });

  it("apagar o relógio leva os dados dele, e os mostradores ficam", async () => {
    await db.batch([
      db.insert(sleepNights).values({ id: 5, watch_id: 1, started_at: 100, ended_at: 200 }),
      db.insert(sleepStages).values({ night_id: 5, position: 0, stage: 1, minutes: 20 }),
      db.insert(watchFaces).values({ id: "990000000001", name: "Meu", created_at: 1, bin: bytes, preview: bytes }),
    ]);
    await db.delete(watches).where(eq(watches.id, 1));
    expect(await db.select().from(sleepNights)).toEqual([]);
    expect(await db.select().from(sleepStages)).toEqual([]);
    expect(await db.select().from(watchFaces)).toEqual([{ id: "990000000001", name: "Meu", created_at: 1, bin: bytes, preview: bytes, design: null }]);
  });
});
