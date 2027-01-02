import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { nearest } from './depth';
import { CAP, COVER, RAYS_GLSL, SHADE, aim, capSkins, leastOf, ledPoint, lid, optics, outlines, pierced, seen, shell, sizes } from './live';
import type { Built, Ink, Kit, Part, Spec, Vec3 } from './types';

export type View = 'room' | 'front' | 'parts';

export const LIGHT = new THREE.Color(1, 0.74, 0.4);
const SHADOW_SIZE = 1536;
/** Points of the LED the exact shadow is drawn from, a few per frame: until all are in, the live one shows. */
const RAYS = 160;
const RAYS_PER_FRAME = 8;
const GAP = 6;
/** The switch: its rim and what is pressed, scaled to its size. */
const BUTTON = [new THREE.CylinderGeometry(1, 1.04, 1, 48), new THREE.CylinderGeometry(0.66, 0.68, 1, 48)];
const SLOT = [new THREE.BoxGeometry(2, 1, 2), new THREE.BoxGeometry(1.56, 1, 1.4)];
/** Height of the buttons along the upper edge, px. */
const BAR = 64;

export const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
/** Before each frame: see `nearest`. */
export function sharpDepth(camera: THREE.PerspectiveCamera, target: THREE.Vector3) {
  camera.near = nearest(camera.position.distanceTo(target));
  camera.updateProjectionMatrix();
}
export const ease = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);

const sums = () => {
  const t = new THREE.WebGLRenderTarget(SHADOW_SIZE, SHADOW_SIZE, {
    type: THREE.HalfFloatType,
    depthBuffer: false,
    generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter,
  });
  t.texture.anisotropy = 8;
  return t;
};

/** A wall or ceiling light falls on, and the picture of the light on it. */
class Receiver {
  mesh: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>;
  /** Light past the whole lamp, and past its base alone. */
  targets = { lamp: sums(), base: sums() };
  right = new THREE.Vector3();
  up = new THREE.Vector3(0, 1, 0);
  forward = new THREE.Vector3();
  origin = new THREE.Vector3();
  /** Lit rectangle, along `right` and `up` from the origin. */
  lo = new THREE.Vector2();
  size = new THREE.Vector2(1, 1);
  /** Sides (left, bottom, right, top) past which nothing is drawn and the light is taken as free. */
  open = new THREE.Vector4(1, 1, 1, 1);

  constructor() {
    const material = new THREE.ShaderMaterial({
      side: THREE.DoubleSide,
      uniforms: {
        ...optics,
        uMap: { value: this.targets.base.texture },
        uCount: { value: 1 },
        /** 1: the shade's shadow is worked out here, from the picture. */
        uLive: { value: 1 },
        /** 0: there is no base of these sizes yet, only the shade's shadow counts. */
        uBased: { value: 0 },
        uRight: { value: this.right },
        uUp: { value: this.up },
        uForward: { value: this.forward },
        uOrigin: { value: this.origin },
        uLo: { value: this.lo },
        uSize: { value: this.size },
        uOpen: { value: this.open },
        uLed: { value: new THREE.Vector3() },
        uNorm: { value: 1 },
        /** Which way along z the LED looks. */
        uLooks: { value: -1 },
        uPower: { value: 0 },
        uLight: { value: LIGHT },
        /** A photo of the user's own wall: the lamp's place in it, its size, pixels per mm (0: none). */
        uPhoto: { value: null as THREE.Texture | null },
        uPhotoAt: { value: new THREE.Vector4() },
        uPhotoFine: { value: 0 },
        uWall: { value: new THREE.Color().setRGB(0.86, 0.79, 0.68) },
        uAmbient: { value: 0 },
        uFade: { value: new THREE.Vector2(1200, 2600) },
        uBack: { value: new THREE.Color() },
      },
      vertexShader: /* glsl */ `
        varying vec3 vP;
        void main() {
          vP = position;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }`,
      fragmentShader: /* glsl */ `
        uniform sampler2D uMap;
        uniform vec3 uRight, uUp, uForward, uOrigin, uLed, uLight, uWall, uBack;
        uniform vec2 uLo, uSize, uFade;
        uniform sampler2D uPhoto;
        uniform vec4 uPhotoAt;
        uniform float uPhotoFine;
        uniform vec4 uOpen;
        uniform float uNorm, uLooks, uPower, uAmbient, uCount;
        uniform float uLive, uBased;
        varying vec3 vP;
        ${RAYS_GLSL}
        float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
        float noise(vec2 p) {
          vec2 i = floor(p), f = fract(p);
          f = f * f * (3.0 - 2.0 * f);
          return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
        }
        void main() {
          vec2 at = vec2(dot(vP - uOrigin, uRight), dot(vP - uOrigin, uUp));
          vec2 uv = (at - uLo) / uSize;
          vec4 in_ = max(smoothstep(vec4(0.0), vec4(0.09), vec4(uv, 1.0 - uv)), 1.0 - uOpen);
          vec2 edge = in_.xy * in_.zw;
          vec3 seen = mix(vec3(1.0), texture2D(uMap, clamp(uv, 0.0, 1.0)).rgb / uCount, edge.x * edge.y * uBased);
          if (uLive > 0.0) seen *= reaches(vP);
          vec3 ray = vP - uLed;
          float d2 = dot(ray, ray);
          float falls = max(dot(ray, uForward), 0.0) / (d2 * sqrt(d2)) * uNorm;
          // An LED throws next to nothing behind itself: that is where a corner's walls end up.
          falls *= smoothstep(-0.2, 0.1, uLooks * ray.z / sqrt(d2));
          // The eye gets used to the dark: a square root keeps the far parts readable.
          float bright = 1.0 - exp(-2.3 * sqrt(falls));
          float plaster = 0.975 + 0.03 * noise(at * 0.09) + 0.02 * noise(at * 0.5);
          vec3 light = uLight * uPower * bright * (seen * 0.95 + 0.05);
          vec3 wall = uWall * plaster;
          float far = smoothstep(uFade.x, uFade.y, length(at));
          if (uPhotoFine > 0.0) {
            vec2 px = (uPhotoAt.xy + vec2(at.x, -at.y) * uPhotoFine) / uPhotoAt.zw;
            // A photo of a white wall is grey: as bright as the plain one.
            if (px == clamp(px, 0.0, 1.0)) {
              wall = texture2D(uPhoto, vec2(px.x, px.y)).rgb * 1.5;
              far = 0.0;
            }
          }
          vec3 c = wall * (uAmbient + light);
          gl_FragColor = vec4(mix(c, uBack, far), 1.0);
          #include <colorspace_fragment>
        }`,
    });
    this.mesh = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), material);
    this.mesh.frustumCulled = false;
  }

  /** `from`..`to`: extent along right and up. */
  place(origin: Vec3, right: Vec3, forward: Vec3, mesh: [number, number, number, number], lit: [number, number, number, number], open = [1, 1, 1, 1]) {
    this.open.fromArray(open);
    this.origin.set(...origin);
    this.right.set(...right);
    this.forward.set(...forward);
    const [l, b, r, t] = mesh;
    const pos = this.mesh.geometry.attributes.position as THREE.BufferAttribute;
    [[l, t], [r, t], [l, b], [r, b]].forEach(([x, y], i) => {
      const p = this.origin.clone().addScaledVector(this.right, x).addScaledVector(this.up, y);
      pos.setXYZ(i, p.x, p.y, p.z);
    });
    pos.needsUpdate = true;
    this.mesh.geometry.computeBoundingSphere();
    this.lo.set(lit[0], lit[1]);
    this.size.set(lit[2] - lit[0], lit[3] - lit[1]);
  }
}

