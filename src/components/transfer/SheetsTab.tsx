import { useState } from "react";
import { useDataTransfer } from "../../hooks/transfer/useDataTransfer";
import { Icon } from "../ui/Icon";
import { Select } from "../ui/Select";
import { DataItem } from "./DataItem";
import { DataResult } from "./DataResult";

type Period = "all" | "30" | "7";

const PERIODS: { value: Period; label: string }[] = [
  { value: "all", label: "Tudo" },
  { value: "30", label: "Últimos 30 dias" },
  { value: "7", label: "Últimos 7 dias" },
];

export function SheetsTab() {
  const { busy, message, error, exportCsv } = useDataTransfer();
  const [period, setPeriod] = useState<Period>("all");

  return (
    <>
      <p className="data-intro">
        Para analisar os seus números no Numbers, no Excel ou no Google Planilhas. São arquivos CSV separados por
        ponto e vírgula, um para cada assunto que tiver dados. <b>Não servem para restaurar</b> o histórico no app.
      </p>
      <ul className="data-items">
        <DataItem icon="steps" title="Dias">
          Passos, calorias, horas em pé, batimentos (repouso, mínimo, máximo e médio), estresse e SpO2 médio.
        </DataItem>
        <DataItem icon="moon" title="Sono">
          Hora de dormir e de acordar, total e minutos acordado, em sono leve, REM e profundo.
        </DataItem>
        <DataItem icon="air" title="SpO2">
          Cada medição, com data e hora.
        </DataItem>
        <DataItem icon="flame" title="Treinos">
          Início, fim, esporte, duração, calorias e batimentos.
        </DataItem>
      </ul>
      <div className="row data-actions">
        <Select value={period} options={PERIODS} onChange={setPeriod} icon="clock" />
        <button className="primary" title="Salvar as planilhas em Downloads" disabled={busy} onClick={() => void exportCsv(period === "all" ? null : Number(period))}>
          <Icon name="sheet" size={15} /> Exportar planilhas
        </button>
      </div>
      <DataResult busy={busy} message={message} error={error} />
    </>
  );
}
