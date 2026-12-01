export type AlarmMetric = "heartRate" | "spo2" | "stress" | "steps" | "calories" | "sleep" | "battery";
export type AlarmOp = "above" | "below";

export type AlarmRule = {
  id: string;
  metric: AlarmMetric;
  op: AlarmOp;
  threshold: number;
  intervalMinutes: number;
  enabled: boolean;
};

export type AlarmEvent = {
  id: string;
  ruleId: string;
  metric: AlarmMetric;
  message: string;
  timestamp: number;
};

export type AlarmState = {
  rules: AlarmRule[];
  history: AlarmEvent[];
  unread: number;
};
