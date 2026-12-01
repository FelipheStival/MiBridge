import { alarmDetail, metricLabel } from "../../helpers/alarm";
import { since } from "../../helpers/metrics";
import type { AlarmEvent } from "../../types/alarm";
import { IconTile } from "../ui/IconTile";
import { METRIC_ICON } from "./metricIcon";

export function NotificationCard({ event, now }: { event: AlarmEvent; now: number }) {
  return (
    <li className="note-card">
      <IconTile icon={METRIC_ICON[event.metric]} size={15} />
      <div className="text">
        <div className="top">
          <strong>{metricLabel(event.metric)}</strong>
          <small>{since(event.timestamp * 1000, now)}</small>
        </div>
        <span>{alarmDetail(event.message)}</span>
      </div>
    </li>
  );
}
