import { DayDetail } from "./DayDetail";

export function StepsDetail() {
  return (
    <DayDetail
      value={(d) => d.steps}
      unit="passos"
      facts={(d) => [
        ["Passos", d.steps?.toLocaleString("pt-BR")],
        ["Calorias ativas", d.activeCalories == null ? null : `${d.activeCalories} kcal`],
        ["Calorias no total", d.calories == null ? null : `${d.calories} kcal`],
        ["Horas em pé", d.standingHours == null ? null : `${d.standingHours} h`],
      ]}
    />
  );
}
