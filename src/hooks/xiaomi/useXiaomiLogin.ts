import { xiaomiService } from "../../services/xiaomi/xiaomi.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useXiaomiStore } from "../../stores/xiaomiStore";

export async function startXiaomiLogin() {
  const waiting = useXiaomiStore.getState().step === "waiting";
  useXiaomiStore.setState({ error: "" });
  try {
    if (!waiting) useXiaomiStore.setState({ step: "opening" });
    await xiaomiService.openLogin();
    // a second click only reopens the page; the first call is still waiting
    if (waiting) return;
    useXiaomiStore.setState({ step: "waiting" });
    useXiaomiStore.setState({ fetched: await xiaomiService.waitLogin() });
    useConnectionStore.getState().setKey("");
  } catch (error) {
    useXiaomiStore.setState({ error: String(error) });
  }
  useXiaomiStore.setState({ step: "idle" });
}

export function useXiaomiLogin() {
  return { ...useXiaomiStore(), start: startXiaomiLogin };
}
