import { useEffect } from "react";
import * as alarm from "../services/alarm";
import { useAlarmStore } from "../stores/alarmStore";

/** Carrega regras/histórico e aplica os eventos de alarme do Rust. Use uma vez, em `App`. */
export function useAlarms() {
  useEffect(() => {
    useAlarmStore.getState().load();
    const listeners = [
      alarm.onAlarmEvent((event) => useAlarmStore.getState().applyAlarm(event)),
      alarm.onAlarmsChanged(() => void useAlarmStore.getState().load()),
    ];
    return () => listeners.forEach((unlisten) => void unlisten.then((stop) => stop()));
  }, []);
}
