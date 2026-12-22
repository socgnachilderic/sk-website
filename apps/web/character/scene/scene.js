// The owner's character on the home page, drawn by three.js with matcaps: no
// lights to compute, cheap on phones. The page (Rust, through wasm-bindgen)
// mounts it on a canvas, then asks it to play an animation, to look at the
// pointer, to switch to the architect's view, and finally to free everything.
// It follows the site's theme by itself. Bundled by esbuild (build.sh).
import {
  AnimationMixer,
  Color,
  Euler,
  LoopRepeat,
  MathUtils,
  MeshBasicMaterial,
  MeshMatcapMaterial,
  PerspectiveCamera,
  Plane,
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
import { MATCAPS, MODEL } from "./assets.js";

const BORROWED_MATCAP = { hair: "skin", glasses: "ink" }; // tinted by their vertex colours
// The night outfit: the black cloth would vanish on the dark page, so the
// shirt turns red and the trousers cream, like the page's accent and ink. The
// buttons follow the trousers, the bracelet turns dark against the red sleeve,
// and the dark pieces left (belt, shoes, glasses) are lifted to stay readable.
const NIGHT = {
  shirt: { matcap: "shirt-night" },
  trousers: { matcap: "trousers-night" },
  button: { matcap: "trousers-night" },
  vermilion: { matcap: "ink", lift: 1.4 },
  ink: { lift: 1.4 },
  leather: { lift: 1.5 },
};
const FACE = { rest: 0, blinkHalf: 1, blinkClosed: 2, happy: 3, focus: 4 }; // tiles of the 4 x 4 sprite sheet
const MOOD = {
  Idle: { face: FACE.rest, look: 1.0 },
  Wave: { face: FACE.happy, look: 0.7 },
  Typing: { face: FACE.focus, look: 0.25 },
};
const WAVES = 2; // a wave is played this many times, then the character rests
const CROSS_FADE = 0.4; // seconds
const LOOK_LIMIT = { yaw: 0.6, pitch: 0.3 }; // radians
const LOOK_DISTANCE = 1.6; // the plane the pointer is projected on, in front of the character
const LOOK_RESPONSE = 6; // 1/s: how fast the head catches up with the pointer
const LOOK_IDLE = 2.5; // seconds without a pointer before the head looks ahead again
const EYES_ABOVE_NECK = 0.14; // the Head bone starts at the neck
const FRAMING = { fov: 30, halfHeight: 0.6, halfWidth: 0.4, centre: 0.5 }; // the character is about one unit tall
const MAX_PIXEL_RATIO = 2;

const loadTexture = async (loader, url) => {
  const texture = await loader.loadAsync(url);
  texture.colorSpace = SRGBColorSpace;
  return texture;
};

const isNight = () => document.documentElement.dataset.theme === "dark";

/**
 * Loads the character and starts drawing it on `canvas`. With `still`, draws a
 * single frame and stops (used to render the posters).
 */
export async function mount(canvas, { schema = false, still = false } = {}) {
  const textureLoader = new TextureLoader();
  const names = Object.keys(MATCAPS);
  const [gltf, ...textures] = await Promise.all([
    new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).loadAsync(MODEL),
    ...names.map((name) => loadTexture(textureLoader, MATCAPS[name])),
  ]);
  const matcaps = Object.fromEntries(names.map((name, i) => [name, textures[i]]));

  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, preserveDrawingBuffer: still });
  renderer.outputColorSpace = SRGBColorSpace;
  const scene = new Scene();
  const camera = new PerspectiveCamera(FRAMING.fov, 1, 0.1, 20);

  // --- Materials: one matcap material per glTF material, shared by the meshes
  // that use it. The face keeps its sprite sheet.
  const materials = new Map();
  let faceMap = null;
  gltf.scene.traverse((object) => {
    if (!object.isMesh) {
      return;
    }
    const name = object.material.name;
    object.material.dispose();
    if (name === "face") {
      faceMap = object.material.map; // carries the texture transform that dequantizes its UVs
      object.material = new MeshBasicMaterial({ map: faceMap, transparent: true, depthWrite: false });
      object.renderOrder = 1;
    } else {
      const tinted = object.geometry.hasAttribute("color");
      const key = `${name}${tinted ? "" : "/plain"}`;
      if (!materials.has(key)) {
        const material = new MeshMatcapMaterial({ vertexColors: tinted });
        material.userData.matcap = BORROWED_MATCAP[name] ?? name;
        material.userData.tinted = tinted;
        materials.set(key, material);
      }
      object.material = materials.get(key);
    }
    object.frustumCulled = false; // a skinned mesh's bounds do not follow its pose
  });
  scene.add(gltf.scene);

  let chalk = schema;
  const paint = () => {
    const night = isNight();
    for (const material of materials.values()) {
      const matcap = material.userData.matcap;
      const dress = night ? (NIGHT[matcap] ?? {}) : {};
      material.matcap = matcaps[chalk ? "chalk" : (dress.matcap ?? matcap)];
      // The vertex colours carry the hair's tint and the occlusion: the
      // architect's view is a bare outline.
      material.vertexColors = !chalk && material.userData.tinted;
      material.color = new Color().setScalar(chalk ? 1 : (dress.lift ?? 1));
      material.needsUpdate = true;
    }
  };
  paint();
  const themeWatch = new MutationObserver(paint);
  themeWatch.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });

  const keyboard = gltf.scene.getObjectByName("Keyboard");
  keyboard.visible = false;
  const head = gltf.scene.getObjectByName("Head");
  const headPose = new Quaternion(); // the pose the animation gave the head, before it looks around

  // --- Animations
  const mixer = new AnimationMixer(gltf.scene);
  const actions = new Map(gltf.animations.map((clip) => [clip.name, mixer.clipAction(clip)]));
  actions.get("Wave").setLoop(LoopRepeat, WAVES);
  let mood = "Idle";
  let current = actions.get(mood);
  current.play();

  const play = (name) => {
    const next = actions.get(name);
    if (!next || next === current) {
      return;
    }
    next.reset().setEffectiveTimeScale(1).setEffectiveWeight(1).play();
    current.crossFadeTo(next, CROSS_FADE, false);
    current = next;
    mood = name;
    keyboard.visible = name === "Typing";
  };
  mixer.addEventListener("finished", ({ action }) => {
    if (action === current) {
      play("Idle");
    }
  });

  // --- Face: blinks now and then; the mood sets the expression.
  const faceOrigin = faceMap.offset.clone();
  let blinkAt = 2 + Math.random() * 3;
  let blinkClock = -1;
  const showFace = (tile) => {
    faceMap.offset.set(faceOrigin.x + (tile % 4) / 4, faceOrigin.y + Math.floor(tile / 4) / 4);
  };
  const updateFace = (elapsed, dt) => {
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
  };

  // --- Head: turns toward the point under the pointer, on a plane in front of
  // the character, on top of the animated pose.
  const pointer = new Vector2();
  let pointerSeen = -Infinity;
  const look = { yaw: 0, pitch: 0, weight: 1 };
  const raycaster = new Raycaster();
  const lookPlane = new Plane(new Vector3(0, 0, 1), -LOOK_DISTANCE);
  const tmp = { point: new Vector3(), eyes: new Vector3(), parent: new Quaternion(), look: new Quaternion(), turn: new Quaternion(), euler: new Euler() };
  const updateLook = (elapsed, dt) => {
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
  };

  // --- Framing: the whole character, whatever the canvas's shape.
  const resize = () => {
    const width = canvas.clientWidth;
    const height = canvas.clientHeight;
    if (!width || !height) {
      return;
    }
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, MAX_PIXEL_RATIO));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    const tan = Math.tan(MathUtils.degToRad(FRAMING.fov / 2));
    const distance = Math.max(FRAMING.halfHeight / tan, FRAMING.halfWidth / (tan * camera.aspect));
    camera.position.set(0, FRAMING.centre, distance);
    camera.lookAt(0, FRAMING.centre, 0);
    camera.updateProjectionMatrix();
  };
  resize();
  const sizeWatch = new ResizeObserver(resize);
  sizeWatch.observe(canvas);

  // --- Loop, only while the canvas is on screen.
  // The page shows the canvas over its still image once it holds a picture.
  let drawn = false;
  const timer = new Timer();
  timer.connect(document); // no time jump when the tab comes back
  const frame = (timestamp) => {
    timer.update(timestamp);
    const dt = Math.min(timer.getDelta(), 0.1);
    const elapsed = timer.getElapsed();
    mixer.update(dt);
    headPose.copy(head.quaternion);
    updateLook(elapsed, dt);
    updateFace(elapsed, dt);
    renderer.render(scene, camera);
    if (!drawn) {
      drawn = true;
      canvas.classList.add("drawn");
    }
    // The mixer only writes a value that changed: give the head back the pose
    // it wrote, or the look would pile up while the animated head holds still.
    head.quaternion.copy(headPose);
  };
  const visibility = new IntersectionObserver(([entry]) => {
    renderer.setAnimationLoop(entry.isIntersecting ? frame : null);
  });
  if (still) {
    frame(0);
  } else {
    visibility.observe(canvas);
  }

  return {
    play,
    /** Looks toward a point of the page, in client pixels. */
    lookAt(x, y) {
      const rect = canvas.getBoundingClientRect();
      if (!rect.width || !rect.height) {
        return;
      }
      pointer.set(((x - rect.left) / rect.width) * 2 - 1, 1 - ((y - rect.top) / rect.height) * 2);
      pointerSeen = timer.getElapsed();
    },
    setSchema(on) {
      chalk = on;
      paint();
    },
    dispose() {
      renderer.setAnimationLoop(null);
      visibility.disconnect();
      sizeWatch.disconnect();
      themeWatch.disconnect();
      timer.dispose();
      mixer.stopAllAction();
      mixer.uncacheRoot(gltf.scene);
      gltf.scene.traverse((object) => {
        if (object.isMesh) {
          object.geometry.dispose();
          object.material.dispose();
        }
      });
      for (const material of materials.values()) {
        material.dispose();
      }
      for (const texture of [...textures, faceMap]) {
        texture.dispose();
      }
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
