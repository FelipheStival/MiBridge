import { useWatchStore } from "../../stores/watch/watchStore";
import { ErrorBanner } from "../ui/ErrorBanner";
import { DeviceHeader } from "./DeviceHeader";
import { Metrics } from "./Metrics";
import { Showcase } from "./Showcase";

export function DeviceScreen() {
  const error = useWatchStore((s) => s.error);

  return (
    <div className="dashboard">
      <DeviceHeader />
      {error && <ErrorBanner>{error}</ErrorBanner>}
      <Showcase />
      <Metrics />
    </div>
  );
}
