import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AlarmEvent, AlarmRule, AlarmState } from "../types/alarm";
import type { WatchEvent } from "../types/events";

export const getAlarmState = () => invoke<AlarmState>("alarm_state");
export const saveAlarm = (rule: AlarmRule) => invoke<void>("save_alarm", { rule });
export const deleteAlarm = (id: string) => invoke<void>("delete_alarm", { id });
export const markAlarmsRead = () => invoke<void>("mark_alarms_read");
export const clearAlarmHistory = () => invoke<void>("clear_alarm_history");

/** Assina o fluxo `relogio` e repassa só os eventos de alarme (sem o campo `kind`). */
export const onAlarmEvent = (handler: (event: AlarmEvent) => void) =>
  listen<WatchEvent>("relogio", (e) => {
    if (e.payload.kind === "alarm") {
      const { kind: _kind, ...alarm } = e.payload;
      handler(alarm);
    }
  });

/** Regras ou histórico mudaram em qualquer janela. */
export const onAlarmsChanged = (handler: () => void) => listen("alarmes", handler);
