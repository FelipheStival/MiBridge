// TEMPORÁRIO (passo 4): mede se a janela escondida continua gravando. Remover depois do teste.
import { useEffect } from "react";
import { databaseService } from "../../services/database/database.service";
import { watchService } from "../../services/watch/watch.service";

export function useBackgroundProbe() {
  useEffect(() => {
    const ready = databaseService.databaseQuery("CREATE TABLE IF NOT EXISTS __probe_background (source TEXT, at INTEGER, saved_at INTEGER, visibility TEXT)", []);
    const note = (source: string) => {
      const at = Date.now();
      const visibility = document.visibilityState;
      void ready
        .then(() => databaseService.databaseQuery("INSERT INTO __probe_background VALUES (?, ?, 0, ?) RETURNING rowid", [source, at, visibility]))
        .then(([[row]]) => databaseService.databaseQuery("UPDATE __probe_background SET saved_at = ? WHERE rowid = ?", [Date.now(), row]));
    };
    note("start");
    const timer = window.setInterval(() => note("timer"), 10_000);
    const unlisten = watchService.onWatchEvent((event) => event.kind === "stats" && note("stats"));
    return () => {
      window.clearInterval(timer);
      void unlisten.then((stop) => stop());
    };
  }, []);
}
