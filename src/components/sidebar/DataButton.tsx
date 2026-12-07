import { Icon } from "../ui/Icon";

export function DataButton({ onClick }: { onClick: () => void }) {
  return (
    <footer className="notifications">
      <button data-tip="Backup, restauração e planilhas do seu histórico" onClick={onClick}>
        <Icon name="data" size={16} /> Seus dados
      </button>
    </footer>
  );
}
