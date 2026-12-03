import { useEffect, useState } from "react";

export function Toast({ message }: { message: string | null }) {
  // guarda o último texto para ele continuar visível durante a saída
  const [text, setText] = useState("");
  useEffect(() => {
    if (message) setText(message);
  }, [message]);
  return (
    <div className={`toast${message ? " on" : ""}`} role="status" aria-live="polite">
      {text}
    </div>
  );
}
