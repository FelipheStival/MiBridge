import { useState } from "react";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { backupHelper } from "../../helpers/backup/backup.helper";
import { csvHelper } from "../../helpers/export/csv.helper";
import { filesService } from "../../services/files/files.service";
import { historyService } from "../../services/history/history.service";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import { tellModule } from "../database/useDatabase";

// na fila: um arquivo do relógio sendo gravado não pode ficar pela metade no que se lê
const readAll = () => databaseQueue(() => repositories.backup.read(Math.floor(Date.now() / 1000)));

// grava o backup em Downloads e devolve o nome do arquivo
export async function makeBackup() {
  const { rules, history } = useAlarmStore.getState();
  const content = JSON.stringify({ ...(await readAll()), alarms: { rules, history } });
  const name = `MiBridge-${backupHelper.stamp(new Date())}.mibridge`;
  await filesService.writeDownload(name, content);
  return name;
}

// junta um backup ao que já existe e devolve o que entrou de novo
export async function restoreBackup(content: string) {
  const backup = backupHelper.parse(content);
  const restored = await databaseQueue(() => repositories.backup.restore(backup));
  const alarms = await useAlarmStore.getState().merge(backup.alarms.rules, backup.alarms.history);
  await historyService.announceHistory();
  await databaseQueue(tellModule);
  return { ...restored, alarms };
}

// grava as planilhas em Downloads; `days` nulo é tudo. Devolve os nomes, vazio se não há nada no período
export async function exportSheets(days: number | null) {
  const since = days === null ? null : Math.floor(Date.now() / 1000) - days * 86400;
  const stamp = backupHelper.stamp(new Date());
  const names: string[] = [];
  for (const sheet of csvHelper.sheets(await readAll(), since)) {
    const name = `MiBridge-${stamp}-${sheet.name}.csv`;
    await filesService.writeDownload(name, sheet.content);
    names.push(name);
  }
  return names;
}

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

export function useDataTransfer() {
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const run = async (task: () => Promise<string>) => {
    setBusy(true);
    setMessage(null);
    setError(null);
    try {
      setMessage(await task());
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return {
    busy,
    message,
    error,
    backup: () => run(async () => `Backup salvo em Downloads: ${await makeBackup()}`),
    restore: (file: File) =>
      run(async () => {
        const r = await restoreBackup(await file.text());
        const added = [
          [r.days, "dia", "dias"],
          [r.nights, "noite", "noites"],
          [r.spo2, "medição de SpO2", "medições de SpO2"],
          [r.workouts, "treino", "treinos"],
          [r.faces, "mostrador", "mostradores"],
          [r.alarms, "alarme", "alarmes"],
        ] as const;
        const parts = added.filter(([n]) => n > 0).map(([n, one, many]) => count(n, one, many));
        return parts.length ? `Restaurado. Entraram: ${parts.join(", ")}.` : "Nada novo: o que está no backup já estava aqui.";
      }),
    exportCsv: (days: number | null) =>
      run(async () => {
        const names = await exportSheets(days);
        return names.length ? `${count(names.length, "planilha salva", "planilhas salvas")} em Downloads.` : "Não há dados nesse período.";
      }),
  };
}
