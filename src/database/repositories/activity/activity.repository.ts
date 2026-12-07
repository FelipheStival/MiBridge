/**
 * Grava no banco um arquivo do relógio. Vários arquivos falam do mesmo dia, noite ou treino, e as
 * regras são as da tela (`watchStore`). Lê antes de escrever: chame pela `databaseQueue`.
 */
import { and, eq, gt, gte, isNotNull, isNull, lt, lte, sql } from "drizzle-orm";
import type { BatchItem } from "drizzle-orm/batch";
import type { ActivityData, ActivityFile } from "../../../types/export";
import type { Device } from "../../../types/watch";
import { db } from "../../drizzle/connection/connection";
import { activityFiles, dailySummaries, sleepNights, sleepStages, spo2Readings, watches, workouts } from "../../drizzle/schemas";

type Of<K extends ActivityData["kind"]> = Extract<ActivityData, { kind: K }>;
type Statement = BatchItem<"sqlite">;
type WatchId = ReturnType<typeof sql<number>>;

const bytes = (list: number[]) => Uint8Array.from(list);

export class ActivityRepository {
	/**
	 * Grava o original e o que se leu dele, tudo numa transação.
	 * Receber de novo o mesmo arquivo não duplica.
	 */
	async saveActivityFile(watch: Device, file: ActivityFile) {
		const watch_id = sql<number>`(select id from watches where address = ${watch.address})`;
		const original = { content: bytes(file.content), received_at: file.receivedAt };
		await db.batch([
			db.insert(watches).values({ address: watch.address, name: watch.name }).onConflictDoUpdate({ target: watches.address, set: { name: watch.name } }),
			db
				.insert(activityFiles)
				.values({ watch_id, file_id: bytes(file.fileId), recorded_at: file.recordedAt, ...original })
				.onConflictDoUpdate({ target: [activityFiles.watch_id, activityFiles.file_id], set: original }),
			...(await this.derived(watch_id, file)),
		]);
	}

	/**
	 * Junta dados já lidos (de um backup) pelas mesmas regras, sem o arquivo original.
	 * O relógio já precisa estar no banco. Lê antes de escrever: chame pela `databaseQueue`.
	 */
	async mergeData(address: string, recordedAt: number, data: ActivityData) {
		const watch_id = sql<number>`(select id from watches where address = ${address})`;
		const [first, ...rest] = await this.derived(watch_id, { data, recordedAt });
		if (first) await db.batch([first, ...rest]);
	}

	/**
	 * Os comandos para o que se leu do arquivo, conforme o tipo dele.
	 */
	private async derived(watch_id: WatchId, { data, recordedAt }: Pick<ActivityFile, "data" | "recordedAt">): Promise<Statement[]> {
		if (data.kind === "day") return this.day(watch_id, recordedAt, data);
		if (data.kind === "sleep") return this.sleep(watch_id, data);
		if (data.kind === "workout") return this.workout(watch_id, data);
		if (data.kind === "workoutSummary") return this.workoutSummary(watch_id, data);
		if (data.kind === "spo2")
			return data.readings.map(([recorded_at, value]) =>
				db
					.insert(spo2Readings)
					.values({ watch_id, recorded_at, value })
					.onConflictDoUpdate({ target: [spo2Readings.watch_id, spo2Readings.recorded_at], set: { value } }),
			);
		return [];
	}

	/**
	 * Um resumo por data: o mais novo.
	 */
	private async day(watch_id: WatchId, recorded_at: number, data: Of<"day">): Promise<Statement[]> {
		const [start, end] = this.dayBounds(recorded_at);
		const mine = eq(dailySummaries.watch_id, watch_id);
		const newer = await db
			.select({ at: dailySummaries.recorded_at })
			.from(dailySummaries)
			.where(and(mine, gt(dailySummaries.recorded_at, recorded_at), lt(dailySummaries.recorded_at, end)));
		if (newer.length) return [];
		return [
			db.delete(dailySummaries).where(and(mine, gte(dailySummaries.recorded_at, start), lte(dailySummaries.recorded_at, recorded_at))),
			db.insert(dailySummaries).values({
				watch_id,
				recorded_at,
				steps: data.steps,
				active_calories: data.activeCalories,
				calories: data.calories,
				standing_hours: data.standingHours,
				heart_resting: data.heartResting,
				heart_min: data.heartMin,
				heart_max: data.heartMax,
				heart_avg: data.heartAvg,
				stress_avg: data.stressAvg,
				spo2_avg: data.spo2Avg,
			}),
		];
	}

