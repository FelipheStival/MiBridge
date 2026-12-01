import type { ReactNode } from "react";
import { DetailDialog } from "../ui/DetailDialog";
import { HeartDetail } from "./HeartDetail";
import { OxygenDetail } from "./OxygenDetail";
import { SleepDetail } from "./SleepDetail";
import { StepsDetail } from "./StepsDetail";

export type Metric = "heart" | "steps" | "sleep" | "oxygen";

const VIEWS: Record<Metric, { title: string; Content: () => ReactNode }> = {
  heart: { title: "Frequência Cardíaca", Content: HeartDetail },
  steps: { title: "Passos e Atividade", Content: StepsDetail },
  sleep: { title: "Sono", Content: SleepDetail },
  oxygen: { title: "Oxigenação e Estresse", Content: OxygenDetail },
};

export function MetricDetail({ metric, onClose }: { metric: Metric; onClose: () => void }) {
  const { title, Content } = VIEWS[metric];
  return (
    <DetailDialog title={title} onClose={onClose}>
      <Content />
    </DetailDialog>
  );
}
