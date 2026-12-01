import { useAlarms } from "../../hooks/useAlarms";
import { useSavedWatchSync } from "../../hooks/useSavedWatch";
import { useWatchEvents } from "../../hooks/useWatch";
import { useWatchStore } from "../../stores/watchStore";
import { ErrorBanner } from "../ui/ErrorBanner";
import { PopoverFooter } from "./PopoverFooter";
import { PopoverHeader } from "./PopoverHeader";
import { PopoverNotifications } from "./PopoverNotifications";
import { PopoverReadings } from "./PopoverReadings";

/** O painel da barra de menus. */
export function Popover() {
  useWatchEvents();
  useSavedWatchSync();
  useAlarms();
  const error = useWatchStore((s) => s.error);

  return (
    <div className="panel-popover">
      <PopoverHeader />
      {error && <ErrorBanner as="p">{error}</ErrorBanner>}
      <PopoverReadings />
      <PopoverNotifications />
      <PopoverFooter />
    </div>
  );
}