/** The walls or the ceiling the light falls on, and the shadow the printed parts throw there. */
export class Walls {
  first = new Receiver();
  second = new Receiver();
  all = [this.first, this.second];
  /** Rays drawn so far; a shadow is done at RAYS. */
  rays = { lamp: RAYS, base: RAYS };
  private occluders = new THREE.Scene();
  private mask = new THREE.WebGLRenderTarget(SHADOW_SIZE, SHADOW_SIZE, { samples: 4 });
  private sum: { scene: THREE.Scene; camera: THREE.Camera; material: THREE.ShaderMaterial };
  private black = new THREE.MeshBasicMaterial({ color: 0x000000, side: THREE.DoubleSide });
  private red = new THREE.MeshBasicMaterial({ color: 0xff5a3c, side: THREE.DoubleSide });

  constructor() {
    this.occluders.background = new THREE.Color(1, 1, 1);
    const material = new THREE.ShaderMaterial({
      uniforms: { uMask: { value: this.mask.texture } },
      vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }',
      fragmentShader: 'uniform sampler2D uMask; varying vec2 vUv; void main() { gl_FragColor = vec4(texture2D(uMask, vUv).rgb, 1.0); }',
      blending: THREE.CustomBlending,
      blendSrc: THREE.OneFactor,
      blendDst: THREE.OneFactor,
      depthTest: false,
      depthWrite: false,
    });
    const sheet = new THREE.Scene();
    sheet.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), material));
    this.sum = { scene: sheet, camera: new THREE.Camera(), material };
  }

  /** What throws the shadow; what is loose throws a red one. */
  block(kind: 'base' | 'shade', parts: THREE.BufferGeometry[], loose: (i: number) => boolean = () => false) {
    this.occluders.children.filter((o) => o.userData.kind === kind).forEach((o) => o.removeFromParent());
    parts.forEach((g, i) => {
      const shadow = new THREE.Mesh(g, loose(i) ? this.red : this.black);
      shadow.userData.kind = kind;
      this.occluders.add(shadow);
    });
  }

  /** `bounds`: the lamp's outlines on the wall. `extent`: how far from it the picture reaches. */
  place(s: Spec, bounds: ReturnType<typeof outlines>, extent: number) {
    const ceiling = s.mode === 'ceiling';
    const reach = Math.max(...bounds.reach.map(([x, y]) => Math.hypot(x, y)));
    // Past the reach of a blacked-out shade it is dark, not free: draw as far as that begins.
    const closed = (s.blackout || s.placement.surround) && !ceiling;
    const span = closed ? reach * (s.mode === 'corner' ? 1.5 : 1.1) : Math.min(Math.max(extent * 1.9, 420), Math.max(reach * 1.4, 420));
    const big = ceiling ? 3600 : 3000;
    if (ceiling) {
      this.first.place([0, 0, s.ceiling], [-1, 0, 0], [0, 0, 1], [-big, -big, big, big], [-span, -span, span, span], [0, 0, 0, 0]);
    } else if (s.mode === 'corner') {
      const c = Math.SQRT1_2;
      const free = closed ? 0 : 1;
      this.first.place([0, 0, 0], [c, 0, c], [c, 0, -c], [0, -big, big, big], [0, -span, span, span], [0, free, free, free]);
      this.second.place([0, 0, 0], [c, 0, -c], [-c, 0, -c], [-big, -big, 0, big], [-span, -span, 0, span], [free, free, 0, free]);
    } else {
      this.first.place([0, 0, 0], [1, 0, 0], [0, 0, -1], [-big, -big, big, big], [-span, -span, span, span], closed ? [0, 0, 0, 0] : [1, 1, 1, 1]);
    }
    const led = new THREE.Vector3(0, 0, s.led_height);
    const near = ceiling ? s.ceiling - s.led_height : s.mode === 'corner' ? s.led_height * Math.SQRT1_2 : s.led_height;
    for (const r of [this.first, this.second]) {
      const u = r.mesh.material.uniforms;
      u.uLed.value.copy(led);
      u.uNorm.value = near * near * (ceiling ? 0.6 : 1);
      u.uLooks.value = ceiling ? 1 : -1;
      u.uFade.value.set(ceiling ? 1700 : 900, ceiling ? 3500 : 2500);
    }
  }

  /** Draws the lamp as seen from many points of the glowing LED onto each wall. False when all is done. */
  cast(renderer: THREE.WebGLRenderer, s: Spec, of: 'lamp' | 'base'): boolean {
    if (this.rays[of] === RAYS) return false;
    const start = this.rays[of];
    const end = Math.min(start + RAYS_PER_FRAME, RAYS);
    for (const o of this.occluders.children) o.visible = of === 'lamp' || o.userData.kind === 'base';
    const walls = s.mode === 'corner' ? [this.first, this.second] : [this.first];
    const eye = new THREE.PerspectiveCamera();
    eye.matrixAutoUpdate = false;
    const before = renderer.getRenderTarget();
    const auto = renderer.autoClear;
    for (const r of walls) {
      const back = r.forward.clone().negate();
      const target = r.targets[of];
      renderer.setRenderTarget(target);
      if (start === 0) {
        renderer.setClearColor(0x000000, 0);
        renderer.clear();
      }
      for (let i = start; i < end; i++) {
        const p = new THREE.Vector3(...ledPoint(i, s.led_spot));
        p.z += s.led_height;
        eye.matrixWorld.makeBasis(r.right, r.up, back).setPosition(p);
        const from = p.clone().sub(r.origin);
        const [x, y, d] = [from.dot(r.right), from.dot(r.up), -from.dot(r.forward)];
        const n = 0.8 / d;
        eye.projectionMatrix.makePerspective(
          (r.lo.x - x) * n, (r.lo.x + r.size.x - x) * n, (r.lo.y + r.size.y - y) * n, (r.lo.y - y) * n, 0.8, d + 5,
        );
        eye.projectionMatrixInverse.copy(eye.projectionMatrix).invert();
        eye.matrixWorldInverse.copy(eye.matrixWorld).invert();
        eye.matrixWorldAutoUpdate = false;
        renderer.autoClear = true;
        renderer.setRenderTarget(this.mask);
        renderer.render(this.occluders, eye);
        renderer.autoClear = false;
        renderer.setRenderTarget(target);
        // Smaller copies are only needed of the finished sum.
        target.texture.generateMipmaps = i === end - 1;
        renderer.render(this.sum.scene, this.sum.camera);
      }
    }
    renderer.autoClear = auto;
    renderer.setRenderTarget(before);
    this.rays[of] = end;
    return true;
  }
}

