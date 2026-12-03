export type StudioTab = "composer" | "drawing";

const TABS: { id: StudioTab; name: string; tip: string }[] = [
  { id: "composer", name: "Compositor", tip: "Montar o mostrador com fundo, dados do relógio, textos, formas e imagens" },
  { id: "drawing", name: "Desenho livre", tip: "Desenhar à mão livre com o lápis" },
];

export function StudioTabs({ tab, onTab }: { tab: StudioTab; onTab: (tab: StudioTab) => void }) {
  return (
    <div className="seg tabs" role="tablist">
      {TABS.map((t) => (
        <button key={t.id} role="tab" aria-selected={tab === t.id} aria-pressed={tab === t.id} title={t.tip} onClick={() => onTab(t.id)}>
          {t.name}
        </button>
      ))}
    </div>
  );
}
