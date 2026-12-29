import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import type { Built, Part, Report, Spec, Vec3 } from './types';

export type View = 'room' | 'front' | 'parts';

const LIGHT = new THREE.Color(1, 0.74, 0.4);
const SHADOW_SIZE = 1536;
/** Points of the LED the shadow is drawn from: the first lot at once, the rest while nothing moves. */
const RAYS = 160;
const RAYS_PER_FRAME = 8;
/** Radius of the part of an LED that glows, mm. */
const GLOW = 1.4;
const GAP = 6;
/** Height of the buttons along the upper edge, px. */
const BAR = 64;

const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const ease = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);

/** A wall or ceiling light falls on, and the picture of the light on it. */
class Receiver {
  mesh: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>;
  target = new THREE.WebGLRenderTarget(SHADOW_SIZE, SHADOW_SIZE, {
    type: THREE.HalfFloatType,
    depthBuffer: false,
    generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter,
  });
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
    this.target.texture.anisotropy = 8;
    const material = new THREE.ShaderMaterial({
      side: THREE.DoubleSide,
      uniforms: {
        uMap: { value: this.target.texture },
        uCount: { value: 1 },
        uRight: { value: this.right },
        uUp: { value: this.up },
        uForward: { value: this.forward },
        uOrigin: { value: this.origin },
        uLo: { value: this.lo },
        uSize: { value: this.size },
        uOpen: { value: this.open },
        uLed: { value: new THREE.Vector3() },
        uNorm: { value: 1 },
        uPower: { value: 0 },
        uLight: { value: LIGHT },
        uWall: { value: new THREE.Color() },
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
        uniform vec4 uOpen;
        uniform float uNorm, uPower, uAmbient, uCount;
        varying vec3 vP;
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
          vec3 seen = mix(vec3(1.0), texture2D(uMap, clamp(uv, 0.0, 1.0)).rgb / uCount, edge.x * edge.y);
          vec3 ray = vP - uLed;
          float d2 = dot(ray, ray);
          float falls = max(dot(ray, uForward), 0.0) / (d2 * sqrt(d2)) * uNorm;
          // The eye gets used to the dark: a square root keeps the far parts readable.
          float bright = 1.0 - exp(-2.3 * sqrt(falls));
          float plaster = 0.975 + 0.03 * noise(at * 0.09) + 0.02 * noise(at * 0.5);
          vec3 light = uLight * uPower * bright * (seen * 0.95 + 0.05);
          vec3 c = uWall * plaster * (uAmbient + light);
          float far = smoothstep(uFade.x, uFade.y, length(at));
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

/** The printed parts' colour: the icon's teal, in a dark, opaque filament. */
const PRINT = 0x146350;

interface Piece {
  mesh: THREE.Mesh;
  part: Part;
  /** Pose on the printer's bed. */
  bed: { p: THREE.Vector3; q: THREE.Quaternion };
  order: number;
}

export class Room {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(34, 1, 5, 30000);
  private controls: OrbitControls;
  /** Everything in lamp coordinates; turned so that a table lamp stands. */
  private root = new THREE.Group();
  private first = new Receiver();
  private second = new Receiver();
  private pieces: Record<'base' | 'shade', Piece[]> = { base: [], shade: [] };
  private occluders = new THREE.Scene();
  private mask = new THREE.WebGLRenderTarget(SHADOW_SIZE, SHADOW_SIZE, { samples: 4 });
  private sum: { scene: THREE.Scene; camera: THREE.Camera; material: THREE.ShaderMaterial };
  private black = new THREE.MeshBasicMaterial({ color: 0x000000, side: THREE.DoubleSide });
  private red = new THREE.MeshBasicMaterial({ color: 0xff5a3c, side: THREE.DoubleSide });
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
  private button = new THREE.Group();
  private knob: THREE.Mesh;
  private table: THREE.Mesh;
  private beds = new THREE.Group();
  private bedCentre = new THREE.Vector3();
  private bedSpan = 300;

  private spec?: Spec;
  private report?: Report;
  private view: View = 'room';
  /** The mode the camera was last set up for. */
  private framed?: Spec['mode'];
  private dark = true;
  private on = true;
  private power = 0;
  private spread = 0;
  private press = 0;
  private inset = { left: 0, bottom: 0 };
  private flight?: { t: number; from: [THREE.Vector3, THREE.Vector3]; to: [THREE.Vector3, THREE.Vector3] };
  /** Rays drawn so far; the shadow is done at RAYS. */
  private rays = RAYS;
  private fine = true;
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

    const glow = document.createElement('canvas');
    glow.width = glow.height = 128;
    const g = glow.getContext('2d')!;
    const fade = g.createRadialGradient(64, 64, 0, 64, 64, 64);
    fade.addColorStop(0, 'rgba(255,226,170,1)');
    fade.addColorStop(0.18, 'rgba(255,196,110,.42)');
    fade.addColorStop(1, 'rgba(255,170,70,0)');
    g.fillStyle = fade;
    g.fillRect(0, 0, 128, 128);
    this.halo = new THREE.Sprite(
      new THREE.SpriteMaterial({ map: new THREE.CanvasTexture(glow), blending: THREE.AdditiveBlending, depthWrite: false }),
    );

    const steel = new THREE.MeshStandardMaterial({ color: 0xc9ccd0, metalness: 0.55, roughness: 0.32 });
    const ring = new THREE.Mesh(new THREE.CylinderGeometry(1, 1.04, 1, 48), steel);
    ring.name = 'ring';
    this.knob = new THREE.Mesh(new THREE.CylinderGeometry(0.66, 0.68, 1, 48), steel);
    this.button.add(ring, this.knob);

    this.table = new THREE.Mesh(
      new THREE.CircleGeometry(520, 96),
      new THREE.MeshBasicMaterial({ color: 0x2a2b3b }),
    );
    this.table.position.z = -0.6;

    this.root.add(this.first.mesh, this.second.mesh, this.lamp, this.bulb, this.halo, this.button, this.table, this.beds);
    this.key.position.set(500, 700, 900);
    this.scene.add(this.root, this.sky, this.key);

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

    this.watchPointer();
    this.setDark(true);
    this.frame = requestAnimationFrame(this.tick);
  }

  dispose() {
    this.stopped = true;
    cancelAnimationFrame(this.frame);
    this.controls.dispose();
    this.renderer.dispose();
  }

  // ---- what is shown

  setBuilt(kind: 'base' | 'shade', built: Built, fine: boolean) {
    for (const p of this.pieces[kind]) {
      p.mesh.removeFromParent();
      p.mesh.geometry.dispose();
    }
    this.occluders.children.filter((o) => o.userData.kind === kind).forEach((o) => o.removeFromParent());
    this.pieces[kind] = built.parts.map((part, order) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.BufferAttribute(part.positions, 3));
      g.setIndex(new THREE.BufferAttribute(part.indices, 1));
      const mesh = new THREE.Mesh(g, this.materials[part.group]);
      this.root.add(mesh);
      const shadow = new THREE.Mesh(g, part.group === 'loose' ? this.red : this.black);
      shadow.userData.kind = kind;
      this.occluders.add(shadow);
      return { mesh, part, order, bed: { p: new THREE.Vector3(), q: new THREE.Quaternion() } };
    });
    this.spec = built.spec;
    if (kind === 'base') this.placeButton(built);
    if (built.report) this.report = built.report;
    this.fine = fine;
    this.layOut();
    this.furnish();
    // Only the shade's report says how far the picture reaches.
    if (kind === 'shade' && this.framed !== built.spec.mode) {
      this.look(this.view, !this.framed);
      this.framed = built.spec.mode;
    }
    this.rays = 0;
    this.touch();
  }

  setView(view: View) {
    this.view = view;
    this.look(view);
    this.touch();
  }

  get currentView() {
    return this.view;
  }

  setOn(on: boolean) {
    this.on = on;
    this.touch();
  }

  setDark(dark: boolean) {
    this.dark = dark;
    const back = new THREE.Color(dark ? 0x141318 : 0xe4e4ec);
    this.scene.background = back;
    for (const r of [this.first, this.second]) {
      const u = r.mesh.material.uniforms;
      u.uWall.value.setRGB(0.86, 0.79, 0.68);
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
    while (this.fine && this.rays < RAYS) this.castShadow();
    this.draw();
    return new Promise((ok) => this.canvas.toBlob(ok, 'image/png'));
  }

  // ---- between wall and screen

  /** A point on the unfolded wall, in lamp coordinates. */
  private onWall(x: number, y: number): THREE.Vector3 {
    const s = this.spec!;
    if (s.mode === 'ceiling') return new THREE.Vector3(-x, y, s.ceiling);
    const way = s.corner_side === 'right' ? 1 : -1;
    if (s.mode === 'corner' && x * way > s.corner) return new THREE.Vector3(s.corner * way, y, x * way - s.corner);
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
      let t = s.mode === 'ceiling' ? (s.ceiling - s.led_height) / way.z : way.z < 0 ? -s.led_height / way.z : Infinity;
      if (s.mode === 'corner') {
        const side = (s.corner_side === 'right' ? s.corner : -s.corner) / way.x;
        if (side > 0) t = Math.min(t, side);
      }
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

  /** Where on the unfolded wall the pointer is. */
  toWall(e: { clientX: number; clientY: number }): [number, number] | null {
    const s = this.spec;
    if (!s) return null;
    const hit = this.ray(e).intersectObjects([this.first.mesh, this.second.mesh].filter((m) => m.visible))[0];
    if (!hit) return null;
    const p = this.root.worldToLocal(hit.point.clone());
    if (s.mode === 'ceiling') return [-p.x, p.y];
    if (hit.object === this.second.mesh) return [(s.corner + p.z) * (s.corner_side === 'right' ? 1 : -1), p.y];
    return [p.x, p.y];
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
    const reach = Math.max(...(this.report?.reach ?? [[600, 0]]).map(([x, y]) => Math.hypot(x, y)));
    const span = Math.min(Math.max(this.extent() * 1.9, 420), Math.max(reach * 1.4, 420));
    const big = ceiling ? 3600 : 3000;
    if (ceiling) {
      this.first.place([0, 0, s.ceiling], [-1, 0, 0], [0, 0, 1], [-big, -big, big, big], [-span, -span, span, span], [0, 0, 0, 0]);
    } else if (s.mode === 'corner') {
      const way = s.corner_side === 'right' ? 1 : -1;
      const lit: [number, number, number, number] = way > 0 ? [-span, -span, s.corner, span] : [-s.corner, -span, span, span];
      const wall: [number, number, number, number] = way > 0 ? [-big, -big, s.corner, big] : [-s.corner, -big, big, big];
      this.first.place([0, 0, 0], [1, 0, 0], [0, 0, -1], wall, lit, way > 0 ? [1, 1, 0, 1] : [0, 1, 1, 1]);
      const deep = s.led_height * 3;
      this.second.place(
        [s.corner * way, 0, 0],
        [0, 0, way],
        [way, 0, 0],
        way > 0 ? [0, -big, big, big] : [-big, -big, 0, big],
        way > 0 ? [0, -span, deep, span] : [-deep, -span, 0, span],
        [0, 0, 0, 0],
      );
    } else {
      this.first.place([0, 0, 0], [1, 0, 0], [0, 0, -1], [-big, -big, big, big], [-span, -span, span, span]);
    }
    const led = new THREE.Vector3(0, 0, s.led_height);
    this.lamp.position.copy(led);
    this.bulb.position.copy(led);
    this.halo.position.copy(led);
    const near = ceiling ? s.ceiling - s.led_height : s.led_height;
    for (const r of [this.first, this.second]) {
      const u = r.mesh.material.uniforms;
      u.uLed.value.copy(led);
      u.uNorm.value = near * near * (ceiling ? 0.6 : 1);
      u.uFade.value.set(ceiling ? 1700 : 900, ceiling ? 3500 : 2500);
    }
  }

  /** How far from the lamp the picture reaches. */
  private extent() {
    const s = this.spec!;
    const p = s.placement;
    const reach = Math.max(...(this.report?.reach ?? [[600, 0]]).map(([x, y]) => Math.hypot(x, y)));
    if (p.layout === 'ring') {
      if (s.mode === 'ceiling') return reach;
      const dead = Math.max(...(this.report?.dead_zone ?? [[100, 0]]).map(([x, y]) => Math.hypot(x, y)));
      return Math.min(dead + p.ring_height, reach);
    }
    return Math.min(Math.hypot(p.x, p.y) + p.width * 0.62, s.mode === 'corner' ? 900 : reach * 1.1);
  }

  private look(view: View, soon = false) {
    if (!this.spec) return;
    const s = this.spec;
    const c = this.controls;
    // The free part of the canvas decides how far away to stand.
    const w = this.canvas.clientWidth - this.inset.left;
    const h = this.canvas.clientHeight - this.inset.bottom - BAR;
    const tan = Math.tan(((this.camera.fov / 2) * Math.PI) / 180);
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
        eye.set(0, s.ceiling - away(this.extent()), 1);
      } else {
        target.set(0, s.ceiling * 0.56, 0);
        const d = away(Math.max(s.ceiling * 0.6, this.extent() * 0.85));
        eye.set(d * 0.3, s.ceiling * 0.34, d * 0.95);
      }
    } else {
      const d = away(this.extent());
      target.set(0, 0, 0);
      if (s.mode === 'corner' && view === 'room') {
        const way = s.corner_side === 'right' ? -1 : 1;
        eye.set(d * 0.42 * way, d * 0.1, d * 0.95);
        target.x = -way * s.corner * 0.4;
      } else if (view === 'front') eye.set(0, 0, d);
      else eye.set(d * 0.4, -d * 0.16, d * 0.92);
      // Never behind the wall.
      c.minAzimuthAngle = -1.5;
      c.maxAzimuthAngle = 1.5;
    }
    if (soon || calm()) {
      this.camera.position.copy(eye);
      c.target.copy(target);
      this.flight = undefined;
      c.update();
      if (calm()) this.spread = view === 'parts' ? 1 : 0;
    } else {
      this.flight = { t: 0, from: [this.camera.position.clone(), c.target.clone()], to: [eye, target] };
    }
    this.touch();
  }

  private placeButton(b: Built) {
    const r = b.spec.switch_head / 2;
    const [ring, knob] = this.button.children as THREE.Mesh[];
    ring.scale.set(r, 1.8, r);
    ring.position.y = 0.9;
    knob.scale.set(r, 4, r);
    this.button.position.set(Math.cos(b.switch.angle) * b.switch.from, Math.sin(b.switch.angle) * b.switch.from, b.switch.z);
    this.button.rotation.z = b.switch.angle - Math.PI / 2;
  }

  /** Spreads the parts over printer beds. */
  private layOut() {
    const s = this.spec!;
    const [bw, bd] = s.bed;
    const all = [...this.pieces.shade, ...this.pieces.base].filter((p) => p.part.group !== 'loose');
    const m = new THREE.Matrix4();
    const v = new THREE.Vector3();
    let [x, y, row, bed] = [0, 0, 0, 0];
    const shelf = [...all].sort((a, b) => b.part.size[1] - a.part.size[1]);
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
    for (const p of all) p.bed.p.sub(mid);
    for (const o of this.beds.children) o.position.sub(mid);
    this.bedCentre.set(0, 0, 0);
    this.bedSpan = Math.max(wide, bd);
    if (this.view === 'parts' && this.spread === 1) this.look('parts', true);
  }

  // ---- light

  /** Draws the lamp as seen from many points of the glowing LED onto each wall. */
  private castShadow() {
    const s = this.spec!;
    const start = this.rays;
    const end = Math.min(start + (start ? RAYS_PER_FRAME : this.fine ? 24 : 8), RAYS);
    const walls = s.mode === 'corner' ? [this.first, this.second] : [this.first];
    const eye = new THREE.PerspectiveCamera();
    eye.matrixAutoUpdate = false;
    const before = this.renderer.getRenderTarget();
    const auto = this.renderer.autoClear;
    for (const r of walls) {
      const back = r.forward.clone().negate();
      this.renderer.setRenderTarget(r.target);
      if (start === 0) {
        this.renderer.setClearColor(0x000000, 0);
        this.renderer.clear();
      }
      r.mesh.material.uniforms.uCount.value = end;
      for (let i = start; i < end; i++) {
        // A sequence that covers the small ball evenly wherever it stops.
        const z = 1 - 2 * ((0.5 + i * 0.7548776662) % 1);
        const a = 2 * Math.PI * ((0.5 + i * 0.5698402909) % 1);
        const q = Math.sqrt(1 - z * z);
        const p = new THREE.Vector3(q * Math.cos(a), q * Math.sin(a), z).multiplyScalar(GLOW);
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
        this.renderer.autoClear = true;
        this.renderer.setRenderTarget(this.mask);
        this.renderer.render(this.occluders, eye);
        this.renderer.autoClear = false;
        this.renderer.setRenderTarget(r.target);
        // Smaller copies are only needed of the finished sum.
        r.target.texture.generateMipmaps = i === end - 1;
        this.renderer.render(this.sum.scene, this.sum.camera);
      }
    }
    this.renderer.autoClear = auto;
    this.renderer.setRenderTarget(before);
    this.rays = end;
    // A draft is replaced within moments: refining it is wasted work.
    if (this.fine && end < RAYS) this.touch();
  }

  // ---- drawing

  private touch() {
    this.dirty = true;
  }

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
      this.camera.position.lerpVectors(f.from[0], f.to[0], k);
      this.controls.target.lerpVectors(f.from[1], f.to[1], k);
      if (f.t === 1) this.flight = undefined;
      this.dirty = true;
    }
    this.controls.update();
    if (this.dirty && this.spec) this.draw();
  };

  private draw() {
    const s = this.spec;
    if (!s) return;
    this.dirty = false;
    if (this.rays === 0 || (this.fine && this.rays < RAYS)) this.castShadow();
    const all = [...this.pieces.shade, ...this.pieces.base];
    const n = all.length;
    all.forEach((p, i) => {
      const t = ease(Math.min(Math.max(this.spread * 1.6 - (i / n) * 0.6, 0), 1));
      if (p.part.group === 'loose') {
        p.mesh.visible = this.spread < 0.05;
        return;
      }
      p.mesh.position.set(0, 0, 0).lerp(p.bed.p, t);
      p.mesh.position.z += Math.sin(t * Math.PI) * 90;
      p.mesh.quaternion.identity().slerp(p.bed.q, t);
    });
    const room = 1 - Math.min(this.spread * 2.2, 1);
    const glow = this.power * this.power * (3 - 2 * this.power);
    for (const r of [this.first, this.second]) {
      const u = r.mesh.material.uniforms;
      u.uPower.value = glow * (this.dark ? 1.15 : 0.62);
      u.uAmbient.value = (this.dark ? 0.045 : 0.62) * (this.dark ? 1 : room * 0.35 + 0.65);
      r.mesh.visible = room > 0 && (r === this.first || s.mode === 'corner');
    }
    this.table.visible = s.mode === 'ceiling' && room > 0;
    this.beds.visible = this.spread > 0.02;
    for (const o of this.beds.children) {
      const m = (o as THREE.Mesh).material as THREE.Material;
      m.opacity = Math.min(this.spread * 1.6, 1) * (o instanceof THREE.LineSegments ? 0.55 : this.dark ? 0.5 : 0.85);
    }
    // Black parts are right for the lamp but hard to make out on a printer's bed.
    for (const m of [this.materials.base, this.materials.shade]) m.color.set(PRINT).lerp(new THREE.Color(0x3fbd97), Math.min(this.spread * 1.5, 1));
    this.lamp.intensity = glow * 3.2;
    this.sky.intensity = (this.dark ? 0.55 : 1.9) + (this.dark ? this.spread * 1.5 : 0) + glow * 0.25;
    this.key.intensity = (this.dark ? 0.55 : 1.6) + (this.dark ? this.spread * 1.7 : 0);
    const bulb = this.bulb.material as THREE.MeshBasicMaterial;
    bulb.color.setRGB(0.5 + glow * 0.5, 0.48 + glow * 0.42, 0.42 + glow * 0.2);
    this.halo.material.opacity = glow;
    this.halo.scale.setScalar(s.mode === 'ceiling' ? 60 : 85);
    this.halo.visible = glow > 0;
    this.bulb.visible = this.button.visible = this.spread < 0.03;
    this.knob.position.y = 2 + 1.8 - this.press * 1.4;
    this.renderer.render(this.scene, this.camera);
    this.onframe();
  }
}
