export type Rotation = { yaw: number; pitch: number };

export const MAX_PITCH = 0.8;
const RADIANS_PER_PIXEL = 0.01;

/** The rotation after dragging the pointer by (dx, dy) pixels. */
export function drag(from: Rotation, dx: number, dy: number): Rotation {
  const pitch = from.pitch + dy * RADIANS_PER_PIXEL;
  return {
    yaw: from.yaw + dx * RADIANS_PER_PIXEL,
    pitch: Math.min(MAX_PITCH, Math.max(-MAX_PITCH, pitch)),
  };
}
