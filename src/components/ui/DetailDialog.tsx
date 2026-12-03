import { useEffect, useRef, type ReactNode } from "react";

export function DetailDialog({ title, onClose, actions, wide, children }: { title: string; onClose: () => void; actions?: ReactNode; wide?: boolean; children: ReactNode }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current!.showModal(), []);

  return (
    // closing by Esc, by the button or by the backdrop all end in `onClose`
    <dialog
      ref={dialog}
      className={wide ? "detail wide" : "detail"}
      aria-label={title}
      onClose={onClose}
      onClick={(e) => e.target === dialog.current && dialog.current.close()}
    >
      <div className="body">
        <header>
          <h2>{title}</h2>
          <div className="header-actions">
            {actions}
            <button title="Fechar (Esc)" onClick={() => dialog.current!.close()}>Fechar</button>
          </div>
        </header>
        {children}
      </div>
    </dialog>
  );
}
