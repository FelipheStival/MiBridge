import { useEffect } from "react";
import { alarmHelper } from "../../helpers/alarm/alarm.helper";
import { alarmService } from "../../services/alarm/alarm.service";
import { watchService } from "../../services/watch/watch.service";
import { useAlarmStore } from "../../stores/alarm/alarmStore";

/**
 * Começa a avaliar as leituras do relógio contra as regras e a disparar os avisos.
 * Devolve a função que para.
 */
export function startAlarmEngine(): () => void {
  const lastFired = new Map<string, number>();
  let stop: (() => void) | undefined;
  let leaving = false;
  void (async () => {
    // as regras precisam estar carregadas antes da primeira leitura
    await useAlarmStore.getState().load();
    const unlisten = await watchService.onWatchEvent((event) => {
      const fired = alarmHelper.evaluate(useAlarmStore.getState().rules, event, Math.floor(Date.now() / 1000), lastFired);
      if (fired.length === 0) return;
      void useAlarmStore.getState().fire(fired);
      for (const alarm of fired) void alarmService.notify(alarmHelper.alarmTitle(alarm.metric), alarm.message);
    });
    if (leaving) unlisten();
    else stop = unlisten;
  })();
  return () => {
    leaving = true;
    stop?.();
  };
}

/**
 * Use só na janela principal: ela fica viva com a janela escondida, e uma segunda janela
 * avaliando repetiria cada aviso.
 */
export function useAlarmEngine() {
  useEffect(startAlarmEngine, []);
}
