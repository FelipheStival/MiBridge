import { and, asc, count, eq, isNotNull } from "drizzle-orm";
import type { SQLiteTable } from "drizzle-orm/sqlite-core";
import { backupHelper } from "../../../helpers/backup/backup.helper";
import type { Backup, Restored } from "../../../types/backup";
import { db } from "../../drizzle/connection/connection";
import { activityFiles, dailySummaries, sleepNights, sleepStages, spo2Readings, watches, watchFaces, workouts } from "../../drizzle/schemas";
import { ActivityRepository } from "../activity/activity.repository";

export class BackupRepository {
	private activity = new ActivityRepository();

	/**
	 * Tudo o que está no banco. Os alarmes ficam fora dele: quem chama os acrescenta.
	 *
	 * @param createdAt em segundos Unix.
	 */
	async read(createdAt: number): Promise<Backup> {
		const owners = await db.select().from(watches).orderBy(asc(watches.address));
		const address = new Map(owners.map((w) => [w.id, w.address]));
		const files = await db.select().from(activityFiles).orderBy(asc(activityFiles.watch_id), asc(activityFiles.recorded_at), asc(activityFiles.file_id));
		const days = await db.select().from(dailySummaries).orderBy(asc(dailySummaries.watch_id), asc(dailySummaries.recorded_at));
		const nights = await db.select().from(sleepNights).orderBy(asc(sleepNights.watch_id), asc(sleepNights.started_at));
		const stages = await db.select().from(sleepStages).orderBy(asc(sleepStages.night_id), asc(sleepStages.position));
		const spo2 = await db.select().from(spo2Readings).orderBy(asc(spo2Readings.watch_id), asc(spo2Readings.recorded_at));
		const trainings = await db.select().from(workouts).orderBy(asc(workouts.watch_id), asc(workouts.started_at), asc(workouts.sport));
		const faces = await db.select().from(watchFaces).orderBy(asc(watchFaces.created_at), asc(watchFaces.id));

		return {
			app: "MiBridge",
			version: 1,
			createdAt,
			watches: owners.map((w) => ({ address: w.address, name: w.name })),
			files: files.map((f) => ({
				watch: address.get(f.watch_id)!,
				fileId: backupHelper.toBase64(f.file_id),
				recordedAt: f.recorded_at,
				content: backupHelper.toBase64(f.content),
				receivedAt: f.received_at,
			})),
			days: days.map((d) => ({
				watch: address.get(d.watch_id)!,
				recordedAt: d.recorded_at,
				steps: d.steps,
				activeCalories: d.active_calories,
				calories: d.calories,
				standingHours: d.standing_hours,
				heartResting: d.heart_resting,
				heartMin: d.heart_min,
				heartMax: d.heart_max,
				heartAvg: d.heart_avg,
				stressAvg: d.stress_avg,
				spo2Avg: d.spo2_avg,
			})),
			nights: nights.map((n) => ({
				watch: address.get(n.watch_id)!,
				start: n.started_at,
				end: n.ended_at,
				total: n.total_minutes,
				awake: n.awake_minutes,
				light: n.light_minutes,
				rem: n.rem_minutes,
				deep: n.deep_minutes,
				stages: stages.filter((s) => s.night_id === n.id).map((s): [number, number] => [s.stage, s.minutes]),
			})),
			spo2: spo2.map((r) => ({ watch: address.get(r.watch_id)!, recordedAt: r.recorded_at, value: r.value })),
			workouts: trainings.map((w) => ({
				watch: address.get(w.watch_id)!,
				start: w.started_at,
				end: w.ended_at,
				sport: w.sport,
				heart: w.heart_per_second ? backupHelper.toBase64(w.heart_per_second) : null,
				summary:
					w.active_seconds === null
						? null
						: {
								sportCode: w.sport_code ?? 0,
								activeSeconds: w.active_seconds,
								calories: w.calories ?? 0,
								caloriesTotal: w.calories_total ?? 0,
								heartAvg: w.heart_avg ?? 0,
								heartMax: w.heart_max ?? 0,
								heartMin: w.heart_min ?? 0,
							},
			})),
			faces: faces.map((f) => ({ id: f.id, name: f.name, createdAt: f.created_at, bin: backupHelper.toBase64(f.bin), preview: backupHelper.toBase64(f.preview) })),
			alarms: { rules: [], history: [] },
		};
	}

