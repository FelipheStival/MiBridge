import * as THREE from "three";

const fragment = /* glsl */ `
  uniform vec2 origin;   // device pixels, from the bottom left
  uniform float scale;   // device pixels per CSS pixel
  uniform float reach;
  uniform float time;
  uniform float strength;

  void main() {
    float radius = length(gl_FragCoord.xy - origin) / scale;
    // one thin ring every 120 px, moving outwards
    float offset = abs(fract(radius / 120.0 - time * 0.45) - 0.5) * 120.0;
    float ring = 1.0 - smoothstep(0.4, 1.6, offset);
    float fade = smoothstep(60.0, 150.0, radius) * (1.0 - smoothstep(0.0, reach, radius));
    float alpha = ring * fade * strength;
    gl_FragColor = vec4(vec3(alpha), alpha); // premultiplied white
  }
`;

/**
 * Flat pulse rings filling `container`, spreading from the center of the element that
 * `anchor` returns. Nothing is drawn while there is no anchor.
 */
export function createPulse(container: HTMLElement, anchor: () => Element | null) {
  const renderer = new THREE.WebGLRenderer({ alpha: true });
  const scale = Math.min(window.devicePixelRatio, 2);
  renderer.setPixelRatio(scale);
  container.append(renderer.domElement);

  const uniforms = {
    origin: { value: new THREE.Vector2() },
    scale: { value: scale },
    reach: { value: 1 },
    time: { value: 0 },
    strength: { value: 0 },
  };
  const geometry = new THREE.PlaneGeometry(2, 2);
  const material = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: "void main() { gl_Position = vec4(position, 1.0); }",
    fragmentShader: fragment,
    blending: THREE.NoBlending,
  });
  const scene = new THREE.Scene().add(new THREE.Mesh(geometry, material));
  const camera = new THREE.Camera();

  const resize = new ResizeObserver(() => {
    const { clientWidth: width, clientHeight: height } = container;
    renderer.setSize(width, height);
    uniforms.reach.value = Math.hypot(width, height) * 0.75;
  });
  resize.observe(container);

  renderer.setAnimationLoop((now) => {
    const box = anchor()?.getBoundingClientRect();
    // fades in and out as screens change
    uniforms.strength.value += ((box ? 0.16 : 0) - uniforms.strength.value) * 0.06;
    if (box) {
      const area = container.getBoundingClientRect();
      uniforms.origin.value
        .set(box.left + box.width / 2 - area.left, area.bottom - (box.top + box.height / 2))
        .multiplyScalar(scale);
    }
    uniforms.time.value = now / 1000;
    renderer.render(scene, camera);
  });

  return () => {
    renderer.setAnimationLoop(null);
    resize.disconnect();
    geometry.dispose();
    material.dispose();
    renderer.dispose();
    renderer.forceContextLoss();
    renderer.domElement.remove();
  };
}
