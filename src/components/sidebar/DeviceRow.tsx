import { displayName } from "../../helpers/models";
import type { Device } from "../../types/watch";
import { Icon } from "../ui/Icon";

type Props = {
  device: Device;
  /** O painel aberto é o deste relógio. */
  current: boolean;
  /** Conectado agora. */
  online: boolean;
  onOpen: () => void;
  onAlarms: () => void;
};

export function DeviceRow({ device, current, online, onOpen, onAlarms }: Props) {
  const name = displayName(device.name);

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
      <button className="make-alarm" data-tip="Cadastrar alarmes: criar, editar e apagar" aria-label="Alarmes" onClick={onAlarms}>
        <Icon name="alarm" size={16} />
      </button>
    </div>
  );
}
