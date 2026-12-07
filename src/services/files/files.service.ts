import { BaseDirectory, writeTextFile } from "@tauri-apps/plugin-fs";

class FilesService {
	/**
	 * Grava um arquivo na pasta Downloads. O nome precisa começar com "MiBridge-": é o que a
	 * permissão do app libera (`capabilities/default.json`).
	 */
	writeDownload(name: string, content: string) {
		return writeTextFile(name, content, { baseDir: BaseDirectory.Download });
	}
}

export const filesService = new FilesService();
