import { useEffect } from "react";
import { alarmService } from "../../services/alarm/alarm.service";
import { useAlarmStore } from "../../stores/alarm/alarmStore";

export function useAlarms() {
  useEffect(() => {
    void useAlarmStore.getState().load();
    const unlisten = alarmService.onAlarmsChanged(() => void useAlarmStore.getState().load());
    return () => void unlisten.then((stop) => stop());
  }, []);
}
