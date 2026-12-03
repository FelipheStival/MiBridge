import { useWatchStore } from "../../stores/watch/watchStore";
import { DayDetail } from "./DayDetail";
import { Spo2Readings } from "./Spo2Readings";

export function OxygenDetail() {
  const readings = useWatchStore((s) => s.spo2);

  return (
    <>
      <Spo2Readings readings={readings} />
      <DayDetail
        value={(d) => d.spo2Avg}
        unit="% de SpO2"
        facts={(d) => [
          ["SpO2 média", d.spo2Avg == null ? null : `${d.spo2Avg}%`],
          ["Estresse médio", d.stressAvg],
        ]}
      />
    </>
  );
}
