import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { useXiaomiStore } from "../../stores/xiaomiStore";
import { KeyField } from "./KeyField";
import { SavedKeyNote } from "./SavedKeyNote";
import { XiaomiLogin } from "./XiaomiLogin";

export function AccountStep() {
  const { key, saved, setKey } = useConnectionStore();
  const fetched = useXiaomiStore((s) => s.fetched);
  const setStep = useUiStore((s) => s.setStep);
  const ready = fetched.length > 0 || !!saved || !!key.trim();

  return (
    <>
      <p className="lead">
        O relógio só aceita a conexão com a chave dele. Entre na conta do Mi Fitness para buscá-la; a senha é digitada
        apenas na página da Xiaomi.
      </p>
      <div className="panel">
        <XiaomiLogin />
        <KeyField value={key} onChange={setKey} />
        {saved && <SavedKeyNote name={saved.name} />}
      </div>
      <button className="primary" disabled={!ready} onClick={() => setStep(3)}>
        Continuar
      </button>
    </>
  );
}
