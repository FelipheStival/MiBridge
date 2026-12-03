import { DeviceScreen } from "./components/device/DeviceScreen";
import { HomeScreen } from "./components/home/HomeScreen";
import { ErrorBanner } from "./components/ui/ErrorBanner";
import { ErrorBoundary } from "./components/ui/ErrorBoundary";
import { Sidebar } from "./components/sidebar/Sidebar";
import { SetupScreen } from "./components/setup/SetupScreen";
import { PulseWaves } from "./components/watch3d/PulseWaves";
import { useSavedWatchSync } from "./hooks/watch/useSavedWatch";
import { useAlarmEngine } from "./hooks/alarm/useAlarmEngine";
import { useAlarms } from "./hooks/alarm/useAlarms";
import { useBackgroundProbe } from "./hooks/database/useBackgroundProbe";
import { useDatabase } from "./hooks/database/useDatabase";
import { useHistory } from "./hooks/database/useHistory";
import { useWatchEvents } from "./hooks/watch/useWatch";
import { useUiStore } from "./stores/uiStore";
import { useWatchStore } from "./stores/watch/watchStore";

const SCREENS = { home: HomeScreen, setup: SetupScreen, device: DeviceScreen };

export default function App() {
  useDatabase();
  useBackgroundProbe();
  useWatchEvents();
  useHistory();
  useSavedWatchSync();
  useAlarms();
  useAlarmEngine();
  const screen = useUiStore((s) => s.screen);
  const error = useWatchStore((s) => s.error);
  const Screen = SCREENS[screen];

  return (
    <>
      <ErrorBoundary>
        <Sidebar />
      </ErrorBoundary>
      <div className="stage">
        <PulseWaves />
        <main>
        {/* the device screen shows its own errors */}
        {error && screen !== "device" && <ErrorBanner>{error}</ErrorBanner>}
        {/* the key restarts the entrance animation on every screen change */}
        <div key={screen} className="screen">
          {/* dentro da tela com `key`: trocar de tela já limpa o erro */}
          <ErrorBoundary>
            <Screen />
          </ErrorBoundary>
        </div>
        </main>
      </div>
    </>
  );
}
