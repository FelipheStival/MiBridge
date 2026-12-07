import { useEffect } from "react";
import { migrate } from "../../database/drizzle/migrate/migrate";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { saveHelper } from "../../helpers/save/save.helper";
import { exportService } from "../../services/export/export.service";
import { facesService } from "../../services/faces/faces.service";
import { historyService } from "../../services/history/history.service";
import { watchService } from "../../services/watch/watch.service";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { ActivityFile } from "../../types/export";

const report = (message: string) => useWatchStore.getState().fail(message);

export async function tellModule() {
  const watch = await watchService.getSavedWatch();
  if (watch) await watchService.rememberHistory(await repositories.history.loadKnown(watch.address));
}

async function prepare() {
  await migrate();
  const [watch, files, faces] = await Promise.all([watchService.getSavedWatch(), exportService.exportActivityFiles(), exportService.exportSavedFaces()]);
  // sem relógio salvo não há a quem atribuir os arquivos: a pasta fica como está
  if (watch && files.length) {
    for (const file of files) await repositories.activity.saveActivityFile(watch, file);
    await exportService.archiveActivityFiles();
  }
  // só depois de conferidos no banco a pasta sai do caminho
  if (faces.length) {
    await repositories.faces.importFaces(faces);
    await facesService.archiveSavedFaces();
  }
  await tellModule();
  await historyService.announceHistory();
}

async function receive(file: ActivityFile) {
  const result = await saveHelper.saveThenConfirm(
    async () => {
      const watch = await watchService.getSavedWatch();
      if (!watch) throw new Error("nenhum relógio cadastrado");
      await repositories.activity.saveActivityFile(watch, file);
    },
    // o que o relógio não terminou fica gravado, mas continua nele
    () => (file.ready ? watchService.confirmFile(file.fileId) : Promise.resolve()),
  );
  if (result.status === "not-saved") report(`Não consegui gravar um arquivo do relógio (ele continua lá): ${result.error}`);
  // sem confirmação o relógio manda de novo: não é um problema para o usuário
  if (result.status === "not-confirmed") console.warn("Arquivo gravado, mas não confirmado:", result.error);
  // fora do caminho da confirmação: se falhar, no máximo o relógio é perguntado de novo
  if (result.status !== "not-saved") await tellModule().catch((error) => console.warn("Não avisei o módulo:", error));
}

// separado do hook para os testes ligarem e desligarem sem React
export function startDatabase() {
  // primeiro da fila: o que chegar enquanto isso espera as tabelas existirem
  void databaseQueue(prepare).catch((error) => report(`Não consegui preparar o banco de dados: ${error}`));
  const files = watchService.onActivityFile((file) => void databaseQueue(() => receive(file)));
  return () => void files.then((stop) => stop());
}

export function useDatabase() {
  useEffect(() => startDatabase(), []);
}
