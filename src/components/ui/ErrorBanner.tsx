import type { ReactNode } from "react";

/** Mensagem de erro em destaque. */
export function ErrorBanner({ as: Tag = "div", children }: { as?: "div" | "p"; children: ReactNode }) {
  return <Tag className="error">{children}</Tag>;
}
