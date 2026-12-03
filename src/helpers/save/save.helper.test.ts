import { describe, expect, it, vi } from "vitest";
import { saveHelper } from "./save.helper";

describe("salvar e só então confirmar", () => {
  it("confirma depois que a gravação termina", async () => {
    const order: string[] = [];
    const result = await saveHelper.saveThenConfirm(
      async () => {
        await new Promise((done) => setTimeout(done, 5));
        order.push("salvou");
      },
      async () => void order.push("confirmou"),
    );
    expect(order).toEqual(["salvou", "confirmou"]);
    expect(result).toEqual({ status: "confirmed" });
  });

  it("não confirma quando salvar falha", async () => {
    const confirm = vi.fn();
    const error = new Error("disco cheio");
    expect(await saveHelper.saveThenConfirm(() => Promise.reject(error), confirm)).toEqual({ status: "not-saved", error });
    expect(confirm).not.toHaveBeenCalled();
  });

  it("diz quando salvou mas não conseguiu confirmar", async () => {
    expect(await saveHelper.saveThenConfirm(async () => {}, () => Promise.reject("sem conexão"))).toEqual({ status: "not-confirmed", error: "sem conexão" });
  });

  it("a fila faz um de cada vez, e uma falha não a trava", async () => {
    const enqueue = saveHelper.serialQueue();
    const order: number[] = [];
    const slow = enqueue(async () => {
      await new Promise((done) => setTimeout(done, 5));
      order.push(1);
      throw new Error("x");
    });
    const fast = enqueue(async () => void order.push(2));
    await expect(slow).rejects.toThrow("x");
    await fast;
    expect(order).toEqual([1, 2]);
  });
});
