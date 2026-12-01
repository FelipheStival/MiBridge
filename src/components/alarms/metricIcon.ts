import type { AlarmMetric } from "../../types/alarm";
import type { IconName } from "../ui/Icon";

export const METRIC_ICON: Record<AlarmMetric, IconName> = {
  heartRate: "heart",
  spo2: "air",
  stress: "zap",
  steps: "steps",
  calories: "flame",
  sleep: "moon",
  battery: "battery",
};
