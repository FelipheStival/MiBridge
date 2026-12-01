import * as THREE from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { drag, type Rotation } from "../../helpers/rotation";
import { createFace } from "./face";
import { createWatch } from "./model";

const SPIN = 0.5; // radians per second

/** Draws the turning watch inside `container`. Throws when WebGL is not available. */
export function createScene(container: HTMLElement, heartRate: () => number | undefined) {
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  container.append(renderer.domElement);

  const scene = new THREE.Scene();
  const generator = new THREE.PMREMGenerator(renderer);
  scene.environment = generator.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.55;
  const key = new THREE.DirectionalLight(0xffffff, 2.2);
  key.position.set(-3, 4, 5);
  const rim = new THREE.DirectionalLight(0x9fb4d0, 2.5);
  rim.position.set(4, 1, -4);
  // lights the strap and the back while they face the camera
  const fill = new THREE.DirectionalLight(0xffffff, 1.8);
  fill.position.set(-4, 2, -5);
  scene.add(key, rim, fill, new THREE.HemisphereLight(0xbfc4cc, 0x101012, 1.1));

  const camera = new THREE.PerspectiveCamera(30, 1, 0.1, 50);
  camera.position.z = 9.2;
  const face = createFace();
  const watch = createWatch(face.texture);
  // turn around the middle of watch and strap together
  watch.position.z = 0.85;
  const pivot = new THREE.Group();
  pivot.add(watch);
  scene.add(pivot);

  let rotation: Rotation = { yaw: -0.55, pitch: 0.22 };
  let pointer: { x: number; y: number } | null = null;
  const still = window.matchMedia("(prefers-reduced-motion: reduce)");
  const canvas = renderer.domElement;
  const down = (e: PointerEvent) => {
    pointer = { x: e.clientX, y: e.clientY };
    canvas.setPointerCapture(e.pointerId);
  };
  const move = (e: PointerEvent) => {
    if (!pointer) return;
    rotation = drag(rotation, e.clientX - pointer.x, e.clientY - pointer.y);
    pointer = { x: e.clientX, y: e.clientY };
  };
  const up = () => (pointer = null);
  canvas.addEventListener("pointerdown", down);
  canvas.addEventListener("pointermove", move);
  canvas.addEventListener("pointerup", up);
  canvas.addEventListener("pointercancel", up);

  const resize = new ResizeObserver(() => {
    const { clientWidth: width, clientHeight: height } = container;
    if (!width || !height) return;
    renderer.setSize(width, height);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
  });
  resize.observe(container);

  const clock = new THREE.Timer();
  renderer.setAnimationLoop((time) => {
    clock.update(time);
    // a hidden window must not make the watch jump on return
    if (!pointer && !still.matches) rotation.yaw += SPIN * Math.min(clock.getDelta(), 0.1);
    pivot.rotation.set(rotation.pitch, rotation.yaw, 0);
    face.draw(heartRate());
    renderer.render(scene, camera);
  });

  return () => {
    renderer.setAnimationLoop(null);
    resize.disconnect();
    scene.traverse((object) => {
      if (!(object instanceof THREE.Mesh)) return;
      object.geometry.dispose();
      (object.material as THREE.Material).dispose();
    });
    face.texture.dispose();
    scene.environment?.dispose();
    generator.dispose();
    renderer.dispose();
    renderer.forceContextLoss();
    canvas.remove();
  };
}
