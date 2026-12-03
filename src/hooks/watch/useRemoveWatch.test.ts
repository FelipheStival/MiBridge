import { beforeEach, describe, expect, it, vi } from "vitest";
import { repositories } from "../../database/repositories";
import { alarmService as alarm } from "../../services/alarm/alarm.service";
import { watchService as watch } from "../../services/watch/watch.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useUiStore } from "../../stores/uiStore";
import { initialWatchData, useWatchStore } from "../../stores/watch/watchStore";
import { removeWatch } from "./useRemoveWatch";

vi.mock("../../services/alarm/alarm.service", () => ({
  alarmService: {
    loadAlarmState: vi.fn(async () => ({ rules: [], history: [], unread: 0 })),
    saveAlarmState: vi.fn(async () => {}),
    setTrayAlert: vi.fn(async () => {}),
    announceAlarmsChanged: vi.fn(async () => {}),
  },
}));

vi.mock("../../services/watch/watch.service", () => ({
  watchService: {
    disconnectWatch: vi.fn(async () => {}),
    eraseWatchData: vi.fn(async () => {}),
    forgetKey: vi.fn(async () => {}),
    getSavedWatch: vi.fn(async () => null),
  },
}));

vi.mock("../../database/repositories", () => ({ repositories: { watch: { deleteWatchData: vi.fn(async () => {}) } } }));

const mine = { address: "a", name: "Meu" };
const other = { address: "b", name: "Outro" };

beforeEach(() => {
  vi.clearAllMocks();
  useWatchStore.setState({ ...initialWatchData, battery: { level: 50, charging: false } });
  useConnectionStore.setState({ saved: mine, target: mine, key: "digitada", selected: "a" });
  useUiStore.setState({ screen: "device" });
});

describe("removing a watch", () => {
  it("disconnects, forgets the key, clears the screen and goes home", async () => {
    useWatchStore.setState({ status: "authenticated" });
    await removeWatch(mine);
    expect(watch.disconnectWatch).toHaveBeenCalledOnce();
    expect(watch.eraseWatchData).toHaveBeenCalledOnce();
    expect(watch.forgetKey).toHaveBeenCalledOnce();
    expect(repositories.watch.deleteWatchData).toHaveBeenCalledWith("a");
    // the notification history goes with the watch; the rules stay
    expect(alarm.saveAlarmState).toHaveBeenCalledWith({ rules: [], history: [], unread: 0 });
    expect(alarm.setTrayAlert).toHaveBeenCalledWith(false);
    const { saved, target, key, selected } = useConnectionStore.getState();
    expect({ saved, target, key, selected }).toEqual({ saved: null, target: null, key: "", selected: "" });
    expect(useWatchStore.getState().battery).toBeNull();
    expect(useUiStore.getState().screen).toBe("home");
  });

  it("keeps the saved key when another watch is removed", async () => {
    useConnectionStore.setState({ target: other });
    // the Keychain still holds the other one
    vi.mocked(watch.getSavedWatch).mockResolvedValueOnce(mine);
    await removeWatch(other);
    expect(watch.forgetKey).not.toHaveBeenCalled();
    expect(watch.eraseWatchData).not.toHaveBeenCalled();
    expect(repositories.watch.deleteWatchData).not.toHaveBeenCalled();
    expect(watch.disconnectWatch).not.toHaveBeenCalled();
    expect(useConnectionStore.getState().saved).toEqual(mine);
    expect(useConnectionStore.getState().target).toBeNull();
  });

  it("keeps the key when the data cannot be erased, so removing can be tried again", async () => {
    vi.mocked(watch.eraseWatchData).mockRejectedValueOnce("Sem permissão");
    await removeWatch(mine);
    expect(watch.forgetKey).not.toHaveBeenCalled();
    expect(useWatchStore.getState().error).toBe("Sem permissão");
    expect(useConnectionStore.getState().saved).toEqual(mine);
  });

  it("stays on the watch and reports why the key could not be removed", async () => {
    vi.mocked(watch.forgetKey).mockRejectedValueOnce("Keychain bloqueado");
    await removeWatch(mine);
    expect(useWatchStore.getState().error).toBe("Keychain bloqueado");
    expect(useConnectionStore.getState().saved).toEqual(mine);
    expect(useUiStore.getState().screen).toBe("device");
  });
});
