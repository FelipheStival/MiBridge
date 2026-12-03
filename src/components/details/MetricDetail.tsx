import type { ReactNode } from "react";
import { DetailDialog } from "../ui/DetailDialog";
import { HeartDetail } from "./HeartDetail";
import { OxygenDetail } from "./OxygenDetail";
import { SleepDetail } from "./SleepDetail";
import { StepsDetail } from "./StepsDetail";
import { WorkoutDetail } from "./WorkoutDetail";

export type Metric = "heart" | "steps" | "sleep" | "oxygen" | "workout";

const VIEWS: Record<Metric, { title: string; Content: () => ReactNode }> = {
  heart: { title: "Frequência Cardíaca", Content: HeartDetail },
  steps: { title: "Passos e Atividade", Content: StepsDetail },
  sleep: { title: "Sono", Content: SleepDetail },
  oxygen: { title: "Oxigenação e Estresse", Content: OxygenDetail },
  workout: { title: "Treinos", Content: WorkoutDetail },
};

export function MetricDetail({ metric, onClose }: { metric: Metric; onClose: () => void }) {
  const { title, Content } = VIEWS[metric];
  return (
    <DetailDialog title={title} onClose={onClose}>
      <Content />
    </DetailDialog>
  );
}
