import { useRef } from "react";
import { useDataTransfer } from "../../hooks/transfer/useDataTransfer";
import { Icon } from "../ui/Icon";
import { DataItem } from "./DataItem";
import { DataResult } from "./DataResult";

export function BackupTab() {
  const { busy, message, error, backup, restore } = useDataTransfer();
  const picker = useRef<HTMLInputElement>(null);

  return (
    <>
      <p className="data-intro">
        O relógio apaga o que o MiBridge baixa, então este Mac pode ter a <b>única cópia</b> do seu histórico.
        O backup guarda tudo em um arquivo <code>.mibridge</code>, para trocar de Mac, reinstalar o app ou
        antes de remover o relógio.
      </p>
      <ul className="data-items">
        <DataItem icon="heart" title="Histórico">
          Os arquivos originais do relógio e o que se leu deles: dias, sono, SpO2 e treinos.
        </DataItem>
        <DataItem icon="brush" title="Mostradores">
          Os que você desenhou neste app.
        </DataItem>
        <DataItem icon="alarm" title="Alarmes e notificações">
          As regras cadastradas e o histórico de avisos.
        </DataItem>
        <DataItem icon="lock" title="A chave do relógio fica de fora">
          Ela continua só no Keychain. O arquivo leva dados de saúde e o endereço Bluetooth sem criptografia:
          guarde com cuidado.
        </DataItem>
        <DataItem icon="restore" title="Como restaurar">
          Escolha o arquivo: o app só acrescenta o que falta, sem apagar nem duplicar. Em um Mac novo, o histórico
          aparece depois que você adicionar o mesmo relógio.
        </DataItem>
      </ul>
      <div className="row data-actions">
        <button className="primary" title="Salvar um arquivo .mibridge em Downloads" disabled={busy} onClick={() => void backup()}>
          <Icon name="backup" size={15} /> Fazer backup
        </button>
        <input
          ref={picker}
          type="file"
          accept=".mibridge"
          hidden
          onChange={(e) => {
            const file = e.target.files?.[0];
            // para escolher o mesmo arquivo de novo
            e.target.value = "";
            if (file) void restore(file);
          }}
        />
        <button title="Juntar um backup ao que já está aqui, sem apagar nada" disabled={busy} onClick={() => picker.current?.click()}>
          <Icon name="restore" size={15} /> Restaurar backup…
        </button>
      </div>
      <DataResult busy={busy} message={message} error={error} />
    </>
  );
}
