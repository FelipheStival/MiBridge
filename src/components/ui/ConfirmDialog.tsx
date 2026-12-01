import { useEffect, useRef, type ReactNode } from "react";
import { IconTile } from "./IconTile";

/** Alerta de confirmação para ações sem volta. Esc, "Cancelar" e o fundo desistem. */
export function ConfirmDialog({
  title,
  confirmLabel,
  onConfirm,
  onCancel,
  children,
}: {
  title: string;
  confirmLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
  children: ReactNode;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current!.showModal(), []);

  return (
    <dialog
      ref={dialog}
      className="confirm-dialog"
      role="alertdialog"
      aria-label={title}
      onClose={onCancel}
      onClick={(e) => e.target === dialog.current && dialog.current.close()}
    >
      <div className="body">
        <IconTile icon="trash" size={20} />
        <h2>{title}</h2>
        <p>{children}</p>
        {/* o primeiro botão recebe o foco: Enter sem querer não apaga */}
        <div className="actions">
          <button onClick={() => dialog.current!.close()}>Cancelar</button>
          <button className="destructive" onClick={onConfirm}>
            {confirmLabel}
          </button>
        </div>
      </div>
    </dialog>
  );
}
