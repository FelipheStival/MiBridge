import { forgetSavedKey } from "../../hooks/useSavedWatch";

/** Avisa que há uma chave guardada e deixa apagá-la. */
export function SavedKeyNote({ name }: { name: string }) {
  return (
    <p className="muted">
      Há uma chave salva para <b>{name}</b>.{" "}
      <button className="link" title="Apagar a chave guardada neste Mac" onClick={forgetSavedKey}>
        Esquecer chave salva
      </button>
    </p>
  );
}
