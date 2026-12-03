import { invoke } from "@tauri-apps/api/core";
import type { ActivityFile, FaceFile } from "../../types/export";

class ExportService {
	/**
	 * Os arquivos que estavam em `atividade/`, interpretados pelo Rust.
	 */
	exportActivityFiles() {
		return invoke<ActivityFile[]>("export_activity_files");
	}

	/**
	 * Já estão no banco: a pasta é renomeada, não apagada.
	 */
	archiveActivityFiles() {
		return invoke<void>("archive_activity_files");
	}

	/**
	 * Os mostradores guardados em `mostradores/`, com os bytes.
	 */
	exportSavedFaces() {
		return invoke<FaceFile[]>("export_saved_faces");
	}
}

export const exportService = new ExportService();
