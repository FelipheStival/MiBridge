import type { Backup } from "../../types/backup";
import { workoutHelper } from "../workout/workout.helper";

type Cell = string | number | null;
export type Sheet = { name: "dias" | "sono" | "spo2" | "treinos"; content: string };

export class CsvHelper {
  /**
   * Uma planilha por assunto, só as que têm linhas.
   *
   * @param since em segundos Unix; `null` para o histórico inteiro.
   */
  sheets(data: Backup, since: number | null): Sheet[] {
    const names = new Map(data.watches.map((w) => [w.address, w.name]));
    const recent = <T>(rows: T[], when: (row: T) => number) =>
      rows.filter((r) => since === null || when(r) >= since).sort((a, b) => when(a) - when(b));
    const sheet = (name: Sheet["name"], header: string[], rows: Cell[][]): Sheet[] =>
      rows.length ? [{ name, content: this.table([header, ...rows]) }] : [];
    const calculated = data.nights.filter((n) => n.total !== null);

    return [
      ...sheet(
        "dias",
        ["data", "relogio", "passos", "calorias_ativas", "calorias", "horas_em_pe", "bpm_repouso", "bpm_min", "bpm_max", "bpm_medio", "estresse", "spo2_medio"],
        recent(data.days, (d) => d.recordedAt).map((d) => [this.day(d.recordedAt), names.get(d.watch)!, d.steps, d.activeCalories, d.calories, d.standingHours, d.heartResting, d.heartMin, d.heartMax, d.heartAvg, d.stressAvg, d.spo2Avg]),
      ),
      // a noite conta no dia em que se acordou, como na tela
      ...sheet(
        "sono",
        ["data", "relogio", "dormiu", "acordou", "total_min", "acordado_min", "leve_min", "rem_min", "profundo_min"],
        recent(calculated, (n) => n.end).map((n) => [this.day(n.end), names.get(n.watch)!, this.time(n.start), this.time(n.end), n.total, n.awake, n.light, n.rem, n.deep]),
      ),
      ...sheet(
        "spo2",
        ["data", "hora", "relogio", "spo2"],
        recent(data.spo2, (r) => r.recordedAt).map((r) => [this.day(r.recordedAt), this.time(r.recordedAt), names.get(r.watch)!, r.value]),
      ),
      ...sheet(
        "treinos",
        ["data", "inicio", "fim", "relogio", "esporte", "duracao_s", "calorias", "bpm_medio", "bpm_max", "bpm_min"],
        recent(data.workouts, (w) => w.start).map((w) => {
          const workout = { start: w.start, end: w.end, sport: w.sport, heart: [], summary: w.summary ? { start: w.start, end: w.end, sport: w.sport, ...w.summary } : undefined };
          const s = w.summary;
          return [this.day(w.start), this.time(w.start), this.time(w.end), names.get(w.watch)!, workoutHelper.workoutTitle(workout), s?.activeSeconds ?? w.end - w.start, s?.calories ?? null, s?.heartAvg ?? null, s?.heartMax ?? null, s?.heartMin ?? null];
        }),
      ),
    ];
  }

  /**
   * Separado por ";" e com BOM, como as planilhas em português esperam.
   */
  private table(rows: Cell[][]) {
    return `\uFEFF${rows.map((row) => row.map((cell) => this.cell(cell)).join(";")).join("\r\n")}\r\n`;
  }

  /**
   * Texto com cara de fórmula ganha um apóstrofo: o nome do relógio pode vir de um arquivo de fora.
   */
  private cell(value: Cell) {
    if (value === null) return "";
    if (typeof value === "number") return String(value);
    const safe = /^[=+\-@]/.test(value) ? `'${value}` : value;
    return /[;"\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
  }

  /**
   * "2026-12-03", no fuso do Mac.
   */
  private day(seconds: number) {
    const date = new Date(seconds * 1000);
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
  }

  /**
   * "09:05", no fuso do Mac.
   */
  private time(seconds: number) {
    const date = new Date(seconds * 1000);
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }
}

export const csvHelper = new CsvHelper();