/** The camera's usual angle of view. */
export const FOV = 34;

/** The printed parts' colour: the icon's teal, in a dark, opaque filament. */
export const PRINT = 0x146350;

interface Piece {
  mesh: THREE.Mesh;
  part: Part;
  /** Pose on the printer's bed. */
  bed: { p: THREE.Vector3; q: THREE.Quaternion };
  order: number;
}

/** The glow round a light. */
export function halo(): THREE.Sprite {
  // From numbers, not from a canvas: next to the picture's texture that one arrived scrambled.
  const size = 128;
  const stops = [[0, 255, 226, 170, 1], [0.18, 255, 196, 110, 0.42], [1, 255, 170, 70, 0]];
  const pixels = new Uint8Array(size * size * 4);
  for (let i = 0; i < size * size; i++) {
    const r = Math.min(Math.hypot((i % size) + 0.5 - size / 2, Math.floor(i / size) + 0.5 - size / 2) / (size / 2), 1);
    const [a, b] = r < stops[1][0] ? stops : stops.slice(1);
    const mix = (k: number) => a[k] + ((b[k] - a[k]) * (r - a[0])) / (b[0] - a[0]);
    pixels.set([mix(1), mix(2), mix(3), mix(4) * 255], i * 4);
  }
  const glow = new THREE.DataTexture(pixels, size, size);
  glow.magFilter = glow.minFilter = THREE.LinearFilter;
  glow.needsUpdate = true;
  return new THREE.Sprite(new THREE.SpriteMaterial({ map: glow, blending: THREE.AdditiveBlending, depthWrite: false }));
}

export const CLEAR = new THREE.MeshStandardMaterial({ color: 0xdcefff, roughness: 0.08, transparent: true, opacity: 0.2, depthWrite: false, side: THREE.DoubleSide });
/** The bought tube, where the engine left room for it. */
export function clearTube(at: Kit['tube']): THREE.BufferGeometry {
  if (!at) return new THREE.BufferGeometry();
  const [outer, inner, lo, hi] = at;
  const side = [[inner, lo], [outer, lo], [outer, hi], [inner, hi], [inner, lo]].map(([r, z]) => new THREE.Vector2(r, z));
  return new THREE.LatheGeometry(side, 64).rotateX(Math.PI / 2).scale(1, -1, 1);
}

export class Room {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(FOV, 1, 5, 30000);
  private controls: OrbitControls;
  /** Everything in lamp coordinates; turned so that a table lamp stands. */
  private root = new THREE.Group();
  private walls = new Walls();
  private pieces: Record<'base' | 'shade', Piece[]> = { base: [], shade: [] };
  private materials = {
    base: new THREE.MeshStandardMaterial({ color: PRINT, roughness: 0.72, flatShading: true }),
    cover: new THREE.MeshStandardMaterial({ color: 0xf2ece0, roughness: 0.8, flatShading: true }),
    shade: new THREE.MeshStandardMaterial({ color: PRINT, roughness: 0.72, flatShading: true, side: THREE.DoubleSide }),
    test: new THREE.MeshStandardMaterial({ color: PRINT, roughness: 0.72, flatShading: true }),
    loose: new THREE.MeshStandardMaterial({ color: 0xff5a3c, emissive: 0xb02a12, roughness: 0.6, flatShading: true }),
  };
  private lamp = new THREE.PointLight(LIGHT, 0, 0, 0);
  private sky = new THREE.HemisphereLight(0xfff4e2, 0x8f7f70, 1);
  private key = new THREE.DirectionalLight(0xffffff, 1);
  private bulb = new THREE.Mesh(new THREE.SphereGeometry(2.4, 20, 14), new THREE.MeshBasicMaterial());
  private halo: THREE.Sprite;
  /** The clear tube round the light: bought, not printed. */
  private glass = new THREE.Mesh(new THREE.BufferGeometry(), CLEAR);
  private button = new THREE.Group();
  private knob: THREE.Mesh;
  private table: THREE.Mesh;
  private beds = new THREE.Group();
  private bedCentre = new THREE.Vector3();
  private bedSpan = 300;
  private bed: Vec3 = [250, 250, 250];
  /** The beds show the parts there are now. */
  private strewn = false;

