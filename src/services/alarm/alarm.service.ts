import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { BaseDirectory, mkdir, readTextFile, writeTextFile } from "@tauri-apps/plugin-fs";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import type { AlarmState } from "../../types/alarm";

// o mesmo arquivo de antes, na pasta de dados do app (a do identificador `local.relogiomac`)
const FILE = "alarmes.json";
const where = { baseDir: BaseDirectory.AppData };

class AlarmService {
	// as gravações saem na ordem em que foram pedidas
	private writing: Promise<unknown> = Promise.resolve();
	private permission: Promise<boolean> | null = null;

	/**
	 * Regras, histórico e não-lidas gravados.
	 *
	 * @returns tudo vazio se o arquivo não existe ou não é legível.
	 */
	async loadAlarmState(): Promise<AlarmState> {
		try {
			const data = JSON.parse(await readTextFile(FILE, where));
			return { rules: data.rules ?? [], history: data.history ?? [], unread: data.unread ?? 0 };
		} catch {
			return { rules: [], history: [], unread: 0 };
		}
	}

	/**
	 * Grava regras, histórico e não-lidas.
	 */
	saveAlarmState(state: AlarmState): Promise<void> {
		const write = this.writing.then(async () => {
			await mkdir("", { ...where, recursive: true }).catch(() => {});
			await writeTextFile(FILE, JSON.stringify(state), where);
		});
		this.writing = write.catch(() => {});
		return write;
	}

	/**
	 * Mostra o aviso do macOS. Pede a permissão uma vez, se ainda não foi dada.
	 */
	async notify(title: string, body: string): Promise<void> {
		this.permission ??= isPermissionGranted().then(
			(granted) => granted || requestPermission().then((answer) => answer === "granted"),
		);
		if (await this.permission) sendNotification({ title, body });
	}

	/**
	 * Liga ou desliga o ponto vermelho no ícone da barra de menus.
	 */
	setTrayAlert(active: boolean) {
		return invoke<void>("set_tray_alert", { active });
	}

	/**
	 * Avisa as outras janelas de que regras ou histórico mudaram.
	 */
	announceAlarmsChanged() {
		return emit("alarmes");
	}

	/**
	 * Chama `handler` quando regras ou histórico mudam em qualquer janela.
	 */
	onAlarmsChanged(handler: () => void) {
		return listen("alarmes", handler);
	}
}

export const alarmService = new AlarmService();
