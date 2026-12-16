// Test bench for the character: loads the compressed glTF, draws it with matcaps,
// plays Idle, Wave and Typing with cross-fades, turns the head toward the pointer,
// and measures what the home page will pay: bytes transferred, time to the first
// frame, frame rate. Bundled by esbuild (build.sh page).
import {
  AnimationMixer,
  Euler,
  MathUtils,
  Mesh,
  MeshBasicMaterial,
  MeshMatcapMaterial,
  PerspectiveCamera,
  Plane,
  PlaneGeometry,
  Quaternion,
  Raycaster,
  Scene,
  SRGBColorSpace,
  TextureLoader,
  Timer,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";

const MATCAPS = ["ink", "shirt", "trousers", "button", "leather", "metal", "paper", "skin", "vermilion"];
const BORROWED_MATCAP = { hair: "skin", glasses: "ink" }; // tinted by their vertex colours
const FACE = { rest: 0, blinkHalf: 1, blinkClosed: 2, happy: 3, focus: 4 }; // tiles of the 4 x 4 sprite sheet
const MOOD = {
  Idle: { face: FACE.rest, look: 1.0 },
  Wave: { face: FACE.happy, look: 0.7 },
  Typing: { face: FACE.focus, look: 0.25 },
};
const CROSS_FADE = 0.4; // seconds
const LOOK_LIMIT = { yaw: 0.6, pitch: 0.3 }; // radians
const LOOK_RESPONSE = 6; // 1/s: how fast the head catches up with the pointer
const LOOK_IDLE = 2.5; // seconds without a pointer before the head looks ahead again
const EYES_ABOVE_NECK = 0.14; // the Head bone starts at the neck
const SHADOW = { size: [0.48, 0.34], opacity: { day: 0.22, night: 0.5 } };
const FRAMING = { fov: 30, halfHeight: 0.6, halfWidth: 0.4, centre: 0.5 }; // the character is about one unit tall
const RESOLUTIONS = [1, 1.5, 2]; // device pixel ratio caps
const MODEL = new URLSearchParams(window.location.search).get("model") ?? "character"; // ?model= compares variants

const canvas = document.querySelector("canvas");
const hud = document.querySelector(".hud");

const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
renderer.outputColorSpace = SRGBColorSpace;
const scene = new Scene();
const camera = new PerspectiveCamera(FRAMING.fov, 1, 0.1, 20);
let resolution = Math.min(2, Math.max(1, Math.round(window.devicePixelRatio * 2) / 2));

const textureLoader = new TextureLoader();
const loadTexture = async (url) => {
  const texture = await textureLoader.loadAsync(url);
  texture.colorSpace = SRGBColorSpace;
  return texture;
};

const [gltf, matcaps, shadowMap] = await Promise.all([
  new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).loadAsync(`dist/${MODEL}.glb`),
  Promise.all(MATCAPS.map((name) => loadTexture(`dist/matcap-${name}.webp`))).then((list) =>
    Object.fromEntries(list.map((texture, i) => [MATCAPS[i], texture])),
  ),
  loadTexture("dist/shadow.png"),
]);

// --- Materials: one matcap material per glTF material, shared, so that a toggle
// changes every mesh that uses it. The face keeps its sprite sheet.
const materials = new Map();
let faceMap = null;
gltf.scene.traverse((object) => {
  if (!object.isMesh) {
    return;
  }
  const name = object.material.name;
  if (name === "face") {
    faceMap = object.material.map; // carries the texture transform that dequantizes its UVs
    object.material = new MeshBasicMaterial({ map: faceMap, transparent: true, depthWrite: false });
    object.renderOrder = 1;
  } else {
    const tinted = object.geometry.hasAttribute("color");
    const key = `${name}${tinted ? "" : "/plain"}`;
    if (!materials.has(key)) {
      materials.set(key, new MeshMatcapMaterial({ matcap: matcaps[BORROWED_MATCAP[name] ?? name], vertexColors: tinted }));
    }
    object.material = materials.get(key);
  }
  object.frustumCulled = false; // a skinned mesh's bounds do not follow its pose
});
scene.add(gltf.scene);

const shadow = new Mesh(
  new PlaneGeometry(...SHADOW.size),
  new MeshBasicMaterial({ map: shadowMap, transparent: true, opacity: SHADOW.opacity.day, depthWrite: false }),
);
shadow.rotation.x = -Math.PI / 2;
shadow.position.set(0, 0.0005, 0.02);
scene.add(shadow);

const keyboard = gltf.scene.getObjectByName("Keyboard");
keyboard.visible = false;
const head = gltf.scene.getObjectByName("Head");
const headPose = new Quaternion(); // the pose the animation gave the head, before it looks around

