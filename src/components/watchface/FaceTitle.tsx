import { Icon } from "../ui/Icon";

export function FaceTitle({ model, name, onName }: { model: string; name: string; onName: (name: string) => void }) {
  return (
    <div className="title">
      <p className="label">{model}</p>
      <label className="face-name-field" title="Clique para renomear: é o nome que o mostrador terá no relógio">
        {/* uma cópia invisível do texto dá a largura ao campo, para o lápis ficar colado no nome */}
        <span className="face-name-size" data-value={name}>
          <input className="face-name" aria-label="Nome do mostrador" size={1} value={name} maxLength={30} onChange={(e) => onName(e.target.value)} />
        </span>
        <Icon name="edit" size={14} />
      </label>
    </div>
  );
}
