import { modelsHelper } from "../../helpers/models/models.helper";
import type { Device } from "../../types/watch";
import { Icon } from "../ui/Icon";

type Props = {
  device: Device;
  current: boolean;
  online: boolean;
  onOpen: () => void;
  onAlarms: () => void;
  onFaces: () => void;
};

export function DeviceRow({ device, current, online, onOpen, onAlarms, onFaces }: Props) {
  const name = modelsHelper.displayName(device.name);
  const faces = modelsHelper.supportsFaces(device.name);

  return (
    <div className="device-row">
      <button className={`device${current ? " current" : ""}`} title={`Ver o painel de ${name}`} onClick={onOpen}>
        <span className={online ? "watch-icon on" : "watch-icon"}>
          <Icon name="watch" size={17} />
        </span>
        <span className="name" title={name}>
          {name}
        </span>
        {online && <span className="dot online" role="img" aria-label="Ativo" />}
      </button>
      {/* aria-disabled, e não disabled: o botão apagado levaria junto o balão que explica o motivo */}
      <button
        className="make-alarm"
        data-tip={faces ? "Mostradores: os que você desenhou e os que estão no relógio" : "Mostradores ainda sem suporte para este modelo. Por enquanto, só no Redmi Watch 5 Lite."}
        aria-label="Mostradores"
        aria-disabled={!faces}
        onClick={faces ? onFaces : undefined}
      >
        <Icon name="brush" size={16} />
      </button>
      <button className="make-alarm" data-tip="Cadastrar alarmes: criar, editar e apagar" aria-label="Alarmes" onClick={onAlarms}>
        <Icon name="alarm" size={16} />
      </button>
    </div>
  );
}
