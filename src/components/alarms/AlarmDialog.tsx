import { useState } from "react";
import { alarmHelper, OP_LABEL } from "../../helpers/alarm/alarm.helper";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import type { AlarmRule } from "../../types/alarm";
import { ConfirmDialog } from "../ui/ConfirmDialog";
import { DetailDialog } from "../ui/DetailDialog";
import { Icon } from "../ui/Icon";
import { AlarmForm } from "./AlarmForm";
import { AlarmList } from "./AlarmList";

export function AlarmDialog({ onClose }: { onClose: () => void }) {
  const rules = useAlarmStore((s) => s.rules);
  const saveRule = useAlarmStore((s) => s.saveRule);
  const deleteRule = useAlarmStore((s) => s.deleteRule);

  // o que está no formulário: uma regra nova, uma em edição ou nada (mostra a lista)
  const [editing, setEditing] = useState<AlarmRule | "new" | null>(null);
  const [removing, setRemoving] = useState<AlarmRule | null>(null);

  return (
    <>
      <DetailDialog
        title={editing === null ? "Alarmes" : editing === "new" ? "Novo alarme" : "Editar alarme"}
        onClose={onClose}
        actions={
          !editing && (
            <button className="icon-btn" title="Criar um novo alarme" aria-label="Adicionar alarme" onClick={() => setEditing("new")}>
              <Icon name="plus" size={16} />
            </button>
          )
        }
      >
        {editing === null ? (
          <AlarmList rules={rules} onEdit={setEditing} onRemove={setRemoving} />
        ) : (
          <AlarmForm
            rule={editing === "new" ? null : editing}
            onCancel={() => setEditing(null)}
            onSave={(rule) => {
              void saveRule(rule);
              setEditing(null);
            }}
          />
        )}
      </DetailDialog>
      {removing && (
        <ConfirmDialog
          title="Apagar alarme?"
          confirmLabel="Apagar"
          onCancel={() => setRemoving(null)}
          onConfirm={() => {
            void deleteRule(removing.id);
            setRemoving(null);
          }}
        >
          O alarme de {alarmHelper.metricLabel(removing.metric)} ({OP_LABEL[removing.op]} de {removing.threshold}) será apagado. Essa ação não pode ser desfeita.
        </ConfirmDialog>
      )}
    </>
  );
}
