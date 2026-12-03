import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { faceDesignHelper, SCREEN, type Widget, type WidgetKind } from "../../helpers/face/faceDesign.helper";
import { faceRenderHelper, type Background, type Bitmaps, type Glyphs } from "../../helpers/face/faceRender.helper";
import { useDrawingLayer, type Pen } from "../../hooks/face/useDrawingLayer";
import { useFaceSaver } from "../../hooks/face/useFaceSaver";
import { DrawingTools } from "./DrawingTools";
import { StudioTabs, type StudioTab } from "./StudioTabs";
import { FaceCanvas } from "./FaceCanvas";
import { FaceTitle } from "./FaceTitle";
import { LayerList } from "./LayerList";
import { StudioTools } from "./StudioTools";
import { WidgetControls } from "./WidgetControls";

export function FaceStudio({ onClose, onSaved }: { onClose: () => void; onSaved: () => void }) {
  const { save, busy, error } = useFaceSaver();
  // um id por sessão de edição: salvar de novo atualiza o mesmo mostrador em vez de criar outro
  const faceId = useRef(faceDesignHelper.newFaceId(Date.now()));
  const [name, setName] = useState("Meu mostrador");
  const [widgets, setWidgets] = useState<Widget[]>(() => faceDesignHelper.defaultWidgets());
  const [selected, setSelected] = useState<string | null>(widgets[0].id);
  const [color, setColor] = useState("#111115");
  const [image, setImage] = useState<ImageBitmap | null>(null);
  // `saved`: fechou porque salvou (volta à lista com o aviso); `back`: o usuário desistiu
  const [closing, setClosing] = useState<null | "saved" | "back">(null);
  const [tab, setTab] = useState<StudioTab>("composer");
  const [tool, setTool] = useState<Pen>({ tool: "pen", color: "#ffd60a", size: 8 });
  // só a aba de desenho livre desenha; no compositor, o mouse move os elementos
  const pen = tab === "drawing" ? tool : null;
  const bitmaps = useRef<Bitmaps>(new Map());
  const [bitmapVersion, setBitmapVersion] = useState(0);
  const cache = useRef(new Map<string, Glyphs>());
  const drawing = useDrawingLayer();
  const dialog = useRef<HTMLDialogElement>(null);
  // modal para ficar na camada do topo, por cima do modal de mostradores que continua aberto
  useLayoutEffect(() => dialog.current!.showModal(), []);

  // Desenhar os glifos custa: só refaz quando o estilo muda, não quando o elemento se move.
  const glyphs = useMemo(() => {
    if (cache.current.size > 80) cache.current.clear();
    return widgets.map((w) => faceRenderHelper.cachedGlyphs(w, cache.current, bitmaps.current));
  }, [widgets, bitmapVersion]);
  const background: Background = useMemo(() => ({ color, image }), [color, image]);

  const patch = (id: string, p: Partial<Widget>) => setWidgets((all) => all.map((w) => (w.id === id ? { ...w, ...p } : w)));
  const insert = (w: Widget) => {
    setWidgets((all) => [...all, w]);
    setSelected(w.id);
  };
  const add = (kind: WidgetKind, extra: Partial<Widget> = {}) => {
    const offset = (widgets.length * 24) % 240;
    const small = kind === "weekday" || kind === "text";
    const shape = kind === "shape" ? { w: 160, h: 90, radius: 24, color: "#ff9f0a" } : {};
    insert(faceDesignHelper.newWidget(kind, { x: 40 + offset, y: 80 + offset, size: small ? 40 : 72, bold: !small, ...shape, ...extra }));
  };
  const addImage = async (file: File) => {
    const bitmap = await createImageBitmap(file);
    const id = `img${Date.now()}`;
    bitmaps.current.set(id, bitmap);
    setBitmapVersion((v) => v + 1);
    const scale = Math.min(1, 300 / Math.max(bitmap.width, bitmap.height));
    insert(faceDesignHelper.newWidget("image", { imageId: id, w: Math.round(bitmap.width * scale), h: Math.round(bitmap.height * scale), x: 40, y: 80 }));
  };
  const remove = (id: string) => {
    setWidgets((all) => all.filter((w) => w.id !== id));
    setSelected((s) => (s === id ? null : s));
  };
  const duplicate = (id: string) => {
    const w = widgets.find((x) => x.id === id);
    if (w) insert({ ...faceDesignHelper.newWidget(w.kind), ...w, id: faceDesignHelper.newWidget(w.kind).id, x: faceDesignHelper.clamp(w.x + 16, 0, SCREEN.w - 1), y: faceDesignHelper.clamp(w.y + 16, 0, SCREEN.h - 1) });
  };
  const shift = (id: string, direction: -1 | 1) =>
    setWidgets((all) => {
      const i = all.findIndex((w) => w.id === id);
      const j = i + direction;
      if (i < 0 || j < 0 || j >= all.length) return all;
      const next = [...all];
      [next[i], next[j]] = [next[j], next[i]];
      return next;
    });
  const backgroundImage = async (file: File | null) => setImage(file ? await createImageBitmap(file) : null);

  // Delete apaga o elemento; as setas o movem (com Shift, de 10 em 10).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!selected || (e.target as HTMLElement).closest("input, select, textarea")) return;
      const step = e.shiftKey ? 10 : 1;
      const w = widgets.find((x) => x.id === selected);
      if (!w) return;
      const delta: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] };
      if (e.key === "Delete" || e.key === "Backspace") remove(selected);
      else if (delta[e.key]) patch(selected, { x: faceDesignHelper.clamp(w.x + delta[e.key][0], 0, SCREEN.w - 1), y: faceDesignHelper.clamp(w.y + delta[e.key][1], 0, SCREEN.h - 1) });
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  // sai com fade; quem prefere menos movimento fecha na hora (não haveria animationend)
  const leave = (why: "saved" | "back") => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return why === "saved" ? onSaved() : onClose();
    setClosing(why);
  };

  const saveFace = async () => {
    if (await save(faceId.current, name.trim(), background, widgets, glyphs, drawing.layer)) leave("saved");
  };
  const current = widgets.find((w) => w.id === selected);

  return createPortal(
    <dialog
      ref={dialog}
      className={`studio${closing ? " closing" : ""}`}
      aria-label="Criar mostrador"
      // Esc não fecha o editor: o desenho se perderia sem querer
      onCancel={(e) => e.preventDefault()}
      onKeyDown={(e) => e.key === "Escape" && e.preventDefault()}
      onAnimationEnd={(e) => closing && e.target === e.currentTarget && (closing === "saved" ? onSaved() : onClose())}
    >
      <header>
        <button className="back" title="Fechar o editor (o que você montou se perde)" disabled={busy} onClick={() => leave("back")}>← Voltar</button>
        <FaceTitle model={`Redmi Watch 5 Lite · ${SCREEN.w} × ${SCREEN.h}`} name={name} onName={setName} />
        <button className="primary" title="Guardar este mostrador na lista de mostradores desenhados" disabled={busy || !name.trim()} onClick={() => void saveFace()}>
          {busy ? "Salvando…" : "Salvar"}
        </button>
      </header>
      <div className="studio-body">
        <div className="studio-left">
          <StudioTabs tab={tab} onTab={setTab} />
          <div className="pane" key={tab}>
          {tab === "composer" ? (
            <StudioTools
              onAdd={(kind, extra) => add(kind, extra)}
              onAddImage={(f) => void addImage(f)}
              color={color}
              onColor={setColor}
              hasBackgroundImage={image !== null}
              onBackgroundImage={(f) => void backgroundImage(f)}
            />
          ) : (
            <DrawingTools pen={tool} onPen={setTool} canUndo={drawing.canUndo} onUndo={drawing.undo} onClear={drawing.clear} />
          )}
          </div>
        </div>
        <main className="studio-stage">
          <div className="face-watch">
            <FaceCanvas
              widgets={widgets}
              glyphs={glyphs}
              background={background}
              layer={drawing.layer}
              layerVersion={drawing.version}
              selected={selected}
              pen={pen}
              onSelect={setSelected}
              onChange={patch}
              onStrokeStart={drawing.begin}
              onStroke={drawing.stroke}
              onStrokeEnd={drawing.end}
            />
          </div>
          <small>Pré-visualização com 09:28, sexta-feira, 8/16.{tab === "composer" && " Setas movem o elemento (Shift: 10 px); Delete o apaga."}</small>
        </main>
        <div className="studio-right">
          <section className="card">
            <h2 className="label">Propriedades</h2>
            {current ? <WidgetControls widget={current} onChange={(p) => patch(current.id, p)} /> : <p className="muted">Clique num elemento da tela para editar.</p>}
          </section>
          <section className="card">
            <h2 className="label">Camadas</h2>
            <LayerList widgets={widgets} selected={selected} onSelect={setSelected} onMove={shift} onDuplicate={duplicate} onRemove={remove} />
          </section>
          {error && <p className="error" role="alert">{error}</p>}
          <button
            className="danger remove-element"
            title={current ? "Remover o elemento selecionado (Delete)" : "Selecione um elemento para remover"}
            disabled={!current}
            onClick={() => current && remove(current.id)}
          >
            Remover elemento
          </button>
        </div>
      </div>
    </dialog>,
    document.body,
  );
}
