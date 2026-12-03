import { useXiaomiLogin } from "../../hooks/xiaomi/useXiaomiLogin";
import { ErrorBanner } from "../ui/ErrorBanner";

export function XiaomiLogin() {
  const { step, fetched, error, start } = useXiaomiLogin();

  return (
    <>
      <div className="row">
        <button title="Entrar na página da Xiaomi para obter a chave; a senha é digitada só lá" onClick={start} disabled={step === "opening"}>
          {step === "opening"
            ? "Gerando link..."
            : step === "waiting"
              ? "Abrir o link de novo"
              : "Pegar a chave pela conta Xiaomi"}
        </button>
        {step === "waiting" && <span className="muted">Aguardando você entrar no navegador...</span>}
      </div>
      {step === "waiting" && (
        <p className="muted">
          Se aparecer a tela da sua conta sem concluir aqui, clique em “Abrir o link de novo”. O link vale por 5
          minutos.
        </p>
      )}
      {error && <ErrorBanner>{error}</ErrorBanner>}
      {fetched.length > 0 && (
        <p className="muted">
          Chave recebida para: <b>{fetched.join(", ")}</b>.
        </p>
      )}
    </>
  );
}
