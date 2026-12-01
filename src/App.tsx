import { DeviceScreen } from "./components/device/DeviceScreen";
import { HomeScreen } from "./components/home/HomeScreen";
import { ErrorBanner } from "./components/ui/ErrorBanner";
import { Sidebar } from "./components/sidebar/Sidebar";
import { SetupScreen } from "./components/setup/SetupScreen";
import { PulseWaves } from "./components/watch3d/PulseWaves";
import { useSavedWatchSync } from "./hooks/useSavedWatch";
import { useAlarms } from "./hooks/useAlarms";
import { useWatchEvents } from "./hooks/useWatch";
import { useUiStore } from "./stores/uiStore";
import { useWatchStore } from "./stores/watchStore";

const SCREENS = { home: HomeScreen, setup: SetupScreen, device: DeviceScreen };

export default function App() {
  useWatchEvents();
  useSavedWatchSync();
  useAlarms();
  const screen = useUiStore((s) => s.screen);
  const error = useWatchStore((s) => s.error);
  const Screen = SCREENS[screen];

  return (
    <>
      <Sidebar />
      <div className="stage">
        <PulseWaves />
        <main>
        {/* the device screen shows its own errors */}
        {error && screen !== "device" && <ErrorBanner>{error}</ErrorBanner>}
        {/* the key restarts the entrance animation on every screen change */}
        <div key={screen} className="screen">
          <Screen />
        </div>
        </main>
      </div>
    </>
  );
}
