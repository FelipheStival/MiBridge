import { useAlarms } from "../../hooks/alarm/useAlarms";
import { useHistory } from "../../hooks/database/useHistory";
import { useSavedWatchSync } from "../../hooks/watch/useSavedWatch";
import { useWatchEvents } from "../../hooks/watch/useWatch";
import { useWatchStore } from "../../stores/watch/watchStore";
import { ErrorBanner } from "../ui/ErrorBanner";
import { ErrorBoundary } from "../ui/ErrorBoundary";
import { PopoverFooter } from "./PopoverFooter";
import { PopoverHeader } from "./PopoverHeader";
import { PopoverNotifications } from "./PopoverNotifications";
import { PopoverReadings } from "./PopoverReadings";

export function Popover() {
  useWatchEvents();
  useHistory();
  useSavedWatchSync();
  useAlarms();
  const error = useWatchStore((s) => s.error);

  return (
    <div className="panel-popover">
      <ErrorBoundary>
        <PopoverHeader />
        {error && <ErrorBanner as="p">{error}</ErrorBanner>}
        <PopoverReadings />
        <PopoverNotifications />
        <PopoverFooter />
      </ErrorBoundary>
    </div>
  );
}
