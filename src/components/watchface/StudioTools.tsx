import { useRef } from "react";
import { KIND_LABEL, LIVE_KINDS, type WidgetKind } from "../../helpers/face/faceDesign.helper";

type Props = {
  onAdd: (kind: WidgetKind, patch?: { shape: "rect" | "ellipse" }) => void;
  onAddImage: (file: File) => void;
  color: string;
  onColor: (color: string) => void;
  hasBackgroundImage: boolean;
  onBackgroundImage: (file: File | null) => void;
};

export function StudioTools({ onAdd, onAddImage, color, onColor, hasBackgroundImage, onBackgroundImage }: Props) {
  const photo = useRef<HTMLInputElement>(null);
  const background = useRef<HTMLInputElement>(null);
  return (
    <>
      <section className="card">
        <h2 className="label">Fundo</h2>
        <div className="row">
          <input type="color" value={color} title="A cor de fundo" onChange={(e) => onColor(e.target.value)} />
          <input ref={background} type="file" accept="image/*" hidden onChange={(e) => e.target.files?.[0] && onBackgroundImage(e.target.files[0])} />
          <button title="Usar uma imagem como fundo" onClick={() => background.current?.click()}>Imagem…</button>
          {hasBackgroundImage && <button title="Voltar para a cor lisa" onClick={() => onBackgroundImage(null)}>Tirar</button>}
        </div>
      </section>
      <section className="card">
        <h2 className="label">Dados do relógio</h2>
        <small>O relógio atualiza esses valores sozinho.</small>
        <div className="chips">
          {LIVE_KINDS.map((k) => (
            <button key={k} title={`Acrescentar: ${KIND_LABEL[k]}`} onClick={() => onAdd(k)}>
              <span>{KIND_LABEL[k]}</span>
              <span className="plus">+</span>
            </button>
          ))}
        </div>
      </section>
      <section className="card">
        <h2 className="label">Elementos</h2>
        <div className="chips">
          <button title="Acrescentar um texto fixo" onClick={() => onAdd("text")}><span>Texto</span><span className="plus">+</span></button>
          <button title="Acrescentar um retângulo" onClick={() => onAdd("shape", { shape: "rect" })}><span>Retângulo</span><span className="plus">+</span></button>
          <button title="Acrescentar uma elipse" onClick={() => onAdd("shape", { shape: "ellipse" })}><span>Elipse</span><span className="plus">+</span></button>
          <input ref={photo} type="file" accept="image/*" hidden onChange={(e) => e.target.files?.[0] && onAddImage(e.target.files[0])} />
          <button title="Acrescentar uma imagem ou foto" onClick={() => photo.current?.click()}><span>Imagem…</span><span className="plus">+</span></button>
        </div>
      </section>
    </>
  );
}
