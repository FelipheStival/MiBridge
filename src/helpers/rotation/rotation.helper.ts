export type Rotation = { yaw: number; pitch: number };

export const MAX_PITCH = 0.8;
const RADIANS_PER_PIXEL = 0.01;

export class RotationHelper {
  /**
   * The rotation after dragging the pointer by (dx, dy) pixels.
   */
  drag(from: Rotation, dx: number, dy: number): Rotation {
    const pitch = from.pitch + dy * RADIANS_PER_PIXEL;
    return {
      yaw: from.yaw + dx * RADIANS_PER_PIXEL,
      pitch: Math.min(MAX_PITCH, Math.max(-MAX_PITCH, pitch)),
    };
  }
}

export const rotationHelper = new RotationHelper();
