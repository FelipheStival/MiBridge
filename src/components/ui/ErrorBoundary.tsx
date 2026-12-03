import { Component, type ReactNode } from "react";
import { EmptyState } from "./EmptyState";

// Sem isto, um erro ao desenhar qualquer tela desmonta o app inteiro, e junto vão os hooks que
// gravam os arquivos do relógio e disparam os alarmes.
export class ErrorBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  componentDidCatch(error: unknown) {
    console.error("Erro ao desenhar a tela:", error);
  }

  render() {
    if (!this.state.failed) return this.props.children;
    return (
      <EmptyState
        icon="help"
        title="Algo deu errado nesta tela"
        action={
          <button className="primary" title="Desenhar esta parte do app de novo" onClick={() => this.setState({ failed: false })}>
            Tentar de novo
          </button>
        }
      >
        O resto do app continua funcionando e recebendo os dados do relógio.
      </EmptyState>
    );
  }
}
