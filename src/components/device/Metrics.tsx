import { useState } from "react";
import { MetricDetail, type Metric } from "../details/MetricDetail";
import { HeartCard } from "./HeartCard";
import { SleepCard } from "./SleepCard";
import { SpO2Card } from "./SpO2Card";
import { StepsCard } from "./StepsCard";
import { WorkoutCard } from "./WorkoutCard";

export function Metrics() {
  const [detail, setDetail] = useState<Metric | null>(null);

  return (
    <>
      <h2 className="label">Métricas de saúde e atividade</h2>
      <div className="metrics">
        <HeartCard onOpen={() => setDetail("heart")} />
        <StepsCard onOpen={() => setDetail("steps")} />
        <SleepCard onOpen={() => setDetail("sleep")} />
        <SpO2Card onOpen={() => setDetail("oxygen")} />
        <WorkoutCard onOpen={() => setDetail("workout")} />
      </div>
      {detail && <MetricDetail metric={detail} onClose={() => setDetail(null)} />}
    </>
  );
}
