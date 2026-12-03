import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { RelogioEvent } from "../../types/events";
import type { ActivityFile, Known } from "../../types/export";
import type { SavedWatch } from "../../types/watch";

class WatchService {
	/**
	 * Chama `handler` a cada evento do relógio.
	 */
	onWatchEvent(handler: (event: RelogioEvent) => void) {
		return listen<RelogioEvent>("relogio", (e) => handler(e.payload));
	}

	/**
	 * Pede os aparelhos pareados; eles chegam no evento `relogio` (`found`).
	 */
	listDevices() {
		return invoke<void>("plugin:bluetooth|list_devices");
	}

	/**
	 * Procura aparelhos por perto.
	 */
	scanDevices() {
		return invoke<void>("plugin:bluetooth|scan");
	}

	/**
	 * Diz ao módulo o que está no banco: para não pedir de novo ao relógio e para a barra de menus.
	 */
	rememberHistory(known: Known) {
		return invoke<void>("plugin:bluetooth|remember", { known });
	}

	/**
	 * Conecta ao relógio. Com `key` vazia, o Rust usa a do login Xiaomi ou a do Keychain.
	 */
	connectWatch(address: string, name: string, key: string) {
		return invoke<void>("plugin:bluetooth|connect", { address, name, key });
	}

	/**
	 * Desconecta e apaga os logs.
	 */
	disconnectWatch() {
		return invoke<void>("plugin:bluetooth|disconnect");
	}

	/**
	 * O relógio salvo no Keychain, sem a chave.
	 */
	getSavedWatch() {
		return invoke<SavedWatch>("plugin:bluetooth|saved_watch");
	}

	/**
	 * Apaga a chave salva.
	 */
	forgetKey() {
		return invoke<void>("plugin:bluetooth|forget_key");
	}

	/**
	 * Apaga os logs e o que restou de versões anteriores sobre o relógio.
	 */
	eraseWatchData() {
		return invoke<void>("plugin:bluetooth|erase_watch_data");
	}

	/**
	 * Abre a janela principal a partir do painel da barra de menus.
	 */
	openMainWindow() {
		return invoke<void>("open_main");
	}

	/**
	 * Chama `handler` quando a chave salva é apagada, em qualquer das janelas.
	 */
	onWatchRemoved(handler: () => void) {
		return listen("relogio-removido", handler);
	}

	/**
	 * Pede ao relógio a lista de mostradores; ela chega no evento `relogio` (`faces`).
	 */
	listWatchfaces() {
		return invoke<void>("plugin:bluetooth|list_watchfaces");
	}

	/**
	 * Envia um `.bin` ao relógio; o andamento chega no evento `relogio` (`upload`).
	 */
	installWatchface(bin: number[]) {
		return invoke<void>("plugin:bluetooth|install_watchface", { bin });
	}

	/**
	 * Apaga um mostrador do relógio; a lista é pedida de novo quando ele confirma.
	 */
	deleteWatchface(id: string) {
		return invoke<void>("plugin:bluetooth|delete_watchface", { id });
	}

	/**
	 * Chama `handler` a cada arquivo de atividade que chega do relógio.
	 */
	onActivityFile(handler: (file: ActivityFile) => void) {
		return listen<ActivityFile>("activity-file", (e) => handler(e.payload));
	}

	/**
	 * Deixa o relógio apagar o arquivo. Só chame depois de gravá-lo no banco.
	 */
	confirmFile(fileId: number[]) {
		return invoke<void>("plugin:bluetooth|confirm_file", { fileId });
	}
}

export const watchService = new WatchService();
