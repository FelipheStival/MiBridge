import { useState } from "react";
import logo from "../../assets/logo.png";
import { useUiStore } from "../../stores/uiStore";
import { AlarmDialog } from "../alarms/AlarmDialog";
import { NotificationsDialog } from "../alarms/NotificationsDialog";
import { DeviceList } from "./DeviceList";
import { NotificationsButton } from "./NotificationsButton";

export function Sidebar() {
  const go = useUiStore((s) => s.go);
  const [alarms, setAlarms] = useState(false);
  const [notes, setNotes] = useState(false);

  return (
    <aside>
      <button className="brand" title="Ir para a tela inicial" onClick={() => go("home")}>
        <img src={logo} className="brand-logo" alt="" />
        MiBridge
      </button>
      <button className="add" title="Conectar um novo relógio" onClick={() => go("home")}>
        Adicionar Dispositivo<span>+</span>
      </button>
      <h2 className="label">Dispositivos</h2>
      <DeviceList onAlarms={() => setAlarms(true)} />
      <NotificationsButton onClick={() => setNotes(true)} />
      {alarms && <AlarmDialog onClose={() => setAlarms(false)} />}
      {notes && <NotificationsDialog onClose={() => setNotes(false)} />}
    </aside>
  );
}
