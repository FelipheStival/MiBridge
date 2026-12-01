import * as THREE from "three";

// the Redmi Watch 5 Lite screen resolution
const WIDTH = 410;
const HEIGHT = 502;

/** The watch screen: a canvas used as a texture, showing the time and the live heart rate. */
export function createFace() {
  const canvas = document.createElement("canvas");
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const context = canvas.getContext("2d")!;
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 8;
  let shown = "";

  /** Redraws when something changed; returns whether it did. */
  const draw = (bpm: number | undefined, now = new Date()) => {
    const time = now.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
    const date = now.toLocaleDateString("pt-BR", { weekday: "short", day: "2-digit", month: "short" });
    const text = `${time}|${date}|${bpm ?? ""}`;
    if (text === shown) return false;
    shown = text;

    context.fillStyle = "#000";
    context.fillRect(0, 0, WIDTH, HEIGHT);
    context.textAlign = "center";
    context.fillStyle = "#8e9193";
    context.font = "500 28px 'Geist Variable', sans-serif";
    context.fillText(date.toUpperCase(), WIDTH / 2, 130);
    context.fillStyle = "#fff";
    context.font = "300 128px 'Geist Variable', sans-serif";
    context.fillText(time, WIDTH / 2, 275);
    context.font = "500 34px 'Geist Variable', sans-serif";
    context.fillStyle = "#c4c7c9";
    context.fillText(bpm ? `♥ ${bpm} bpm` : "MiBridge", WIDTH / 2, 390);
    texture.needsUpdate = true;
    return true;
  };

  return { texture, draw };
}
