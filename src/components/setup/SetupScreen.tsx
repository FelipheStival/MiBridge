import type { ReactNode } from "react";
import { useUiStore, type SetupStep } from "../../stores/uiStore";
import { Icon } from "../ui/Icon";
import { AccountStep } from "./AccountStep";
import { ConnectStep } from "./ConnectStep";
import { ModelStep } from "./ModelStep";
import { StepIndicator } from "./StepIndicator";

const STEPS: [SetupStep, string, () => ReactNode][] = [
  [1, "Modelo", ModelStep],
  [2, "Conta Xiaomi", AccountStep],
  [3, "Conectar", ConnectStep],
];

export function SetupScreen() {
  const { step, setStep, go } = useUiStore();
  const [, title, Content] = STEPS[step - 1];

  return (
    <div className="setup">
      <button className="back" onClick={() => (step === 1 ? go("home") : setStep((step - 1) as SetupStep))}>
        <Icon name="back" size={16} /> Voltar
      </button>
      <StepIndicator steps={STEPS.map(([number, name]) => [number, name])} current={step} />
      <div key={step} className="step">
        <h1>{title}</h1>
        <Content />
      </div>
    </div>
  );
}
