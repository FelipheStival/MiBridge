import { useState } from "react";
import { MetricDetail, type Metric } from "../details/MetricDetail";
import { HeartCard } from "./HeartCard";
import { SleepCard } from "./SleepCard";
import { SpO2Card } from "./SpO2Card";
import { StepsCard } from "./StepsCard";

/** Os cartões de saúde; clicar em um abre os detalhes dele. */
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
      </div>
      {detail && <MetricDetail metric={detail} onClose={() => setDetail(null)} />}
    </>
  );
}
