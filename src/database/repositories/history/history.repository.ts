import { and, asc, desc, eq, gte, isNotNull } from "drizzle-orm";
import type { Known } from "../../../types/export";
import type { WatchEvent } from "../../../types/events";
import { db } from "../../drizzle/connection/connection";
import { dailySummaries, activityFiles, sleepNights, sleepStages, spo2Readings, watches, workouts } from "../../drizzle/schemas";

const SLEEP_FILE = 0b0_01000_00;
// o relógio só é perguntado pelos últimos 7 dias: o módulo não precisa saber dos arquivos mais antigos
const KNOWN_FOR = 30 * 24 * 60 * 60;

export class HistoryRepository {
	/**
	 * O histórico no formato dos eventos que o `watchStore` já sabe juntar.
	 * Não passa pelo Tauri: os alarmes não o tomam por leitura nova.
	 */
	async loadHistory(address: string): Promise<WatchEvent[]> {
		const [watch] = await db.select({ id: watches.id }).from(watches).where(eq(watches.address, address));
		if (!watch) return [];
		const days = await db.select().from(dailySummaries).where(eq(dailySummaries.watch_id, watch.id));
		const nights = await db.select().from(sleepNights).where(eq(sleepNights.watch_id, watch.id)).orderBy(asc(sleepNights.started_at));
		const stages = await db
			.select({ night_id: sleepStages.night_id, stage: sleepStages.stage, minutes: sleepStages.minutes })
			.from(sleepStages)
			.innerJoin(sleepNights, eq(sleepStages.night_id, sleepNights.id))
			.where(eq(sleepNights.watch_id, watch.id))
			.orderBy(asc(sleepStages.night_id), asc(sleepStages.position));
		const trainings = await db.select().from(workouts).where(eq(workouts.watch_id, watch.id));
		const spo2 = await db.select().from(spo2Readings).where(eq(spo2Readings.watch_id, watch.id));

		const events: WatchEvent[] = days.map((d) => ({
			kind: "day",
			timestamp: d.recorded_at,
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
		}));
		// as noites calculadas antes das pendentes: o store descarta a pendente já coberta
		for (const n of nights) {
			if (n.total_minutes === null) continue;
			events.push({
				kind: "sleep",
				start: n.started_at,
				end: n.ended_at,
				total: n.total_minutes,
				awake: n.awake_minutes ?? 0,
				light: n.light_minutes ?? 0,
				rem: n.rem_minutes ?? 0,
				deep: n.deep_minutes ?? 0,
				stages: stages.filter((s) => s.night_id === n.id).map((s) => [s.stage, s.minutes]),
			});
		}
		for (const n of nights) if (n.total_minutes === null) events.push({ kind: "sleepPending", start: n.started_at, end: n.ended_at });
		for (const w of trainings) {
			const where = { start: w.started_at, end: w.ended_at, sport: w.sport };
			if (w.heart_per_second) events.push({ kind: "workout", ...where, heart: Array.from(w.heart_per_second) });
			if (w.active_seconds !== null)
				events.push({
					kind: "workoutSummary",
					...where,
					sportCode: w.sport_code ?? 0,
					activeSeconds: w.active_seconds,
					calories: w.calories ?? 0,
					caloriesTotal: w.calories_total ?? 0,
					heartAvg: w.heart_avg ?? 0,
					heartMax: w.heart_max ?? 0,
					heartMin: w.heart_min ?? 0,
				});
		}
		for (const r of spo2) events.push({ kind: "spo2", timestamp: r.recorded_at, value: r.value });
		return events;
	}

	/**
	 * O que o módulo do Bluetooth precisa saber: ele não lê o banco nem guarda nada em disco.
	 */
	async loadKnown(address: string, now = Math.floor(Date.now() / 1000)): Promise<Known> {
		const [watch] = await db.select({ id: watches.id }).from(watches).where(eq(watches.address, address));
		if (!watch) return { files: [], hasSpo2: false, day: null, night: null };
		const files = await db
			.select()
			.from(activityFiles)
			.where(and(eq(activityFiles.watch_id, watch.id), gte(activityFiles.recorded_at, now - KNOWN_FOR)));
		const spo2 = await db.select({ at: spo2Readings.recorded_at }).from(spo2Readings).where(eq(spo2Readings.watch_id, watch.id)).limit(1);
		const [day] = await db
			.select({ at: dailySummaries.recorded_at, steps: dailySummaries.steps })
			.from(dailySummaries)
			.where(and(eq(dailySummaries.watch_id, watch.id), isNotNull(dailySummaries.steps)))
			.orderBy(desc(dailySummaries.recorded_at))
			.limit(1);
		const [night] = await db
			.select({ start: sleepNights.started_at, total: sleepNights.total_minutes })
			.from(sleepNights)
			.where(and(eq(sleepNights.watch_id, watch.id), isNotNull(sleepNights.total_minutes)))
			.orderBy(desc(sleepNights.started_at))
			.limit(1);
		return {
			files: files.map((f) => ({
				fileId: Array.from(f.file_id),
				receivedAt: f.received_at,
				night: f.file_id[6] === SLEEP_FILE ? Array.from(f.content) : null,
			})),
			hasSpo2: spo2.length > 0,
			day: day ? [day.at, day.steps!] : null,
			night: night ? [night.start, night.total!] : null,
		};
	}
}
