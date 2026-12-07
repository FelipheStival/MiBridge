import type { Backup } from "../../types/backup";

type Check = (value: unknown) => boolean;

const text: Check = (v) => typeof v === "string";
const number: Check = (v) => typeof v === "number" && Number.isFinite(v);
const maybe: Check = (v) => v === null || number(v);
const base64: Check = (v) => typeof v === "string" && v.length % 4 === 0 && /^[A-Za-z0-9+/]*={0,2}$/.test(v);
const list = (item: Check): Check => (v) => Array.isArray(v) && v.every(item);
const shape = (fields: Record<string, Check>): Check => (v) =>
  typeof v === "object" && v !== null && Object.entries(fields).every(([name, check]) => check((v as Record<string, unknown>)[name]));
const oneOf = (...options: unknown[]): Check => (v) => options.includes(v);

const METRIC = oneOf("heartRate", "spo2", "stress", "steps", "calories", "sleep", "battery");
const SUMMARY = shape({ sportCode: number, activeSeconds: number, calories: number, caloriesTotal: number, heartAvg: number, heartMax: number, heartMin: number });
const STAGE: Check = (v) => Array.isArray(v) && v.length === 2 && v.every(number);

const BACKUP = shape({
  createdAt: number,
  watches: list(shape({ address: text, name: text })),
  files: list(shape({ watch: text, fileId: base64, recordedAt: number, content: base64, receivedAt: number })),
  days: list(shape({ watch: text, recordedAt: number, steps: maybe, activeCalories: maybe, calories: maybe, standingHours: maybe, heartResting: maybe, heartMin: maybe, heartMax: maybe, heartAvg: maybe, stressAvg: maybe, spo2Avg: maybe })),
  nights: list(shape({ watch: text, start: number, end: number, total: maybe, awake: maybe, light: maybe, rem: maybe, deep: maybe, stages: list(STAGE) })),
  spo2: list(shape({ watch: text, recordedAt: number, value: number })),
  workouts: list(shape({ watch: text, start: number, end: number, sport: number, heart: (v) => v === null || base64(v), summary: (v) => v === null || SUMMARY(v) })),
  faces: list(shape({ id: text, name: text, createdAt: number, bin: base64, preview: base64 })),
  alarms: shape({
    rules: list(shape({ id: text, metric: METRIC, op: oneOf("above", "below"), threshold: number, intervalMinutes: number, enabled: oneOf(true, false) })),
    history: list(shape({ id: text, ruleId: text, metric: METRIC, message: text, timestamp: number })),
  }),
});

const NOT_A_BACKUP = "Este arquivo não é um backup do MiBridge.";

export class BackupHelper {
  /**
   * Lê o texto de um `.mibridge`. Confere tudo antes, para não gravar um arquivo pela metade.
   *
   * @throws se não é um backup, é de uma versão mais nova ou está estragado.
   */
  parse(content: string): Backup {
    let data: Partial<Backup> | null;
    try {
      data = JSON.parse(content);
    } catch {
      throw new Error(NOT_A_BACKUP);
    }
    if (data?.app !== "MiBridge") throw new Error(NOT_A_BACKUP);
    if (data.version !== 1) throw new Error("Este backup é de uma versão mais nova do MiBridge. Atualize o app para restaurá-lo.");
    if (!BACKUP(data) || !this.watchesKnown(data as Backup)) throw new Error("O arquivo de backup está estragado: nada foi restaurado.");
    return data as Backup;
  }

  /**
   * Todo registro precisa apontar para um relógio listado no próprio arquivo.
   */
  private watchesKnown({ watches, files, days, nights, spo2, workouts }: Backup) {
    const known = new Set(watches.map((w) => w.address));
    return [files, days, nights, spo2, workouts].every((rows: { watch: string }[]) => rows.every((r) => known.has(r.watch)));
  }

  /**
   * Bytes em texto base64.
   */
  toBase64(bytes: Uint8Array) {
    return btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(""));
  }

  /**
   * O contrário de `toBase64`.
   */
  fromBase64(content: string) {
    return Uint8Array.from(atob(content), (c) => c.charCodeAt(0));
  }

  /**
   * Data e hora do Mac para o nome do arquivo: "2026-12-03-090507".
   */
  stamp(date: Date) {
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}-${pad(date.getHours())}${pad(date.getMinutes())}${pad(date.getSeconds())}`;
  }
}

export const backupHelper = new BackupHelper();
