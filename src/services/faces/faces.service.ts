import { invoke } from "@tauri-apps/api/core";
import type { Spec } from "../../helpers/face/faceDesign.helper";

class FacesService {
	/**
	 * Monta o `.bin` a partir do pedido do editor. Quem guarda é a interface.
	 */
	buildWatchface(spec: Spec) {
		return invoke<number[]>("build_watchface", { spec });
	}

	/**
	 * Os mostradores que estavam em pastas já entraram no banco: a pasta é renomeada, não apagada.
	 */
	archiveSavedFaces() {
		return invoke<void>("archive_saved_faces");
	}
}

export const facesService = new FacesService();
