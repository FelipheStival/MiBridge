import { MODELS } from "../../helpers/models/models.helper";
import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";

export function ModelStep() {
  const { model, setModel } = useConnectionStore();
  const setStep = useUiStore((s) => s.setStep);

  return (
    <>
      <p className="lead">Escolha o modelo do seu relógio.</p>
      <div className="models">
        {MODELS.map((m) => (
          <button
            key={m.id}
            className={`model${m.id === model ? " current" : ""}`}
            aria-pressed={m.id === model}
            onClick={() => setModel(m.id)}
          >
            {m.name}
          </button>
        ))}
      </div>
      <button className="primary" onClick={() => setStep(2)}>
        Continuar
      </button>
    </>
  );
}