	/**
	 * Junta o backup ao que já existe: acrescenta o que falta, sem apagar nem duplicar, com as
	 * mesmas regras de um arquivo que chega do relógio. Lê antes de escrever: chame pela
	 * `databaseQueue`. Se parar no meio, restaurar de novo completa.
	 *
	 * @returns quantos registros novos entraram.
	 */
	async restore(backup: Backup): Promise<Restored> {
		const before = await this.totals();
		for (const watch of backup.watches) await db.insert(watches).values(watch).onConflictDoNothing();
		const ids = new Map((await db.select().from(watches)).map((w) => [w.address, w.id]));

		for (const f of backup.files)
			await db
				.insert(activityFiles)
				.values({ watch_id: ids.get(f.watch)!, file_id: backupHelper.fromBase64(f.fileId), recorded_at: f.recordedAt, content: backupHelper.fromBase64(f.content), received_at: f.receivedAt })
				.onConflictDoNothing();
		for (const { watch, recordedAt, ...day } of backup.days) await this.activity.mergeData(watch, recordedAt, { kind: "day", ...day });
		for (const { watch, total, ...n } of backup.nights) {
			const night = { start: n.start, end: n.end, total: total ?? 0, awake: n.awake ?? 0, light: n.light ?? 0, rem: n.rem ?? 0, deep: n.deep ?? 0, stages: n.stages };
			await this.activity.mergeData(watch, n.end, {
				kind: "sleep",
				nights: total === null ? [] : [night],
				pending: total === null ? { start: n.start, end: n.end } : null,
			});
		}
		for (const r of backup.spo2)
			await db.insert(spo2Readings).values({ watch_id: ids.get(r.watch)!, recorded_at: r.recordedAt, value: r.value }).onConflictDoNothing();
		for (const w of backup.workouts) await this.restoreWorkout(ids.get(w.watch)!, w);
		for (const f of backup.faces)
			await db
				.insert(watchFaces)
				.values({ id: f.id, name: f.name, created_at: f.createdAt, bin: backupHelper.fromBase64(f.bin), preview: backupHelper.fromBase64(f.preview) })
				.onConflictDoNothing();

		const after = await this.totals();
		return {
			days: after.days - before.days,
			nights: after.nights - before.nights,
			spo2: after.spo2 - before.spo2,
			workouts: after.workouts - before.workouts,
			faces: after.faces - before.faces,
		};
	}

	/**
	 * Os detalhes mais longos vencem; o resumo só entra onde ainda não há um.
	 */
	private async restoreWorkout(watchId: number, { watch, start, end, sport, heart, summary }: Backup["workouts"][number]) {
		if (heart !== null) await this.activity.mergeData(watch, start, { kind: "workout", start, end, sport, heart: Array.from(backupHelper.fromBase64(heart)) });
		if (!summary) return;
		const [known] = await db
			.select({ seconds: workouts.active_seconds })
			.from(workouts)
			.where(and(eq(workouts.watch_id, watchId), eq(workouts.started_at, start), eq(workouts.sport, sport)));
		if (known && known.seconds !== null) return;
		await this.activity.mergeData(watch, start, { kind: "workoutSummary", start, end, sport, ...summary });
	}

	/**
	 * Quantos registros há de cada coisa que o usuário reconhece.
	 */
	private async totals(): Promise<Restored> {
		const total = async (table: SQLiteTable) => (await db.select({ n: count() }).from(table))[0].n;
		const [nights] = await db.select({ n: count() }).from(sleepNights).where(isNotNull(sleepNights.total_minutes));
		return {
			days: await total(dailySummaries),
			nights: nights.n,
			spo2: await total(spo2Readings),
			workouts: await total(workouts),
			faces: await total(watchFaces),
		};
	}
}
