type Props = { busy: boolean; message: string | null; error: string | null };

export function DataResult({ busy, message, error }: Props) {
  return (
    // a `key` faz cada resposta entrar com a animação
    <div role="status" aria-live="polite">
      {busy && <p className="muted">Trabalhando…</p>}
      {message && <p className="data-result" key={message}>{message}</p>}
      {error && <p className="error data-result" key={error}>{error}</p>}
    </div>
  );
}