	/**
	 * Uma noite por início, a mais completa; a não calculada some quando uma completa
	 * cobre o horário.
	 */
	private async sleep(watch_id: WatchId, { nights, pending }: Of<"sleep">): Promise<Statement[]> {
		const mine = eq(sleepNights.watch_id, watch_id);
		const statements: Statement[] = [];
		for (const night of nights) {
			statements.push(db.delete(sleepNights).where(and(mine, isNull(sleepNights.total_minutes), lte(sleepNights.started_at, night.end), gte(sleepNights.ended_at, night.start))));
			const same = and(mine, eq(sleepNights.started_at, night.start));
			const [known] = await db.select({ total: sleepNights.total_minutes }).from(sleepNights).where(same);
			if (known && known.total !== null && known.total >= night.total) continue;
			const night_id = sql<number>`(select id from sleep_nights where watch_id = ${watch_id} and started_at = ${night.start})`;
			statements.push(
				// as fases saem junto, em cascata
				db.delete(sleepNights).where(same),
				db.insert(sleepNights).values({
					watch_id,
					started_at: night.start,
					ended_at: night.end,
					total_minutes: night.total,
					awake_minutes: night.awake,
					light_minutes: night.light,
					rem_minutes: night.rem,
					deep_minutes: night.deep,
				}),
				...night.stages.map(([stage, minutes], position) => db.insert(sleepStages).values({ night_id, position, stage, minutes })),
			);
		}
		if (pending) {
			const covering = await db
				.select({ id: sleepNights.id })
				.from(sleepNights)
				.where(and(mine, isNotNull(sleepNights.total_minutes), lte(sleepNights.started_at, pending.end), gte(sleepNights.ended_at, pending.start)));
			if (!covering.length) statements.push(db.insert(sleepNights).values({ watch_id, started_at: pending.start, ended_at: pending.end }).onConflictDoNothing());
		}
		return statements;
	}

	/**
	 * Os detalhes do treino: ficam os mais longos.
	 */
	private async workout(watch_id: WatchId, data: Of<"workout">): Promise<Statement[]> {
		const [known] = await db
			.select({ heart: workouts.heart_per_second })
			.from(workouts)
			.where(and(eq(workouts.watch_id, watch_id), eq(workouts.started_at, data.start), eq(workouts.sport, data.sport)));
		if ((known?.heart?.length ?? -1) >= data.heart.length) return [];
		const details = { ended_at: data.end, heart_per_second: bytes(data.heart) };
		return [
			db
				.insert(workouts)
				.values({ watch_id, started_at: data.start, sport: data.sport, ...details })
				.onConflictDoUpdate({ target: [workouts.watch_id, workouts.started_at, workouts.sport], set: details }),
		];
	}

	/**
	 * O resumo completa o mesmo treino dos detalhes, em qualquer ordem.
	 */
	private workoutSummary(watch_id: WatchId, data: Of<"workoutSummary">): Statement[] {
		const summary = {
			sport_code: data.sportCode,
			active_seconds: data.activeSeconds,
			calories: data.calories,
			calories_total: data.caloriesTotal,
			heart_avg: data.heartAvg,
			heart_max: data.heartMax,
			heart_min: data.heartMin,
		};
		return [
			db
				.insert(workouts)
				.values({ watch_id, started_at: data.start, ended_at: data.end, sport: data.sport, ...summary })
				.onConflictDoUpdate({ target: [workouts.watch_id, workouts.started_at, workouts.sport], set: summary }),
		];
	}

	/**
	 * Do começo deste dia ao começo do próximo, no fuso do Mac.
	 */
	private dayBounds(seconds: number) {
		const date = new Date(seconds * 1000);
		date.setHours(0, 0, 0, 0);
		const start = date.getTime() / 1000;
		date.setDate(date.getDate() + 1);
		return [start, date.getTime() / 1000] as const;
	}
}
