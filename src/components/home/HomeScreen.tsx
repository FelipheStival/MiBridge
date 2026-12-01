import { useState } from "react";
import { useUiStore } from "../../stores/uiStore";
import { Icon } from "../ui/Icon";
import { Watch3D } from "../watch3d/Watch3D";
import { FeatureBadges } from "./FeatureBadges";
import { HelpPanel } from "./HelpPanel";

export function HomeScreen() {
  const addDevice = useUiStore((s) => s.addDevice);
  const [help, setHelp] = useState(false);

  return (
    <div className="home">
      <div className="hero">
        <Watch3D />
      </div>
      <h1>Conecte seu Smartwatch</h1>
      <p className="lead">Aproxime seu relógio, com o Bluetooth do Mac ligado e o do celular desligado.</p>
      <div className="actions">
        <button className="big" title="Conectar um novo relógio" onClick={addDevice}>
          <Icon name="plus" />
          Adicionar Dispositivo
        </button>
        <button className="ghost" title={help ? "Esconder as dicas de conexão" : "Mostrar as dicas de conexão"} aria-expanded={help} onClick={() => setHelp(!help)}>
          <Icon name="help" />
          Ajuda
        </button>
      </div>
      {help && <HelpPanel />}
      <FeatureBadges />
    </div>
  );
}
