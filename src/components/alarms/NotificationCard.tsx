import { alarmHelper } from "../../helpers/alarm/alarm.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import type { AlarmEvent } from "../../types/alarm";
import { IconTile } from "../ui/IconTile";
import { METRIC_ICON } from "./metricIcon";

export function NotificationCard({ event, now }: { event: AlarmEvent; now: number }) {
  return (
    <li className="note-card">
      <IconTile icon={METRIC_ICON[event.metric]} size={15} />
      <div className="text">
        <div className="top">
          <strong>{alarmHelper.metricLabel(event.metric)}</strong>
          <small>{metricsHelper.since(event.timestamp * 1000, now)}</small>
        </div>
        <span>{alarmHelper.alarmDetail(event.message)}</span>
      </div>
    </li>
  );
}