// --- Animations
const mixer = new AnimationMixer(gltf.scene);
const actions = new Map(gltf.animations.map((clip) => [clip.name, mixer.clipAction(clip)]));
let mood = "Idle";
let current = actions.get(mood);
current.play();

function play(name) {
  const next = actions.get(name);
  if (next === current) {
    return;
  }
  next.reset().setEffectiveTimeScale(1).setEffectiveWeight(1).play();
  current.crossFadeTo(next, CROSS_FADE, false);
  current = next;
  mood = name;
  keyboard.visible = name === "Typing";
}

// --- Face: blinks now and then; the mood sets the expression.
const faceOrigin = faceMap.offset.clone();
let blinkAt = 2 + Math.random() * 3;
let blinkClock = -1;

function showFace(tile) {
  faceMap.offset.set(faceOrigin.x + (tile % 4) / 4, faceOrigin.y + Math.floor(tile / 4) / 4);
}

function updateFace(elapsed, dt) {
  const base = MOOD[mood].face;
  if (base === FACE.happy) {
    blinkClock = -1;
    showFace(base);
    return;
  }
  if (blinkClock < 0 && elapsed > blinkAt) {
    blinkClock = 0;
  }
  if (blinkClock >= 0) {
    blinkClock += dt;
    if (blinkClock < 0.05 || (blinkClock >= 0.11 && blinkClock < 0.16)) {
      showFace(FACE.blinkHalf);
      return;
    }
    if (blinkClock < 0.11) {
      showFace(FACE.blinkClosed);
      return;
    }
    blinkClock = -1;
    blinkAt = elapsed + 2.5 + Math.random() * 3;
  }
  showFace(base);
}

// --- Head: turns toward the point under the pointer, on a plane in front of the
// character, on top of the animated pose.
const pointer = new Vector2();
let pointerSeen = -Infinity;
const look = { yaw: 0, pitch: 0, weight: 1 };
const raycaster = new Raycaster();
const lookPlane = new Plane(new Vector3(0, 0, 1), -0.8);
const tmp = { point: new Vector3(), eyes: new Vector3(), parent: new Quaternion(), look: new Quaternion(), turn: new Quaternion(), euler: new Euler() };

window.addEventListener("pointermove", (event) => {
  pointer.set((event.clientX / window.innerWidth) * 2 - 1, 1 - (event.clientY / window.innerHeight) * 2);
  pointerSeen = performance.now() / 1000;
});

function updateLook(elapsed, dt) {
  let yaw = 0;
  let pitch = 0;
  if (elapsed - pointerSeen < LOOK_IDLE) {
    raycaster.setFromCamera(pointer, camera);
    if (raycaster.ray.intersectPlane(lookPlane, tmp.point)) {
      head.getWorldPosition(tmp.eyes).y += EYES_ABOVE_NECK;
      const d = tmp.point.sub(tmp.eyes);
      yaw = MathUtils.clamp(Math.atan2(d.x, d.z), -LOOK_LIMIT.yaw, LOOK_LIMIT.yaw);
      pitch = MathUtils.clamp(Math.atan2(d.y, Math.hypot(d.x, d.z)), -LOOK_LIMIT.pitch, LOOK_LIMIT.pitch);
    }
  }
  const catchUp = 1 - Math.exp(-LOOK_RESPONSE * dt);
  look.yaw += (yaw - look.yaw) * catchUp;
  look.pitch += (pitch - look.pitch) * catchUp;
  look.weight += (MOOD[mood].look - look.weight) * catchUp;
  // A world rotation R applied to a bone whose parent is turned by P: q' = P⁻¹ R P q.
  tmp.euler.set(-look.pitch * look.weight, look.yaw * look.weight, 0, "YXZ");
  head.parent.getWorldQuaternion(tmp.parent);
  tmp.turn.copy(tmp.parent).invert().multiply(tmp.look.setFromEuler(tmp.euler)).multiply(tmp.parent);
  head.quaternion.premultiply(tmp.turn);
}

// --- Framing: the whole character, whatever the screen's shape.
function resize() {
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, resolution));
  renderer.setSize(width, height, false);
  camera.aspect = width / height;
  const tan = Math.tan(MathUtils.degToRad(FRAMING.fov / 2));
  const distance = Math.max(FRAMING.halfHeight / tan, FRAMING.halfWidth / (tan * camera.aspect));
  camera.position.set(0, FRAMING.centre, distance);
  camera.lookAt(0, FRAMING.centre, 0);
  camera.updateProjectionMatrix();
}
window.addEventListener("resize", resize);
resize();

// --- Measures
const frames = []; // [time, duration] of the frames of the last few seconds
let firstFrame = null;

