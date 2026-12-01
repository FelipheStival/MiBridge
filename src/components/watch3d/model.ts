import * as THREE from "three";

const BODY = { width: 2, height: 2.4, depth: 0.5, radius: 0.55, bevel: 0.08 };

function roundedRect(width: number, height: number, radius: number) {
  const x = -width / 2;
  const y = -height / 2;
  const shape = new THREE.Shape();
  shape.moveTo(x + radius, y);
  shape.lineTo(x + width - radius, y);
  shape.quadraticCurveTo(x + width, y, x + width, y + radius);
  shape.lineTo(x + width, y + height - radius);
  shape.quadraticCurveTo(x + width, y + height, x + width - radius, y + height);
  shape.lineTo(x + radius, y + height);
  shape.quadraticCurveTo(x, y + height, x, y + height - radius);
  shape.lineTo(x, y + radius);
  shape.quadraticCurveTo(x, y, x + radius, y);
  return shape;
}

/** A flat rounded rectangle whose texture covers it exactly once. */
function plate(width: number, height: number, radius: number) {
  const geometry = new THREE.ShapeGeometry(roundedRect(width, height, radius), 24);
  const position = geometry.attributes.position;
  const uv = geometry.attributes.uv;
  for (let i = 0; i < position.count; i++)
    uv.setXY(i, position.getX(i) / width + 0.5, position.getY(i) / height + 0.5);
  return geometry;
}

/** The strap: an oval band behind the body, from the top lug to the bottom one. */
function strap(material: THREE.Material) {
  const center = -1.15;
  const radius = { z: 1.15, y: 1.9 };
  const thickness = 0.14;
  const start = THREE.MathUtils.degToRad(24);
  const end = Math.PI * 2 - start;
  // drawn in the side view (x of the shape = depth), then extruded across the wrist
  const shape = new THREE.Shape();
  shape.absellipse(center, 0, radius.z + thickness / 2, radius.y + thickness / 2, start, end, false, 0);
  shape.absellipse(center, 0, radius.z - thickness / 2, radius.y - thickness / 2, end, start, true, 0);
  const width = 1.4;
  const geometry = new THREE.ExtrudeGeometry(shape, {
    depth: width,
    curveSegments: 96,
    bevelThickness: 0.05,
    bevelSize: 0.04,
    bevelSegments: 4,
  });
  geometry.translate(0, 0, -width / 2);
  geometry.rotateY(-Math.PI / 2);

  const group = new THREE.Group();
  group.add(new THREE.Mesh(geometry, material));
  // adjustment holes along the back
  const hole = new THREE.CylinderGeometry(0.075, 0.075, 0.03, 24).rotateX(Math.PI / 2);
  const dark = new THREE.MeshStandardMaterial({ color: 0x050506, roughness: 1 });
  for (const degrees of [196, 205, 214, 223]) {
    const angle = THREE.MathUtils.degToRad(degrees);
    const outer = { z: radius.z + thickness / 2 + 0.04, y: radius.y + thickness / 2 + 0.04 };
    const mesh = new THREE.Mesh(hole, dark);
    mesh.position.set(0, outer.y * Math.sin(angle), center + outer.z * Math.cos(angle));
    mesh.lookAt(0, mesh.position.y + Math.sin(angle) / outer.y, mesh.position.z + Math.cos(angle) / outer.z);
    group.add(mesh);
  }
  return group;
}

/** A watch in the shape of the Redmi Watch 5 Lite, built from primitives. */
export function createWatch(face: THREE.Texture) {
  const metal = new THREE.MeshStandardMaterial({ color: 0x5b5c61, metalness: 0.9, roughness: 0.32 });
  const rubber = new THREE.MeshStandardMaterial({ color: 0x222226, metalness: 0.05, roughness: 0.72 });
  const glass = new THREE.MeshPhysicalMaterial({ color: 0x020203, roughness: 0.08, clearcoat: 1 });
  const watch = new THREE.Group();

  const { width, height, depth, radius, bevel } = BODY;
  const body = new THREE.ExtrudeGeometry(roundedRect(width - bevel * 2, height - bevel * 2, radius), {
    depth: depth - bevel * 2,
    curveSegments: 32,
    bevelThickness: bevel,
    bevelSize: bevel,
    bevelSegments: 8,
  });
  body.center();
  watch.add(new THREE.Mesh(body, metal));

  const front = depth / 2;
  const cover = new THREE.Mesh(plate(width - 0.14, height - 0.14, radius - 0.05), glass);
  cover.position.z = front + 0.002;
  const screen = new THREE.Mesh(
    plate(width - 0.36, height - 0.36, radius - 0.16),
    new THREE.MeshBasicMaterial({ map: face, toneMapped: false }),
  );
  screen.position.z = front + 0.004;
  const back = new THREE.Mesh(new THREE.CylinderGeometry(0.65, 0.72, 0.1, 48).rotateX(Math.PI / 2), glass);
  back.position.z = -front - 0.03;
  watch.add(cover, screen, back);

  const button = new THREE.Mesh(new THREE.CapsuleGeometry(0.09, 0.42, 8, 24), metal);
  button.position.set(width / 2 + 0.02, 0.3, 0);
  watch.add(button, strap(rubber));
  return watch;
}
