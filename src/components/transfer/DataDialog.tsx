import { useState } from "react";
import { DetailDialog } from "../ui/DetailDialog";
import { Icon, type IconName } from "../ui/Icon";
import { BackupTab } from "./BackupTab";
import { SheetsTab } from "./SheetsTab";

type Tab = "backup" | "sheets";

const TABS: { id: Tab; name: string; icon: IconName; tip: string }[] = [
  { id: "backup", name: "Backup", icon: "data", tip: "Guardar o histórico em um arquivo e restaurá-lo depois" },
  { id: "sheets", name: "Planilhas", icon: "sheet", tip: "Exportar os números em CSV para analisar fora do app" },
];

export function DataDialog({ onClose }: { onClose: () => void }) {
  const [tab, setTab] = useState<Tab>("backup");

  return (
    <DetailDialog title="Seus dados" onClose={onClose}>
      <div className="seg tabs" role="tablist">
        {TABS.map((t) => (
          <button key={t.id} role="tab" aria-selected={tab === t.id} title={t.tip} onClick={() => setTab(t.id)}>
            <Icon name={t.icon} size={15} /> {t.name}
          </button>
        ))}
      </div>
      <div className="pane data-pane" key={tab}>
        {tab === "backup" ? <BackupTab /> : <SheetsTab />}
      </div>
    </DetailDialog>
  );
}
