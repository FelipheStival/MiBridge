import { useReducer, useState } from "react";
import logo from "../../assets/logo.png";
import { faceFlowHelper, closedFaceFlow, type FaceFlow, type FaceFlowAction } from "../../helpers/face/faceFlow.helper";
import { useToast } from "../../hooks/ui/useToast";
import { useUiStore } from "../../stores/uiStore";
import { AlarmDialog } from "../alarms/AlarmDialog";
import { NotificationsDialog } from "../alarms/NotificationsDialog";
import { DataDialog } from "../transfer/DataDialog";
import { WatchfaceDialog } from "../device/faces/WatchfaceDialog";
import { FaceStudio } from "../watchface/FaceStudio";
import { DataButton } from "./DataButton";
import { DeviceList } from "./DeviceList";
import { NotificationsButton } from "./NotificationsButton";

export function Sidebar() {
  const go = useUiStore((s) => s.go);
  const [alarms, setAlarms] = useState(false);
  const [notes, setNotes] = useState(false);
  const [data, setData] = useState(false);
  const [faces, dispatchFaces] = useReducer((state: FaceFlow, action: FaceFlowAction) => faceFlowHelper.faceFlow(state, action), closedFaceFlow);
  // o aviso aparece dentro do modal de mostradores: um modal cobre o que está fora dele
  const toast = useToast();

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
      <DeviceList onAlarms={() => setAlarms(true)} onFaces={() => dispatchFaces("open")} />
      <NotificationsButton onClick={() => setNotes(true)} />
      <DataButton onClick={() => setData(true)} />
      {alarms && <AlarmDialog onClose={() => setAlarms(false)} />}
      {notes && <NotificationsDialog onClose={() => setNotes(false)} />}
      {data && <DataDialog onClose={() => setData(false)} />}
      {faces.dialog && (
        <WatchfaceDialog
          notice={toast.message}
          tab={faces.tab}
          onTab={(tab) => dispatchFaces({ tab })}
          revision={faces.revision}
          onClose={() => dispatchFaces("close")}
          onCreate={() => dispatchFaces("create")}
        />
      )}
      {faces.studio && (
        <FaceStudio
          onClose={() => dispatchFaces("back")}
          onSaved={() => {
            dispatchFaces("saved");
            toast.show("Mostrador salvo");
          }}
        />
      )}
    </aside>
  );
}
