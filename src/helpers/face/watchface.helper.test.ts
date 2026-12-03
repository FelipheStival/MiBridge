import { describe, expect, it } from "vitest";
import { watchfaceHelper } from "./watchface.helper";

function face(id = "123456789012", name = "Teste", size = 0x300) {
  const bytes = new Uint8Array(size);
  bytes.set([0x5a, 0xa5, 0x34, 0x12]);
  bytes.set(new TextEncoder().encode(id), 0x28);
  bytes.set(new TextEncoder().encode(name), 0x68);
  return bytes;
}

describe("readFace", () => {
  it("lê o id e o nome gravados no arquivo", () => {
    expect(watchfaceHelper.readFace(face())).toEqual({ id: "123456789012", name: "Teste" });
  });

  it("aceita um nome com acento", () => {
    expect(watchfaceHelper.readFace(face("1", "Relógio"))?.name).toBe("Relógio");
  });

  it("recusa o que não é um mostrador", () => {
    expect(watchfaceHelper.readFace(new Uint8Array(0x300))).toBeNull();
    expect(watchfaceHelper.readFace(new Uint8Array([0x5a, 0xa5, 0x34, 0x12]))).toBeNull();
    expect(watchfaceHelper.readFace(face("abc"))).toBeNull();
    expect(watchfaceHelper.readFace(face(""))).toBeNull();
  });
});

describe("uploadLabel", () => {
  const upload = { state: "sending", percent: 40, id: "1", name: "x", message: null } as const;

  it("mostra a porcentagem enquanto envia", () => {
    expect(watchfaceHelper.uploadLabel(upload)).toBe("Enviando… 40%");
  });

  it("usa a mensagem do Rust quando há uma", () => {
    expect(watchfaceHelper.uploadLabel({ ...upload, state: "failed", message: "recusou" })).toBe("recusou");
    expect(watchfaceHelper.uploadLabel({ ...upload, state: "failed" })).toBe("O envio falhou.");
    expect(watchfaceHelper.uploadLabel({ ...upload, state: "installed" })).toBe("Instalado no relógio.");
    expect(watchfaceHelper.uploadLabel({ ...upload, state: "unconfirmed" })).toContain("não confirmou");
  });
});