function payload() {
  const groups = { "modèle": 0, code: 0, textures: 0, page: 0 };
  const entries = [...performance.getEntriesByType("navigation"), ...performance.getEntriesByType("resource")];
  for (const entry of entries) {
    const bytes = entry.transferSize || entry.encodedBodySize;
    const url = entry.name;
    const group = url.endsWith(".glb") ? "modèle" : url.endsWith(".js") ? "code" : /\.(webp|png)$/.test(url) ? "textures" : "page";
    groups[group] += bytes;
  }
  return groups;
}

function gpuName() {
  const gl = renderer.getContext();
  const info = gl.getExtension("WEBGL_debug_renderer_info");
  return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
}

const kib = (bytes) => `${(bytes / 1024).toFixed(0)} Kio`;

function report(now) {
  const recent = frames.filter(([t]) => now - t < 1);
  const window5 = frames.filter(([t]) => now - t < 5).map(([, d]) => d).sort((a, b) => b - a);
  const fps = recent.length;
  const worst = window5.length ? 1 / window5[Math.floor(window5.length / 100)] : 0;
  const bytes = payload();
  const total = Object.values(bytes).reduce((a, b) => a + b, 0);
  const info = renderer.info.render;
  const verdict = (ok) => (ok ? '<span class="good">✓</span>' : '<span class="bad">✗</span>');
  hud.innerHTML = [
    `<strong>${fps} i/s</strong> ${verdict(fps >= 30)}  · 1 % le plus lent : ${worst.toFixed(0)} i/s`,
    `Affiché après <strong>${(firstFrame / 1000).toFixed(2)} s</strong>`,
    `Transféré <strong>${kib(total)}</strong> ${verdict(total <= 3 * 1024 * 1024)}  · ${Object.entries(bytes).map(([k, v]) => `${k} ${kib(v)}`).join(" · ")}`,
    `${(info.triangles / 1000).toFixed(0)} k triangles · ${info.calls} appels · ${renderer.domElement.width}×${renderer.domElement.height} (×${renderer.getPixelRatio()})`,
    gpuName(),
  ].join("\n");
  window.__metrics = { fps, worst, firstFrame, bytes, total, triangles: info.triangles, calls: info.calls };
}

// --- Loop
const timer = new Timer();
timer.connect(document); // no time jump when the tab comes back
let lastReport = 0;
renderer.setAnimationLoop((timestamp) => {
  timer.update(timestamp);
  const dt = Math.min(timer.getDelta(), 0.1);
  const elapsed = timer.getElapsed();
  mixer.update(dt);
  headPose.copy(head.quaternion);
  updateLook(elapsed, dt);
  updateFace(elapsed, dt);
  renderer.render(scene, camera);
  // The mixer only writes a value that changed: give the head back the pose it
  // wrote, or the look would pile up while the animated head holds still.
  head.quaternion.copy(headPose);
  const now = performance.now() / 1000;
  if (firstFrame === null) {
    firstFrame = performance.now(); // since the navigation started
  }
  frames.push([now, dt]);
  while (frames.length && now - frames[0][0] > 5) {
    frames.shift();
  }
  if (now - lastReport > 0.5) {
    lastReport = now;
    report(now);
  }
});

// --- Controls
const setPressed = (selector, pressed) => document.querySelectorAll(selector).forEach((b) => b.setAttribute("aria-pressed", pressed(b)));

document.querySelector(".controls").addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (!button) {
    return;
  }
  if (button.dataset.play) {
    play(button.dataset.play);
    setPressed("[data-play]", (b) => String(b.dataset.play === mood));
  } else if (button.dataset.toggle === "theme") {
    const night = document.documentElement.dataset.theme !== "night";
    document.documentElement.dataset.theme = night ? "night" : "day";
    shadow.material.opacity = night ? SHADOW.opacity.night : SHADOW.opacity.day;
    button.setAttribute("aria-pressed", String(night));
  } else if (button.dataset.toggle === "shirt") {
    const red = button.getAttribute("aria-pressed") !== "true";
    materials.get("shirt").matcap = red ? matcaps.vermilion : matcaps.shirt;
    materials.get("vermilion").matcap = red ? matcaps.ink : matcaps.vermilion; // the bracelet: one red accent only
    button.setAttribute("aria-pressed", String(red));
  } else if (button.dataset.toggle === "resolution") {
    resolution = RESOLUTIONS[(RESOLUTIONS.indexOf(resolution) + 1) % RESOLUTIONS.length];
    button.textContent = `Résolution ×${resolution}`;
    resize();
  }
});
document.querySelector("[data-toggle=resolution]").textContent = `Résolution ×${resolution}`;
