import { invoke } from "@tauri-apps/api/core";

class XiaomiService {
	/**
	 * Abre a página de login da Xiaomi; reaproveita o link pendente, se houver.
	 */
	openLogin() {
		return invoke<void>("plugin:bluetooth|xiaomi_open");
	}

	/**
	 * Espera a autorização.
	 *
	 * @returns os nomes dos relógios, nunca as chaves.
	 */
	waitLogin() {
		return invoke<string[]>("plugin:bluetooth|xiaomi_wait");
	}
}

export const xiaomiService = new XiaomiService();
