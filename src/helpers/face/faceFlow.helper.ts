export type FaceTab = "drawn" | "watch";

export type FaceFlow = { dialog: boolean; studio: boolean; tab: FaceTab; revision: number };

export type FaceFlowAction = "open" | "close" | "create" | "back" | "saved" | { tab: FaceTab };

export const closedFaceFlow: FaceFlow = { dialog: false, studio: false, tab: "drawn", revision: 0 };

export class FaceFlowHelper {
  /**
   * O próximo estado do modal e do editor. O editor abre **por cima** do modal: fechá-lo e
   * remontá-lo repetiria a animação de entrada na volta.
   */
  faceFlow(state: FaceFlow, action: FaceFlowAction): FaceFlow {
    if (typeof action === "object") return { ...state, tab: action.tab };
    switch (action) {
      case "open":
        return { ...state, dialog: true, tab: "drawn" };
      case "close":
        return { ...state, dialog: false };
      case "create":
        return { ...state, studio: true };
      case "back":
        return { ...state, studio: false };
      case "saved":
        return { ...state, studio: false, tab: "drawn", revision: state.revision + 1 };
    }
  }
}

export const faceFlowHelper = new FaceFlowHelper();
