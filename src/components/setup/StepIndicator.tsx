import type { SetupStep } from "../../stores/uiStore";

/** Em que passo do assistente se está. */
export function StepIndicator({ steps, current }: { steps: [SetupStep, string][]; current: SetupStep }) {
  return (
    <ol className="steps">
      {steps.map(([number, name]) => (
        <li key={number} className={`label${number === current ? " current" : ""}`}>
          {number}. {name}
        </li>
      ))}
    </ol>
  );
}