  private spec?: Spec;
  /** Outlines on the wall: what the base covers, and how far light reaches. */
  bounds?: ReturnType<typeof outlines>;
  private least?: Pick<Built, 'least_half' | 'spec'>;
  private aimed?: [Spec, Ink];
  /** Shade straight from the picture, until the exact one is ready. */
  private sketch: THREE.Mesh;
  /** The cover's top and its picture, likewise. */
  private lid: THREE.Mesh[];
  /** And the cap's. */
  private cap: THREE.Mesh[];
  private sketched = '';
  private covered = '';
  /** Sizes the base has to have, and those of the one there is. */
  private wanted = '';
  private based = '';
  /** 'live': the picture moves; 'exact': the engine's shade is there. */
  private shows: 'live' | 'exact' = 'live';
  private view: View = 'room';
  /** The mode the camera was last set up for. */
  private framed?: Spec['mode'];
  private dark = true;
  private on = true;
  private power = 0;
  private spread = 0;
  private press = 0;
  private inset = { left: 0, bottom: 0 };
  private flight?: { t: number; from: [THREE.Cylindrical, THREE.Vector3, number]; to: [THREE.Cylindrical, THREE.Vector3, number] };
  private dirty = true;
  private last = 0;
  private frame = 0;
  private stopped = false;

  /** Called after each drawn frame, for what is laid over the picture. */
  onframe = () => {};
  onswitch = () => {};

  constructor(private canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.controls = new OrbitControls(this.camera, canvas);
    this.controls.enableDamping = !calm();
    this.controls.dampingFactor = 0.09;
    this.controls.minDistance = 160;
    this.controls.maxDistance = 16000;
    this.controls.addEventListener('change', () => this.touch());
    this.controls.addEventListener('start', () => (this.flight = undefined));

    this.halo = halo();

    const steel = new THREE.MeshStandardMaterial({ color: 0xc9ccd0, metalness: 0.55, roughness: 0.32 });
    const ring = new THREE.Mesh(BUTTON[0], steel);
    ring.name = 'ring';
    this.knob = new THREE.Mesh(BUTTON[1], steel);
    this.button.add(ring, this.knob);

    this.table = new THREE.Mesh(
      new THREE.CircleGeometry(520, 96),
      new THREE.MeshBasicMaterial({ color: 0x2a2b3b }),
    );
    this.table.position.z = -0.6;

    this.root.add(...this.walls.all.map((r) => r.mesh), this.lamp, this.bulb, this.halo, this.glass, this.button, this.table, this.beds);
    this.key.position.set(500, 700, 900);
    this.scene.add(this.root, this.sky, this.key);

    this.sketch = new THREE.Mesh(new THREE.BufferGeometry(), pierced(this.materials.shade, SHADE));
    this.sketch.visible = false;
    this.lid = [new THREE.Mesh(new THREE.BufferGeometry(), this.materials.cover), new THREE.Mesh(new THREE.BufferGeometry(), pierced(this.materials.base, COVER))];
    this.cap = [new THREE.Mesh(new THREE.BufferGeometry(), this.materials.cover), new THREE.Mesh(new THREE.BufferGeometry(), pierced(this.materials.base, CAP))];
    this.root.add(this.sketch, ...this.lid, ...this.cap);
    this.watchPointer();
    this.setDark(true);
    this.frame = requestAnimationFrame(this.tick);
  }

  /** The picture's frame lies over the canvas: what it has no use for goes on to the camera. */
  pass(e: PointerEvent | WheelEvent) {
    e.preventDefault();
    this.canvas.dispatchEvent(e instanceof WheelEvent ? new WheelEvent(e.type, e) : new PointerEvent(e.type, e));
  }

  dispose() {
    this.stopped = true;
    cancelAnimationFrame(this.frame);
    this.controls.dispose();
    this.renderer.dispose();
  }

  // ---- what is shown

  /** Follows a change at once: shadow and shade come straight from the picture. */
  aim(spec: Spec, ink: Ink) {
    this.aimed = [spec, ink];
    if (this.shows === 'exact') {
      this.shows = 'live';
      this.walls.rays.lamp = RAYS;
    }
    this.measure();
    this.touch();
  }

  private measure() {
    const [spec, ink] = this.aimed!;
    const z = sizes(spec, leastOf(this.least, spec));
    aim(spec, z, ink);
    // What the room and the pointer go by, with the sizes the lamp will really get.
    this.spec = { ...spec, half: z.half, led_height: z.led, disc_height: z.disc };
    this.bounds = outlines(this.spec, z);
    const shape = [spec.mode, spec.sides, z.turn, z.tall, z.half];
    const key = [...shape, spec.thickness, z.led, z.strip, z.top].join();
    this.wanted = [...shape, z.led, z.strip, z.disc].join();
    if (key !== this.sketched) {
      this.sketched = key;
      this.sketch.geometry.dispose();
      this.sketch.geometry = shell(spec, z);
      this.walls.rays.base = 0;
    }
    const cover = [...shape, spec.cover_picture, spec.placement.layout, spec.magnets, spec.magnet_d, spec.clearance, z.base].join();
    if (cover !== this.covered) {
      this.covered = cover;
      const l = lid(spec, z);
      this.lid.forEach((m, i) => {
        m.geometry.dispose();
        m.geometry = (l && [l.top, l.picture][i]) ?? new THREE.BufferGeometry();
      });
    }
    this.furnish();
    if (this.framed !== spec.mode) {
      this.look(this.view, !this.framed);
      this.framed = spec.mode;
    }
  }

