import { describe, expect, it, vi } from "vitest";
import build from "../../../src-tauri/build.rs?raw";
import plugin from "../../../src-tauri/src/bluetooth.rs?raw";
import capabilities from "../../../src-tauri/capabilities/default.json";
import { watchService } from "./watch.service";
import { xiaomiService } from "../xiaomi/xiaomi.service";

const invoke = vi.hoisted(() => vi.fn(async (_command: string, _args?: unknown) => {}));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {}, emit: async () => {} }));

const names = (block: string) => [...block.matchAll(/\b([a-z]+(?:_[a-z]+)*)\b/g)].map((m) => m[1]).sort();

// um comando fora de alguma destas listas só falharia com o app rodando
describe("módulo nativo do Bluetooth", () => {
  const declared = names(build.match(/const BLUETOOTH: &\[&str\] = &\[([^\]]*)\]/)![1]);
  const handled = names(plugin.match(/generate_handler!\[([^\]]*)\]/)![1]);

  it("o que o build declara é o que o plugin atende, e a janela tem permissão", () => {
    expect(declared).toEqual(handled);
    expect(capabilities.permissions).toContain("bluetooth:default");
  });

  it("a abstração em JS usa todos os comandos, e só os que existem", async () => {
    for (const service of [watchService, xiaomiService]) {
      const methods = Object.getOwnPropertyNames(Object.getPrototypeOf(service)).filter((name) => name !== "constructor");
      for (const name of methods) await (service as unknown as Record<string, (handler: () => void) => Promise<unknown>>)[name](() => {});
    }
    const used = invoke.mock.calls.map(([command]) => command);
    expect(used.every((command) => command.startsWith("plugin:bluetooth|") || command === "open_main")).toBe(true);
    expect(used.filter((c) => c !== "open_main").map((c) => c.split("|")[1]).sort()).toEqual(handled);
  });
});
