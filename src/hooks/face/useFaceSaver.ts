import { useState } from "react";
import { faceDesignHelper, type Widget } from "../../helpers/face/faceDesign.helper";
import { faceRenderHelper, type Background, type Glyphs } from "../../helpers/face/faceRender.helper";
import { databaseQueue } from "../../database/queue";
import { repositories } from "../../database/repositories";
import { facesService } from "../../services/faces/faces.service";

export function useFaceSaver() {
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const save = async (id: string, name: string, bg: Background, widgets: Widget[], glyphs: Glyphs[], layer: HTMLCanvasElement) => {
    setError(null);
    setBusy(true);
    try {
      const { previewPng, ...images } = faceRenderHelper.exportImages(bg, widgets, glyphs, layer);
      const bin = await facesService.buildWatchface({ id, name, ...images, ...faceDesignHelper.assemble(widgets, glyphs.map((g) => faceRenderHelper.toRendered(g)), faceRenderHelper.exportDrawing(layer)) });
      await databaseQueue(() => repositories.faces.saveFace({ id, name, bin, previewPng }, Math.floor(Date.now() / 1000)));
      return true;
    } catch (e) {
      setError(String(e));
      return false;
    } finally {
      setBusy(false);
    }
  };

  return { save, busy, error };
}