  setBuilt(kind: 'base' | 'shade', built: Built) {
    for (const p of this.pieces[kind]) {
      p.mesh.removeFromParent();
      p.mesh.geometry.dispose();
    }
    this.pieces[kind] = built.parts.map((part, order) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.BufferAttribute(part.positions, 3));
      g.setIndex(new THREE.BufferAttribute(part.indices, 1));
      const mesh = new THREE.Mesh(g, this.materials[part.group]);
      this.root.add(mesh);
      return { mesh, part, order, bed: { p: new THREE.Vector3(), q: new THREE.Quaternion() } };
    });
    this.walls.block(kind, this.pieces[kind].map((p) => p.mesh.geometry), (i) => built.parts[i].group === 'loose');
    const { least_half, spec } = built;
    if (this.least?.least_half !== least_half || this.least.spec.tall !== spec.tall) {
      this.least = { least_half, spec };
      if (this.aimed) this.measure();
    }
    this.bed = built.spec.bed;
    if (kind === 'base') {
      this.placeButton(built);
      this.glass.geometry.dispose();
      this.glass.geometry = clearTube(built.kit.tube);
      const cap = new THREE.Box3();
      for (const { part, mesh } of this.pieces.base) if (part.name.startsWith('Cap')) cap.union(new THREE.Box3().setFromBufferAttribute(mesh.geometry.attributes.position as THREE.BufferAttribute));
      const skins = cap.isEmpty() ? [] : capSkins(cap, spec.cover_depth);
      this.cap.forEach((m, i) => {
        m.geometry.dispose();
        m.geometry = skins[i] ?? new THREE.BufferGeometry();
      });
      this.walls.rays.base = 0;
      const z = sizes(spec, least_half);
      this.based = [spec.mode, spec.sides, z.turn, z.tall, z.half, z.led, z.strip, z.disc].join();
    } else this.shows = 'exact';
    if (this.shows === 'exact') this.walls.rays.lamp = 0;
    this.strewn = false;
    if (this.view === 'parts') this.layOut();
    this.touch();
  }

  setView(view: View) {
    if (view === 'parts') this.layOut();
    this.view = view;
    this.look(view);
    this.touch();
  }

  get currentView() {
    return this.view;
  }

  /** Shows a photo on the wall. `at`: where the lamp hangs, in its pixels; `fine`: pixels per mm. */
  setPhoto(photo: ImageBitmap | null, at: [number, number] = [0, 0], fine = 0) {
    const u = this.walls.first.mesh.material.uniforms;
    u.uPhoto.value?.dispose();
    u.uPhoto.value?.image.close();
    u.uPhoto.value = null;
    if (photo) {
      const t = new THREE.Texture(photo);
      t.colorSpace = THREE.SRGBColorSpace;
      t.flipY = false;
      t.generateMipmaps = true;
      t.minFilter = THREE.LinearMipmapLinearFilter;
      t.anisotropy = 4;
      t.needsUpdate = true;
      u.uPhoto.value = t;
      u.uPhotoAt.value.set(...at, photo.width, photo.height);
    }
    this.photoFine = photo ? fine : 0;
    this.touch();
  }

  setOn(on: boolean) {
    this.on = on;
    this.touch();
  }

  setDark(dark: boolean) {
    this.dark = dark;
    const back = new THREE.Color(dark ? 0x141318 : 0xe4e4ec);
    this.scene.background = back;
    for (const r of this.walls.all) {
      const u = r.mesh.material.uniforms;
      u.uAmbient.value = dark ? 0.045 : 0.62;
      u.uBack.value.copy(back);
    }
    (this.table.material as THREE.MeshBasicMaterial).color.set(dark ? 0x2a2b3b : 0x9a9bb4);
    this.sky.intensity = dark ? 0.55 : 1.9;
    this.key.intensity = dark ? 0.55 : 1.6;
    this.touch();
  }

  /** Space the controls take from the canvas, so the lamp sits in the middle of the rest. */
  resize(left: number, bottom: number) {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (!w || !h) return;
    const changed = this.inset.left !== left || this.inset.bottom !== bottom;
    this.inset = { left, bottom };
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.setViewOffset(w, h, -left / 2, (bottom - BAR) / 2, w, h);
    if (changed && this.spec) this.look(this.view, true);
    this.touch();
  }

  /** A picture of the scene as it is. */
  snapshot(): Promise<Blob | null> {
    while (this.castShadow());
    this.draw();
    return new Promise((ok) => this.canvas.toBlob(ok, 'image/png'));
  }

  // ---- between wall and screen

  /** The point on the wall, in lamp coordinates, that the viewer sees at x, y. */
  private onWall(x: number, y: number): THREE.Vector3 {
    const s = this.spec!;
    if (s.mode === 'ceiling') return new THREE.Vector3(-x, y, s.ceiling);
    if (s.mode === 'corner') {
      const k = s.viewer / (s.viewer + Math.abs(x));
      return new THREE.Vector3(x * k, y * k, Math.abs(x) * k);
    }
    return new THREE.Vector3(x, y, 0);
  }

  toScreen(x: number, y: number): [number, number] | null {
    if (!this.spec) return null;
    return this.project(this.onWall(x, y));
  }

  /** A bridge on the shade and the shadow it throws, as lines on the screen. */
  bridgeLines([a, b]: [Vec3, Vec3]): [number, number][][] {
    const s = this.spec!;
    const shadow = (p: Vec3) => {
      const led = new THREE.Vector3(0, 0, s.led_height);
      const way = new THREE.Vector3(...p).sub(led);
      const down = (s.mode === 'corner' ? Math.abs(way.x) : 0) - way.z;
      const t = s.mode === 'ceiling' ? (s.ceiling - s.led_height) / way.z : down > 0 ? s.led_height / down : Infinity;
      return led.addScaledVector(way, Math.min(t, 1e4));
    };
    const lines = [
      [new THREE.Vector3(...a), new THREE.Vector3(...b)],
      [shadow(a), shadow(b)],
    ];
    return lines.map((l) => l.map((p) => this.project(p))).filter((l): l is [number, number][] => l.every(Boolean));
  }

  private project(at: THREE.Vector3): [number, number] | null {
    const p = this.root.localToWorld(at).project(this.camera);
    if (p.z > 1) return null;
    return [((p.x + 1) / 2) * this.canvas.clientWidth, ((1 - p.y) / 2) * this.canvas.clientHeight];
  }

  private ray(e: { clientX: number; clientY: number }) {
    const r = this.canvas.getBoundingClientRect();
    const c = new THREE.Raycaster();
    c.setFromCamera(
      new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2),
      this.camera,
    );
    return c;
  }

  /** Where the viewer sees the point of the wall that the pointer is on. */
  toWall(e: { clientX: number; clientY: number }): [number, number] | null {
    const s = this.spec;
    if (!s) return null;
    const hit = this.ray(e).intersectObjects(this.walls.all.map((r) => r.mesh).filter((m) => m.visible))[0];
    if (!hit) return null;
    const p = this.root.worldToLocal(hit.point.clone());
    if (s.mode === 'ceiling') return [-p.x, p.y];
    return seen(p.x, p.y, s.mode === 'corner' ? s.viewer : Infinity);
  }

  overSwitch(e: { clientX: number; clientY: number }) {
    if (this.view === 'parts') return false;
    const shown = [...this.pieces.base, ...this.pieces.shade].map((p) => p.mesh);
    const hit = this.ray(e).intersectObjects([this.button, ...shown], true)[0];
    return hit?.object.parent === this.button;
  }

  private watchPointer() {
    let down: { x: number; y: number; hit: boolean } | undefined;
    this.canvas.addEventListener('pointerdown', (e) => (down = { x: e.clientX, y: e.clientY, hit: this.overSwitch(e) }));
    this.canvas.addEventListener('pointerup', (e) => {
      if (down?.hit && Math.hypot(e.clientX - down.x, e.clientY - down.y) < 5) this.onswitch();
      down = undefined;
    });
    this.canvas.addEventListener('pointermove', (e) => {
      if (!e.buttons) this.canvas.style.cursor = this.overSwitch(e) ? 'pointer' : '';
    });
  }

  // ---- the room

  private furnish() {
    const s = this.spec!;
    const ceiling = s.mode === 'ceiling';
    this.root.rotation.x = ceiling ? -Math.PI / 2 : 0;
    this.root.updateMatrixWorld(true);
    this.walls.place(s, this.bounds!, this.extent());
    const led = new THREE.Vector3(0, 0, s.led_height);
    this.lamp.position.copy(led);
    this.bulb.position.copy(led);
    this.halo.position.copy(led);
  }

  /** How far from the lamp the picture reaches. */
  extent() {
    const s = this.spec!;
    const p = s.placement;
    const reach = Math.max(...this.bounds!.reach.map(([x, y]) => Math.hypot(x, y)));
    if (p.layout === 'ring') {
      if (s.mode === 'ceiling') return reach;
      const dead = Math.max(...this.bounds!.dead_zone.map(([x, y]) => Math.hypot(x, y)));
      return Math.min(dead + p.ring_height, reach);
    }
    return Math.min(Math.hypot(p.x, p.y) + p.width * 0.62, reach * 1.1);
  }

  private look(view: View, soon = false) {
    if (!this.spec) return;
    const s = this.spec;
    const c = this.controls;
    // The free part of the canvas decides how far away to stand.
    const w = this.canvas.clientWidth - this.inset.left;
    const h = this.canvas.clientHeight - this.inset.bottom - BAR;
    const tan = Math.tan(((FOV / 2) * Math.PI) / 180);
    let fov = FOV;
    const away = (half: number) => (half * 1.12) / (tan * Math.min(h, w) / this.canvas.clientHeight);
    const target = new THREE.Vector3();
    const eye = new THREE.Vector3();
    c.minAzimuthAngle = -Infinity;
    c.maxAzimuthAngle = Infinity;
    c.minPolarAngle = 0.02;
    c.maxPolarAngle = Math.PI - 0.02;
    if (view === 'parts') {
      target.copy(this.root.localToWorld(this.bedCentre.clone()));
      const d = away(this.bedSpan * 0.6);
      eye.copy(this.root.localToWorld(this.bedCentre.clone().add(new THREE.Vector3(0, -d * 0.62, d * 0.8))));
    } else if (s.mode === 'ceiling') {
      if (view === 'front') {
        target.set(0, s.ceiling, 0);
        // From the far side, so that the picture's top is at the top of the screen.
        eye.set(0, s.ceiling - away(this.extent()), -1);
      } else {
        target.set(0, s.ceiling * 0.56, 0);
        const d = away(Math.max(s.ceiling * 0.6, this.extent() * 0.85));
        eye.set(d * 0.3, s.ceiling * 0.34, d * 0.95);
      }
    } else {
      // With a photo of the wall, far enough to see what is round the shadow.
      const d = away(this.extent() * (this.photoFine && s.mode === 'wall' ? 1.6 : 1));
      target.set(0, 0, 0);
      if (s.mode === 'corner') {
        // The walls come towards the viewer.
        target.z = this.extent() * 0.3;
        if (view === 'front') {
          // From the viewer's eye, brought closer by zooming in: walking up would skew the picture.
          target.z = 0;
          eye.set(0, 0, s.viewer);
          fov = (Math.atan((tan * d) / s.viewer) * 360) / Math.PI;
        }
        else eye.set(d * 0.3, -d * 0.12, target.z + d * 0.95);
      } else if (view === 'front') eye.set(0, 0, d);
      else eye.set(d * 0.4, -d * 0.16, d * 0.92);
      // Never behind the wall.
      c.maxAzimuthAngle = s.mode === 'corner' ? 0.76 : 1.5;
      c.minAzimuthAngle = -c.maxAzimuthAngle;
    }
    if (soon || calm()) {
      this.camera.position.copy(eye);
      this.camera.fov = fov;
      this.camera.updateProjectionMatrix();
      c.target.copy(target);
      this.flight = undefined;
      c.update();
      if (calm()) this.spread = view === 'parts' ? 1 : 0;
    } else {
      const from = new THREE.Cylindrical().setFromVector3(this.camera.position.clone().sub(c.target));
      const to = new THREE.Cylindrical().setFromVector3(eye.sub(target));
      // The short way round.
      to.theta += Math.round((from.theta - to.theta) / (2 * Math.PI)) * 2 * Math.PI;
      this.flight = { t: 0, from: [from, c.target.clone(), this.camera.fov], to: [to, target, fov] };
    }
    this.touch();
  }

  private placeButton(b: Built) {
    const s = b.spec;
    const slot = s.switch_kind === 'slot';
    const [x, z] = slot ? [s.slot_width / 2 + s.slot_rim, s.slot_height / 2 + s.slot_rim] : [s.switch_head / 2, s.switch_head / 2];
    const [ring, knob] = this.button.children as THREE.Mesh[];
    [ring.geometry, knob.geometry] = slot ? SLOT : BUTTON;
    ring.scale.set(x, 1.8, z);
    ring.position.y = 0.9;
    knob.scale.set(x, 4, z);
    this.button.position.set(Math.cos(b.switch.angle) * b.switch.from, Math.sin(b.switch.angle) * b.switch.from, b.switch.z);
    this.button.rotation.z = b.switch.angle - Math.PI / 2;
  }

  /** Spreads the parts over printer beds. */
  private layOut() {
    if (this.strewn) return;
    this.strewn = true;
    const [bw, bd] = this.bed;
    const all = [...this.pieces.shade, ...this.pieces.base].filter((p) => p.part.group !== 'loose');
    const m = new THREE.Matrix4();
    const v = new THREE.Vector3();
    let [x, y, row, bed] = [0, 0, 0, 0];
    const shelf = all.filter((p) => !p.part.inside).sort((a, b) => b.part.size[1] - a.part.size[1]);
    for (const p of shelf) {
      const t = p.part.turn;
      m.set(t[0][0], t[0][1], t[0][2], t[0][3], t[1][0], t[1][1], t[1][2], t[1][3], t[2][0], t[2][1], t[2][2], t[2][3], 0, 0, 0, 1);
      const lo = new THREE.Vector3(Infinity, Infinity, Infinity);
      const pos = p.part.positions;
      for (let i = 0; i < pos.length; i += 3) lo.min(v.set(pos[i], pos[i + 1], pos[i + 2]).applyMatrix4(m));
      const [w, d] = p.part.size;
      if (x > 0 && x + w > bw - GAP) [x, y, row] = [0, y + row + GAP, 0];
      if ((x > 0 || y > 0) && y + d > bd - GAP) [x, y, row, bed] = [0, 0, 0, bed + 1];
      p.bed.q.setFromRotationMatrix(m);
      p.bed.p.set(t[0][3] - lo.x + x + GAP / 2 + bed * (bw + 30), t[1][3] - lo.y + y + GAP / 2, t[2][3] - lo.z);
      x += w + GAP;
      row = Math.max(row, d);
    }
    // The bridges and loose bits stay where they are in the lamp.
    for (const o of this.beds.children as THREE.Mesh[]) o.geometry.dispose();
    this.beds.clear();
    const wide = (bed + 1) * (bw + 30) - 30;
    const mid = new THREE.Vector3(wide / 2, bd / 2, 0);
    for (let i = 0; i <= bed; i++) {
      const plate = new THREE.Mesh(new THREE.PlaneGeometry(bw, bd), new THREE.MeshBasicMaterial({ color: 0x2f3042, transparent: true }));
      plate.position.set(i * (bw + 30) + bw / 2, bd / 2, -0.5);
      const lines: number[] = [];
      for (let k = 0; k <= bw + 0.1; k += bw / 10) lines.push(k, 0, 0, k, bd, 0);
      for (let k = 0; k <= bd + 0.1; k += bd / 10) lines.push(0, k, 0, bw, k, 0);
      const grid = new THREE.LineSegments(
        new THREE.BufferGeometry().setAttribute('position', new THREE.Float32BufferAttribute(lines, 3)),
        new THREE.LineBasicMaterial({ color: 0x74769a, transparent: true }),
      );
      grid.position.set(i * (bw + 30), 0, -0.3);
      this.beds.add(plate, grid);
    }
    for (const p of shelf) p.bed.p.sub(mid);
    this.pieces.base.forEach((p, i, base) => {
      if (p.part.inside) p.bed = base[i - 1].bed;
    });
    for (const o of this.beds.children) o.position.sub(mid);
    this.bedCentre.set(0, 0, 0);
    this.bedSpan = Math.max(wide, bd);
    if (this.view === 'parts' && this.spread === 1) this.look('parts', true);
  }

  // ---- light

  private castShadow(): boolean {
    // The live shadow stands on the base's: that one first.
    const more = this.walls.cast(this.renderer, this.spec!, this.based === this.wanted && this.walls.rays.base < RAYS ? 'base' : 'lamp');
    if (more) this.touch();
    return more;
  }

  // ---- drawing

  private touch() {
    this.dirty = true;
  }

  private photoFine = 0;

  private tick = (now: number) => {
    if (this.stopped) return;
    this.frame = requestAnimationFrame(this.tick);
    const dt = Math.min((now - this.last) / 1000, 0.05);
    this.last = now;
    const parts = this.view === 'parts';
    const go = (v: number, to: number, seconds: number) => {
      if (v === to) return v;
      this.dirty = true;
      const step = calm() ? 1 : dt / seconds;
      return v < to ? Math.min(v + step, to) : Math.max(v - step, to);
    };
    this.power = go(this.power, this.on && !parts ? 1 : 0, 0.55);
    this.spread = go(this.spread, parts ? 1 : 0, 1.1);
    this.press = go(this.press, this.on ? 1 : 0, 0.12);
    if (this.flight) {
      const f = this.flight;
      f.t = Math.min(f.t + dt / 0.95, 1);
      const k = ease(f.t);
      const { lerp } = THREE.MathUtils;
      const [a, b] = [f.from[0], f.to[0]];
      this.controls.target.lerpVectors(f.from[1], f.to[1], k);
      // Round the target, not straight through: under the ceiling the picture turns upright on the way.
      this.camera.position.setFromCylindricalCoords(lerp(a.radius, b.radius, k), lerp(a.theta, b.theta, k), lerp(a.y, b.y, k)).add(this.controls.target);
      this.camera.lookAt(this.controls.target);
      this.camera.fov = lerp(f.from[2], f.to[2], k);
      this.camera.updateProjectionMatrix();
      if (f.t === 1) this.flight = undefined;
      this.dirty = true;
    } else this.controls.update(); // its limits are those of the view the camera is flying to
    if (this.dirty && this.spec) this.draw();
  };

  private draw() {
    const s = this.spec;
    if (!s) return;
    this.dirty = false;
    this.castShadow();
    const live = this.shows === 'live';
    // The exact shadow takes over once it is as smooth as the live one.
    const drawn = live || this.walls.rays.lamp < RAYS ? 'base' : 'lamp';
    for (const r of this.walls.all) {
      const u = r.mesh.material.uniforms;
      u.uMap.value = r.targets[drawn].texture;
      u.uCount.value = Math.max(this.walls.rays[drawn], 1);
      u.uLive.value = drawn === 'base' ? 1 : 0;
      u.uBased.value = drawn === 'lamp' || (this.based === this.wanted && this.walls.rays.base > 0) ? 1 : 0;
    }
    this.sketch.visible = live && this.spread < 0.05;
    for (const m of this.lid) m.visible = this.sketch.visible && this.based === this.wanted;
    const capped = s.cap_picture && s.cover_picture === 'inlay' && s.mode !== 'ceiling' && s.placement.layout === 'flat';
    for (const m of this.cap) m.visible = capped && this.lid[0].visible;
    const all = [...this.pieces.shade, ...this.pieces.base];
    const n = all.length;
    all.forEach((p, i) => {
      const t = ease(Math.min(Math.max(this.spread * 1.6 - (i / n) * 0.6, 0), 1));
      const stays = p.part.name.startsWith('Magnet frame') && this.based === this.wanted;
      p.mesh.visible = !live || stays || p.part.group === 'base' || p.part.group === 'cover' || this.spread >= 0.05;
      if (p.part.group === 'loose') {
        p.mesh.visible = !live && this.spread < 0.05;
        return;
      }
      if (/^(Cover|Cap) picture/.test(p.part.name) && this.sketch.visible) p.mesh.visible = false;
      p.mesh.position.set(0, 0, 0).lerp(p.bed.p, t);
      p.mesh.position.z += Math.sin(t * Math.PI) * 90;
      p.mesh.quaternion.identity().slerp(p.bed.q, t);
    });
    const room = 1 - Math.min(this.spread * 2.2, 1);
    const glow = this.power * this.power * (3 - 2 * this.power);
    for (const r of this.walls.all) {
      const u = r.mesh.material.uniforms;
      u.uPhotoFine.value = s.mode === 'wall' ? this.photoFine : 0;
      u.uPower.value = glow * (this.dark ? 1.15 : 0.62);
      u.uAmbient.value = (this.dark ? 0.045 : 0.62) * (this.dark ? 1 : room * 0.35 + 0.65);
      r.mesh.visible = room > 0 && (r === this.walls.first || s.mode === 'corner');
    }
    this.table.visible = s.mode === 'ceiling' && room > 0;
    this.beds.visible = this.spread > 0.02;
    for (const o of this.beds.children) {
      const m = (o as THREE.Mesh).material as THREE.Material;
      m.opacity = Math.min(this.spread * 1.6, 1) * (o instanceof THREE.LineSegments ? 0.55 : this.dark ? 0.5 : 0.85);
    }
    // Black parts are right for the lamp but hard to make out on a printer's bed.
    for (const m of [this.materials.base, this.materials.shade, this.sketch.material as THREE.MeshStandardMaterial]) m.color.set(PRINT).lerp(new THREE.Color(0x3fbd97), Math.min(this.spread * 1.5, 1));
    this.lamp.intensity = glow * 3.2;
    this.sky.intensity = (this.dark ? 0.55 : 1.9) + (this.dark ? this.spread * 1.5 : 0) + glow * 0.25;
    this.key.intensity = (this.dark ? 0.55 : 1.6) + (this.dark ? this.spread * 1.7 : 0);
    const bulb = this.bulb.material as THREE.MeshBasicMaterial;
    bulb.color.setRGB(0.5 + glow * 0.5, 0.48 + glow * 0.42, 0.42 + glow * 0.2);
    this.halo.material.opacity = glow;
    this.halo.scale.setScalar(s.mode === 'ceiling' ? 60 : 85);
    this.halo.visible = glow > 0;
    this.bulb.visible = this.button.visible = this.glass.visible = this.spread < 0.03;
    this.knob.position.y = 2 + 1.8 - this.press * 1.4;
    sharpDepth(this.camera, this.controls.target);
    this.renderer.render(this.scene, this.camera);
    this.onframe();
  }
}
