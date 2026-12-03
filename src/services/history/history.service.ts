import { emit, listen } from "@tauri-apps/api/event";

class HistoryService {
	/**
	 * O histórico no banco mudou por fora das leituras ao vivo: as duas janelas releem.
	 */
	announceHistory() {
		return emit("historico");
	}

	/**
	 * Chama `handler` quando o histórico muda.
	 */
	onHistoryChanged(handler: () => void) {
		return listen("historico", handler);
	}
}

export const historyService = new HistoryService();
