import { beforeEach, describe, expect, it, vi } from "vitest";
import { xiaomiService } from "../../services/xiaomi/xiaomi.service";
import { useConnectionStore } from "../../stores/connectionStore";
import { useXiaomiStore } from "../../stores/xiaomiStore";
import { startXiaomiLogin } from "./useXiaomiLogin";

vi.mock("../../services/xiaomi/xiaomi.service", () => ({ xiaomiService: { openLogin: vi.fn(), waitLogin: vi.fn() } }));

const store = () => useXiaomiStore.getState();

beforeEach(() => {
  vi.resetAllMocks();
  useXiaomiStore.setState({ step: "idle", fetched: [], error: "" });
  useConnectionStore.setState({ key: "digitada" });
});

describe("pegar a chave pela conta Xiaomi", () => {
  it("guarda os nomes, limpa a chave digitada e volta ao começo", async () => {
    vi.mocked(xiaomiService.waitLogin).mockResolvedValue(["Meu relógio"]);
    await startXiaomiLogin();
    expect(store()).toMatchObject({ step: "idle", fetched: ["Meu relógio"], error: "" });
    expect(useConnectionStore.getState().key).toBe("");
  });

  it.each(["openLogin", "waitLogin"] as const)("falha em %s: mostra o erro, deixa tentar de novo e mantém a chave digitada", async (step) => {
    vi.mocked(xiaomiService[step]).mockRejectedValue("sem internet");
    await startXiaomiLogin();
    expect(store()).toMatchObject({ step: "idle", error: "sem internet" });
    expect(useConnectionStore.getState().key).toBe("digitada");
  });

  it("segundo clique só reabre a página", async () => {
    useXiaomiStore.setState({ step: "waiting" });
    await startXiaomiLogin();
    expect(xiaomiService.openLogin).toHaveBeenCalledOnce();
    expect(xiaomiService.waitLogin).not.toHaveBeenCalled();
    expect(store().step).toBe("waiting");
  });
});
