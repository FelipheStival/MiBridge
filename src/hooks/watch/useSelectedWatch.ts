import { MODELS } from "../../helpers/models/models.helper";
import { useConnectionStore } from "../../stores/connectionStore";
import { useWatchStore } from "../../stores/watch/watchStore";
import { useXiaomiStore } from "../../stores/xiaomiStore";

export function useSelectedWatch() {
  const devices = useWatchStore((s) => s.devices);
  const { model, selected, showAll, saved } = useConnectionStore();
  const fetched = useXiaomiStore((s) => s.fetched);

  const pattern = MODELS.find((m) => m.id === model)?.pattern;
  const watches = devices.filter((d) => showAll || pattern?.test(d.name));
  const chosen =
    watches.find((d) => d.address === selected) ?? watches.find((d) => d.address === saved?.address) ?? watches[0];
  return {
    watches,
    chosen,
    hasSavedKey: !!chosen && chosen.address === saved?.address,
    hasFetchedKey: !!chosen && fetched.some((name) => chosen.name.startsWith(name)),
  };
}
