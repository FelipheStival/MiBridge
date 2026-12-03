import { useEffect } from "react";
import { migrate } from "../../database/drizzle/migrate/migrate";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { historyService } from "../../services/history/history.service";
import { watchService } from "../../services/watch/watch.service";
import { useWatchStore } from "../../stores/watch/watchStore";

async function show() {
  // o painel pode abrir antes de a janela principal criar as tabelas
  await migrate();
  const watch = await watchService.getSavedWatch();
  if (watch) (await repositories.history.loadHistory(watch.address)).forEach(useWatchStore.getState().apply);
}

const reload = () => void databaseQueue(show).catch((error) => useWatchStore.getState().fail(`Não consegui ler o histórico: ${error}`));

// separado do hook para os testes ligarem e desligarem sem React
export function startHistory() {
  reload();
  const changed = historyService.onHistoryChanged(reload);
  // um relógio que acabou de entrar pode já ter histórico aqui
  const connected = watchService.onWatchEvent((event) => {
    if (event.kind === "status" && event.state === "authenticated") reload();
  });
  return () => void Promise.all([changed, connected]).then((stops) => stops.forEach((stop) => stop()));
}

export function useHistory() {
  useEffect(() => startHistory(), []);
}
