import { MODELS } from "../helpers/models";
import { useConnectionStore } from "../stores/connectionStore";
import { useWatchStore } from "../stores/watchStore";
import { useXiaomiStore } from "../stores/xiaomiStore";

/** The watches on the list, the one picked and which keys are available for it. */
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
