import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { Icon, type IconName } from "./Icon";

type Option<T extends string> = { value: T; label: string };

const GAP = 4;
const EDGE = 8;

/** Select customizado no estilo do app (substitui o <select> nativo). */
export function Select<T extends string>({
  value,
  options,
  onChange,
  icon,
}: {
  value: T;
  options: Option<T>[];
  onChange: (value: T) => void;
  icon?: IconName;
}) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const menu = useRef<HTMLDivElement>(null);

  // a lista vai para a camada do topo, senão o <dialog> corta o que passa da borda dele
  useLayoutEffect(() => {
    const list = menu.current;
    if (!open || !list) return;
    list.showPopover();
    const trigger = ref.current!.getBoundingClientRect();
    const below = window.innerHeight - trigger.bottom - GAP - EDGE;
    const above = trigger.top - GAP - EDGE;
    const up = list.scrollHeight > below && above > below;
    list.style.left = `${trigger.left}px`;
    list.style.width = `${trigger.width}px`;
    list.style.maxHeight = `${up ? above : below}px`;
    list.style.top = up ? "auto" : `${trigger.bottom + GAP}px`;
    list.style.bottom = up ? `${window.innerHeight - trigger.top + GAP}px` : "auto";
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault(); // fecha só a lista, não o diálogo
      setOpen(false);
    };
    // a posição é fixa: rolar a página ou redimensionar fecha a lista
    const onScroll = (e: Event) => {
      if (!menu.current?.contains(e.target as Node)) setOpen(false);
    };
    const onResize = () => setOpen(false);
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey);
    document.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onResize);
    return () => {
      document.removeEventListener("mousedown", onDown);
      document.removeEventListener("keydown", onKey);
      document.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onResize);
    };
  }, [open]);

  const selected = options.find((o) => o.value === value);

  return (
    <div className="select" ref={ref}>
      <button type="button" className="select-trigger" onClick={() => setOpen((o) => !o)} aria-haspopup="listbox" aria-expanded={open}>
        {icon && (
          <span className="leading">
            <Icon name={icon} size={15} />
          </span>
        )}
        <span className="value">{selected?.label ?? ""}</span>
        <Icon name="chevron" size={14} />
      </button>
      {open && (
        <div className="select-menu" role="listbox" popover="manual" ref={menu}>
          {options.map((o) => (
            <button
              type="button"
              key={o.value}
              role="option"
              aria-selected={o.value === value}
              className={`select-option${o.value === value ? " current" : ""}`}
              onClick={() => {
                onChange(o.value);
                setOpen(false);
              }}
            >
              {o.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
