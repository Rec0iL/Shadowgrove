import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { leastOf, outlines, sizes } from './live';
import { CLEAR, FOV, LIGHT as GLOW, PRINT, Walls, calm, clearTube, ease, halo, sharpDepth } from './scene';
import tiles from './tiles.webp?inline';
import type { Built, Kit, Part, Spec, Vec3 } from './types';

/** Where something is at a time (0 to 1) in the step, away from its place in the finished lamp. */
type Key = [t: number, x: number, y: number, z: number];
/** A value that changes during the step. */
type Dial = 'nut' | 'press' | 'bend' | 'leads' | 'plus' | 'middle' | 'minus' | 'glow' | 'night';

interface Scene {
  /** What is on the bench. */
  on: string[];
  /** Later entries for the same thing win. */
  moves: [who: string[], ...keys: Key[]][];
  dials?: Partial<Record<Dial, [t: number, v: number][]>>;
  /** Where the viewer stands, seen from the middle; without it, where the designer shows the result from. */
  from?: Vec3;
  seconds: number;
}

/** How far the halves of a corner's cover come in along their walls, and how far they then go down. */
const IN = 45;
const DOWN = 4;
/** How far the lamp slides down onto its screws. */
const SLIDE = 8;
const PLUS = 0xe2513c;
const MINUS = 0x5b8def;
const LIGHT = ['cage', 'foot', 'glass', 'plate', 'led', 'legs', 'leads', 'cap', 'seat'];
const STEM = ['stem', 'cover', 'inlay', ...LIGHT];
const BASE = ['base', 'button', 'nut', 'battery', 'usb'];
const LAMP = [...BASE, ...STEM, 'magnets', 'picture'];
const LID = ['shade', 'disc', 'frame', 'frame-magnets'];

/** The cover waits as high up the stem as the light above leaves room for. */
const coverUp = (k: Kit) => Math.max(Math.min(24, k.stem - k.base_height - 8), 0);

/** What happens in each step of the engine's list. */
function script(id: string, k: Kit, s: Spec, angle: number): Scene {
  const [c, n] = [Math.cos(angle), Math.sin(angle)];
  const out = (t: number, d: number, z = 0): Key => [t, c * d, n * d, z];
  const tall = Math.max(k.base_height + 40, s.led_height + 30);
  const up = coverUp(k);
  const OUT = 42;
  const back: [number, number] = [-2.5 * Math.cos(k.usb_angle), -2.5 * Math.sin(k.usb_angle)];
  const corner = s.mode === 'corner';
  const { outline } = sizes(s, 0);
  const width = 2 * Math.max(...outline.map(([x]) => x));
  const aside = -width - 26;
  const view: Vec3 = [0.55, -1, 0.75];
  // Halves of a corner lamp's cover go on last; elsewhere the cover is on the stem before the light.
  const stem = corner ? ['stem', ...LIGHT] : STEM;
  switch (id) {
    case 'halves':
      return { on: ['base-left', 'base-right'], from: [0.35, -0.9, 0.9], seconds: 4,
        moves: [[['base-left'], [0.05, -45, 0, 0], [0.85, 0, 0, 0]], [['base-right'], [0.05, 45, 0, 0], [0.85, 0, 0, 0]]] };
    case 'switch':
      return { on: ['base', 'button', 'nut'], from: [0.4 + c, n - 0.3, 1.1], seconds: 5,
        moves: [[['button'], out(0.05, 55), out(0.4, 0)], [['nut'], out(0.05, -34, 45), out(0.45, -34), out(0.62, -14), out(0.95, 0)]],
        dials: { nut: [[0.62, 0], [0.95, 1]] } };
    case 'power':
      return s.power === 'battery'
        ? { on: BASE, from: corner ? [-1, -0.7, -0.6] : [0.5, -0.9, -1], seconds: 3.5, moves: [[['battery'], corner ? [0.05, -46, 0, -46] : [0.05, 0, 0, -65], [0.9, 0, 0, 0]]] }
        : { on: BASE, from: [0.5, -0.6, 1.1], seconds: 4, moves: [[['usb'], ...(s.usb_mount === 'plate' ? [[0.05, 0, 0, 55], [0.9, 0, 0, 0]] : [[0.05, ...back, 55], [0.65, ...back, 0], [0.95, 0, 0, 0]]) as Key[]]] };
    case 'seat':
      return { on: ['seat', 'led', 'legs'], from: view, seconds: 3, moves: [[['led', 'legs'], [0.05, 0, 0, 30], [0.9, 0, 0, 0]]] };
    case 'led':
      // A star is soldered on its front, which looks down.
      return { on: ['plate', 'led', 'legs'], from: s.led_kind === 'star' ? [0.35, -0.7, -0.9] : view, seconds: 5, moves: [[['led', 'legs'], [0.05, 0, 0, 26], [0.5, 0, 0, 0]]],
        dials: { bend: [[0.55, 0], [0.95, 1]] } };
    case 'cage':
      return { on: ['cage', 'plate', 'led', 'legs', 'leads'], from: view, seconds: 5,
        moves: [[['plate', 'led', 'legs', 'leads'], [0.05, 0, 0, 32], [0.5, 0, 0, 0]]], dials: { leads: [[0.55, 0], [0.95, 0.6]] } };
    case 'tube': {
      const above = 34;
      return { on: ['foot', 'glass', 'plate', 'led', 'legs', 'leads'], from: view, seconds: 6,
        moves: [
          [['glass'], [0, 0, 0, above], [0.55, 0, 0, above], [0.92, 0, 0, 0]],
          [['plate', 'led', 'legs', 'leads'], [0.05, 0, 0, above + s.tube_length + 6], [0.45, 0, 0, above], [0.55, 0, 0, above], [0.92, 0, 0, 0]],
        ],
        dials: { leads: [[0, 0.6]] } };
    }
    case 'thread':
      return { on: stem.filter((p) => p !== 'cap'), from: view, seconds: 6,
        moves: [
          [['cover', 'inlay'], [0.05, 0, 0, k.stem - k.base_height + 30], [0.4, 0, 0, up]],
          [LIGHT, [0, 0, 0, k.stem - 6 + 40], [0.42, 0, 0, k.stem - 6 + 40], [0.9, 0, 0, 0]],
        ],
        dials: { leads: [[0.85, 0.6], [1, 1]] } };
    case 'cap':
      return { on: stem, from: view, seconds: 3, moves: [[['cover', 'inlay'], [0, 0, 0, up]], [['cap'], [0.05, 0, 0, 35], [0.9, 0, 0, 0]]] };
    case 'wire':
      return { on: [...BASE, ...stem, 'wires'], from: [0.12, -1, 0.42], seconds: 8,
        // Beside a corner's base the stem would be in the wall: it waits in front of its seat.
        moves: corner ? [[stem, [0, 0, 0, OUT]]] : [[STEM, [0, aside, 0, 0]], [['cover', 'inlay'], [0, aside, 0, up]]],
        dials: { plus: [[0.03, 0], [0.24, 1]], middle: [[0.26, 0], [0.48, 1]], minus: [[0.5, 0], [0.68, 1]],
          // Pressed: it lights up. Pressed again: it is off.
          press: [[0.72, 0], [0.75, 1], [0.88, 1], [0.91, 0]], glow: [[0.75, 0], [0.78, 1], [0.9, 1], [0.93, 0]] } };
    case 'close':
      if (corner) {
        // The light does not fit through the hole: a half comes in from each side of the stem.
        const half = (side: string) => ['cover-' + side, ...(s.cover_picture === 'inlay' ? ['cover-picture-' + side] : [])];
        const comes = (way: number): Key[] => [[0.35, way * IN, 0, IN + DOWN], [0.8, 0, 0, DOWN], [0.95, 0, 0, 0]];
        return { on: [...BASE, ...stem, ...half('left'), ...half('right'), 'wires'], from: view, seconds: 6,
          moves: [[stem, [0.05, 0, 0, OUT], [0.3, 0, 0, 0]], [half('left'), ...comes(-1)], [half('right'), ...comes(1)]] };
      }
      return { on: [...BASE, ...STEM, 'wires'], from: view, seconds: 6,
        moves: [
          [STEM, [0.05, aside, 0, 0], [0.22, aside, 0, 42], [0.42, 0, 0, 42], [0.62, 0, 0, 0]],
          [['cover', 'inlay'], [0.05, aside, 0, up], [0.22, aside, 0, up + 42], [0.42, 0, 0, up + 42], [0.62, 0, 0, up], [0.7, 0, 0, up], [0.95, 0, 0, 0]],
        ] };
    case 'magnets':
      return { on: [...LAMP.filter((p) => p !== 'picture'), 'frame', 'frame-magnets'], from: view, seconds: 5,
        moves: [
          [['frame'], [0, 0, 0, 62]],
          [['magnets'], [0.05, 0, 0, 24], [0.45, 0, 0, 0]],
          [['frame-magnets'], [0, 0, 0, 38], [0.5, 0, 0, 38], [0.9, 0, 0, 62]],
        ] };
    case 'picture':
      return { on: LAMP, from: [0.25, -0.8, 1.2], seconds: 3.5, moves: [[['picture'], [0.05, 0, 0, 45], [0.9, 0, 0, 0]]] };
    case 'sides': {
      // A round one comes in two halves, left and right of the fold.
      const n = s.sides || 2;
      return { on: ['shade'], from: [0.5, -1, 0.9], seconds: 1.6 + n * 0.9,
        moves: Array.from({ length: n }, (_, i) => {
          const a = s.sides ? (s.pointed ? -Math.PI / 4 : -Math.PI / 2) + (i / n) * 2 * Math.PI : Math.PI * (1 - i);
          const way = new THREE.Vector2(Math.cos(a), Math.sin(a) / s.tall).setLength(s.half * 0.9);
          const t = (v: number) => 0.05 + (0.9 * v) / n;
          return [[`side-${i + 1}`], [t(i), way.x, way.y, 0], [t(i + 1), 0, 0, 0]];
        }) };
    }
    case 'frame':
      return { on: [...LAMP, 'frame', 'frame-magnets', 'shade'], from: view, seconds: 7,
        moves: [
          [['frame', 'frame-magnets'], [0.03, 0, 0, tall - 12], [0.25, 0, 0, 0], [0.7, 0, 0, 0], [0.97, 0, 0, tall]],
          [['shade'], [0.28, 0, 0, tall], [0.55, 0, 0, 0], [0.7, 0, 0, 0], [0.97, 0, 0, tall]],
        ] };
    case 'disc':
      return { on: LID, from: [0.4, -0.9, 0.9], seconds: 3.5, moves: [[['disc'], [0.05, 0, 0, 60], [0.9, 0, 0, 0]]] };
    case 'shade':
      return { on: [...LAMP, ...LID], from: view, seconds: 4, moves: [[LID, [0.05, 0, 0, tall], [0.9, 0, 0, 0]]] };
    case 'trial':
      // On tiles, as they cannot burn. A corner lamp's folded back does not lie flat on them.
      return { on: [...LAMP, ...LID, ...(corner ? [] : ['tiles'])], from: view, seconds: 5, moves: [], dials: { night: [[0.05, 0], [0.3, 1]], glow: [[0.35, 0], [0.55, 1]] } };
    case 'screws':
      // They fly by themselves: see `stunt`.
      return { on: ['ground', 'screws'], from: [0, -0.5, 1], seconds: 9, moves: [] };
    default:
      return s.mode === 'ceiling'
        ? { on: [...LAMP, ...LID, 'ground'], seconds: 6, moves: [[[...LAMP, ...LID], [0.05, 0, 0, 400], [0.5, 0, 0, 0]]],
            dials: { night: [[0.55, 0], [0.7, 1]], glow: [[0.77, 0], [0.95, 1]] } }
        : { on: [...LAMP, ...LID, 'ground', 'screws'],
            seconds: 9.5,
            // It comes from below, so that the screws are seen first. The heads go through the wide holes, then the lamp slides down onto them.
            moves: [[[...LAMP, ...LID], [0.1, 0, -2.6 * s.half * Math.max(s.tall, 1) - k.hook[1], 110], [0.3, 0, SLIDE, 110], [0.48, 0, SLIDE, 0], [0.58, 0, 0, 0]]],
            // The room's light goes off, then the lamp goes on.
            dials: { night: [[0.62, 0], [0.74, 1]], glow: [[0.8, 0], [0.95, 1]] } };
  }
}

/** The value between keys, eased; before the first and after the last it stands still. */
function between(keys: number[][], t: number, at: number): number {
  const i = keys.findIndex((k) => k[0] > t);
  if (i === 0) return keys[0][at];
  if (i < 0) return keys[keys.length - 1][at];
  const [a, b] = [keys[i - 1], keys[i]];
  return a[at] + (b[at] - a[at]) * ease((t - a[0]) / (b[0] - a[0]));
}

/** How long a screw is behind the wall, and where its middle is: it flies as if it had wings there. */
const LONG = 28;
const WINGS = 11.5;
/** How high over the wall they fly. */
const HIGH = 44;
/** Radius of the turn towards the wall, and of the looping. */
const [TURN, LOOP] = [26, 24];
const TAU = 2 * Math.PI;

/** Where the middle goes: along the wall towards the screw's place at 0, then down to it. The left one does a looping, the right one a barrel roll. */
function course(roll: boolean, d: number): THREE.Vector3 {
  const start = 260;
  const loop = roll ? 0 : TAU * LOOP;
  const before = start - TURN - 40;
  const flat = start - TURN + loop;
  if (d > flat) {
    const a = Math.min((d - flat) / TURN, Math.PI / 2);
    return new THREE.Vector3(TURN * (Math.sin(a) - 1), 0, HIGH - TURN * (1 - Math.cos(a)));
  }
  if (roll) {
    const a = (d / flat) * 3 * TAU;
    const out = 17 * Math.sin((d / flat) * Math.PI) ** 2;
    return new THREE.Vector3(d - start, out * Math.sin(a), HIGH + out * Math.cos(a));
  }
  const a = Math.min(Math.max(d - before, 0) / LOOP, TAU);
  return new THREE.Vector3(Math.min(d, before) + Math.max(d - before - loop, 0) - start + LOOP * Math.sin(a), LOOP * (1 - Math.cos(a)), HIGH);
}

/** Puts a screw where it is at a time of the step: 0 comes from the left, 1 a little later from the right. */
export function stunt(o: THREE.Object3D, i: number, t: number) {
  const u = Math.min(Math.max((t - (i ? 0.45 : 0.02)) / 0.5, 0), 1);
  const way = i ? -1 : 1;
  const length = 260 - TURN + (i ? 0 : TAU * LOOP) + (TURN * Math.PI) / 2;
  const d = Math.min(u / 0.68, 1) * length;
  const at = course(!!i, d);
  const to = course(!!i, d + 0.5).sub(at);
  if (d + 0.5 > length) to.set(0, 0, -1);
  // The tip points at the wall: from here it is turned in.
  const inside = Math.max(u - 0.68, 0) / 0.32;
  at.z -= inside * (HIGH - TURN + WINGS);
  for (const v of [at, to]) v.x *= way;
  o.position.copy(at).addScaledVector(to.normalize(), -WINGS);
  o.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, -1), to);
  // One roll with every turn of the barrel roll, then it is screwed in.
  o.rotateZ((i ? -Math.min(d / (260 - TURN), 1) * 3 * TAU : 0) - inside * 6 * TAU);
}

/** A whole one, its tip down: point, thread, shank, countersunk head with a cross. */
function screw(): THREE.Group {
  const side = [[0, -LONG], [1.3, -LONG + 5]];
  for (let z = -LONG + 5; z < -2; z += 1.6) side.push([2.4, z + 0.8], [1.4, z + 1.6]);
  side.push([1.7, 0], [1.7, 2.2], [3.7, 4.2], [3.7, 5], [0, 5]);
  const steel = metal(0x5b5a66);
  const cross = matt(0x15141a);
  const body = new THREE.Mesh(new THREE.LatheGeometry(side.map(([r, z]) => new THREE.Vector2(r, z)), 32).rotateX(Math.PI / 2), steel);
  steel.side = THREE.DoubleSide;
  const bar = (x: number, y: number) => {
    const o = new THREE.Mesh(new THREE.BoxGeometry(x, y, 0.3), cross);
    o.position.z = 5;
    return o;
  };
  return group(body, bar(4.6, 1), bar(1, 4.6));
}

const metal = (color: number) => new THREE.MeshStandardMaterial({ color, metalness: 0.5, roughness: 0.35 });
const matt = (color: number) => new THREE.MeshStandardMaterial({ color, roughness: 0.75, flatShading: true, side: THREE.DoubleSide });

/** A cylinder from z0 to z1. */
function rod(r: number, z0: number, z1: number, m: THREE.Material, around = 32) {
  const o = new THREE.Mesh(new THREE.CylinderGeometry(r, r, z1 - z0, around).rotateX(Math.PI / 2), m);
  o.position.z = (z0 + z1) / 2;
  return o;
}
function box(lo: Vec3, hi: Vec3, m: THREE.Material) {
  const o = new THREE.Mesh(new THREE.BoxGeometry(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]), m);
  o.position.set((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2);
  return o;
}
const group = (...l: THREE.Object3D[]) => {
  const g = new THREE.Group();
  for (const o of l) g.add(o);
  return g;
};

/** A star LED from the back of its board, its solder pads along x. The dome is not in it. */
function starBoard() {
  const shape = new THREE.Shape();
  const at = (r: number, deg: number): [number, number] => [r * Math.cos((deg * Math.PI) / 180), r * Math.sin((deg * Math.PI) / 180)];
  for (let i = 0; i < 6; i++) {
    const a = i * 60;
    for (let d = -21; d <= 21; d += 7) shape[i || d > -21 ? 'lineTo' : 'moveTo'](...at(10, a + d));
    for (const [r, d] of [[8.5, 23], [7.7, 30], [8.5, 37]]) shape.lineTo(...at(r, a + d));
  }
  const board = new THREE.Mesh(new THREE.ExtrudeGeometry(shape, { depth: 1.6, bevelEnabled: false }), matt(0xe8edf2));
  const body = rod(3.8, 1.6, 4.6, matt(0xf4f2ea));
  const pads = [-1, 1].map((x) => {
    const p = rod(1.2, 1.6, 2.2, metal(0xc9ced6), 16);
    p.position.x = x * 7.4;
    return p;
  });
  return group(board, body, ...pads, box([-3.2, -8, 1.6], [3.2, -5, 2.2], matt(0x22252a)));
}
const tube = (points: THREE.Vector3[], m: THREE.Material) =>
  new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(points, false, 'centripetal'), 90, 0.75, 7), m);
/** Shows the first part of a tube. */
function grow(o: THREE.Mesh, v: number) {
  o.geometry.setDrawRange(0, Math.round(v * 90) * 42);
}

/** Plays the building of the lamp in the editor, step by step. */
export class Bench {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(FOV, 1, 2, 30000);
  private controls!: OrbitControls;
  /** What is up: along the stem on the bench, along the wall once the lamp hangs there. */
  private up?: THREE.Vector3;
  private sky = new THREE.HemisphereLight(0xfff8ee, 0x8f8a9c, 2);
  private key = new THREE.DirectionalLight(0xffffff, 1.9);
  private lamp = new THREE.PointLight(GLOW, 0, 0, 0);
  /** One entry can be several objects, and an object can answer to two names. */
  private things = new Map<string, THREE.Object3D[]>();
  private legs: THREE.Object3D[] = [];
  private leads: THREE.Mesh[] = [];
  private wires = new THREE.Group();
  private knob!: THREE.Object3D;
  /** Left and right, each in its place on the wall. */
  private screws: THREE.Object3D[] = [];
  private halo = halo();
  /** The same light on the wall as in the designer. */
  private walls = new Walls();
  private table = new THREE.MeshBasicMaterial();
  private print = matt(0x3fbd97);
  private lid = matt(0x2f9f8a);
  private back = new THREE.Color();
  private bulb = new THREE.MeshStandardMaterial({ color: 0xf4f1ea, emissive: 0xffc27a, emissiveIntensity: 0, transparent: true, opacity: 0.85, roughness: 0.25 });
  private wireStuff = [new THREE.MeshStandardMaterial({ color: PLUS, roughness: 0.6 }), new THREE.MeshStandardMaterial({ color: MINUS, roughness: 0.6 })];
  private spec!: Spec;
  private kit!: Kit;
  private button!: Built['switch'];
  private act?: Scene;
  private extent = 300;
  private flight?: { t: number; from: [THREE.Vector3, THREE.Vector3, number, THREE.Vector3]; to: [THREE.Vector3, THREE.Vector3, number] };
  private dirty = true;
  private last = 0;
  private frame = 0;
  private t = 0;
  playing = false;
  /** Called with the time in the step, 0 to 1, while it plays. */
  ontime = (_t: number) => {};

  constructor(private canvas: HTMLCanvasElement) {
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.key.position.set(-300, -500, 900);
    this.scene.add(this.sky, this.key, this.lamp, this.halo);
    this.frame = requestAnimationFrame(this.tick);
  }

  dispose() {
    cancelAnimationFrame(this.frame);
    this.controls?.dispose();
    this.clear();
    this.renderer.dispose();
    this.renderer.forceContextLoss();
  }

  /** Dragging turns the view round what is up; at a wall it stays in front of it, as in the designer. */
  private steer(wall: boolean) {
    const up = wall ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(0, 0, 1);
    const side = !wall ? Infinity : this.spec.mode === 'corner' ? 0.76 : 1.5;
    if (!this.up?.equals(up)) {
      // The controls take what is up from the camera, once, when they are made.
      const [before, target] = [this.camera.up.clone(), this.controls?.target.clone()];
      this.controls?.dispose();
      this.camera.up.copy(up);
      const c = (this.controls = new OrbitControls(this.camera, this.canvas));
      if (this.up) this.camera.up.copy(before);
      if (target) c.target.copy(target);
      this.up = up;
      c.enableDamping = !calm();
      c.dampingFactor = 0.09;
      c.minDistance = 40;
      c.maxDistance = 16000;
      c.addEventListener('change', () => (this.dirty = true));
      c.addEventListener('start', () => {
        this.flight = undefined;
        this.camera.up.copy(up);
      });
    }
    this.controls.maxAzimuthAngle = side;
    this.controls.minAzimuthAngle = -side;
  }

  private clear() {
    for (const o of new Set([...this.things.values()].flat())) {
      o.removeFromParent();
      o.traverse((m) => (m as THREE.Mesh).geometry?.dispose());
    }
    this.things.clear();
  }

  setDark(dark: boolean) {
    this.back.set(dark ? 0x1b1a21 : 0xe4e4ec);
    if (this.act) this.pose(this.t);
  }

  resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (!w || !h) return;
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    if (this.act) this.look(true);
  }

  /** `extent`: how far from the lamp its picture reaches. */
  setBuilt(base: Built, shade: Built, extent: number) {
    this.clear();
    [this.spec, this.kit, this.button, this.extent] = [shade.spec, shade.kit, base.switch, extent];
    const cover = matt(0xf2ece0);
    const names: Record<string, string> = {
      'light-cage': 'cage', 'led-plate': 'plate', 'tube-foot': 'foot', 'led-plug': 'plate', 'led-seat': 'seat', 'magnet-frame': 'frame', 'picture-disc': 'disc', 'cap-picture': 'cap',
      'cover-picture': shade.spec.cover_picture === 'inlay' ? 'inlay' : 'picture',
    };
    const throws: THREE.BufferGeometry[] = [];
    const add = (part: Part) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.BufferAttribute(part.positions, 3));
      g.setIndex(new THREE.BufferAttribute(part.indices, 1));
      const o = new THREE.Mesh(g, part.group === 'cover' ? cover : part.group === 'shade' ? this.lid : this.print);
      throws.push(g);
      const side = part.file.startsWith('side-');
      const half = /-(left|right)$/;
      const whole = part.file.replace(half, '');
      this.put(names[whole] ?? (side ? 'shade' : whole), o);
      if (side || half.test(part.file)) this.things.set(part.file, [o]);
    };
    [...base.parts, ...shade.parts].filter((p) => p.group !== 'loose').forEach(add);
    this.buy();
    this.walls.block('shade', throws);
    this.walls.place(this.spec, outlines(this.spec, sizes(this.spec, leastOf(base, this.spec))), extent);
    this.walls.rays.lamp = 0;
  }

  private put(name: string, ...l: THREE.Object3D[]) {
    this.things.set(name, [...(this.things.get(name) ?? []), ...l]);
    this.scene.add(...l);
  }

  /** Simple models of what is bought, where the engine left room for it. */
  private buy() {
    const { kit: k, spec: s, button: b } = this;
    const steel = metal(0xc9ccd0);
    const black = matt(0x3a3942);

    const corner = s.mode === 'corner';
    /** Built flat, then laid on one of a corner's walls; x runs along it. */
    const onWall = (way: number, ...l: THREE.Object3D[]) => {
      const g = group(...l);
      g.rotation.y = (-way * Math.PI) / 4;
      return g;
    };

    // Built along z, outwards, then laid towards the button's side.
    const lie = (o: THREE.Object3D) => {
      const holder = group(o);
      o.rotation.y = Math.PI / 2;
      holder.rotation.z = b.angle;
      return holder;
    };
    const face = b.from - k.switch_wall + k.floor;
    const [r, head] = [s.switch_hole / 2, s.switch_head / 2];
    const pins = [-2.5, 2.5].map((y) => {
      const pin = rod(0.6, -23, -17, steel, 8);
      pin.position.y = y;
      return pin;
    });
    const slot = s.switch_kind === 'slot';
    // Seen along the wall it looks out of: its height runs along x.
    const [high, wide, rim] = [s.slot_height / 2, s.slot_width / 2, s.slot_rim];
    const brick = (x: number, y: number, z0: number, z1: number, m: THREE.Material) => box([-x, -y, z0], [x, y, z1], m);
    this.knob = group(slot ? brick(high * 0.8, wide * 0.84, 0, 4, steel) : rod(head * 0.66, 0, 4.5, steel));
    const body = slot
      ? [brick(high + rim, wide + rim, 0, 1.8, black), brick(high - 0.1, wide - 0.1, -17, 0, black)]
      : [rod(head, 0, 1.8, steel), rod(r - 0.15, -12, 0, steel), rod(r - 1, -18, -12, black)];
    const button = group(...body, this.knob, ...pins);
    button.position.x = face;
    this.put('button', lie(button));
    const hole = new THREE.Path().absarc(0, 0, r - 0.1, 0, 2 * Math.PI);
    const hex = new THREE.Shape(Array.from({ length: 6 }, (_, i) => new THREE.Vector2(k.nut / 2, 0).rotateAround(new THREE.Vector2(), (i * Math.PI) / 3)));
    hex.holes.push(hole);
    const nut = new THREE.Mesh(new THREE.ExtrudeGeometry(hex, { depth: 2.4, bevelEnabled: false, curveSegments: 24 }).translate(0, 0, -2.4), steel);
    nut.position.x = b.from - k.switch_wall;
    nut.visible = !slot; // a switch that is pushed in holds by itself
    this.put('nut', lie(nut));
    for (const n of ['button', 'nut']) this.things.get(n)![0].children[0].position.z = b.z;

    if (k.bay) {
      const [lo, hi] = k.bay;
      const small = s.led_kind === 'star' && s.cells === 'aaa';
      const [n, r, long] = [s.led_kind === 'star' ? 3 : 2, small ? 5.2 : 7, small ? 22 : 25];
      const [x, y] = [long + 4.5, n * (r + 1)];
      const holder = group(box([-x, -y, hi[2] - 5], [x, y, hi[2] - 0.3], black));
      for (const way of [-1, 1]) holder.add(box([way * (x - 1.5) - 1.4, -y, 1], [way * (x - 1.5) + 1.4, y, hi[2] - 0.3], black));
      for (let i = 0; i < n; i++) {
        const cell = group(rod(r, -long, long * 0.56, matt(0x4b4a55)), rod(r, long * 0.56, long - 1, matt(0xd9933f)), rod(r * 0.37, long - 1, long + 0.5, steel));
        cell.rotation.y = ((i % 2 ? 1 : -1) * Math.PI) / 2;
        cell.position.set(0, (i - (n - 1) / 2) * 2 * (r + 0.7), r + 1);
        holder.add(cell);
      }
      if (corner) {
        holder.rotation.z = Math.PI / 2;
        holder.position.x = -(lo[0] + hi[0]) / 2;
      } else holder.position.y = (lo[1] + hi[1]) / 2;
      const turned = group(holder);
      turned.rotation.z = k.bay_turn;
      this.put('battery', corner ? onWall(-1, holder) : turned);
    }
    if (k.usb) {
      const [y, z] = [-k.usb[0], k.usb[1]];
      const [half, mid] = [s.usb_width / 2, z + s.usb_height / 2];
      const board = matt(0x2f6f4a);
      const socket = s.usb_mount === 'plate'
        ? group(box([-half, y, z], [half, y + s.usb_thickness, z + s.usb_height], black), box([-4.5, y - 0.5, mid - 1.6], [4.5, y + 8, mid + 1.6], steel), box([-4.5, y + 8, mid - 0.5], [4.5, y + 12.3, mid + 0.5], board))
        : group(box([-half, y, z], [half, y + s.usb_length, z + 1.5], board), box([-4.5, y - 0.8, z + 1.5], [4.5, y + 6.5, z + 4.8], steel));
      // Built as if it looked down.
      socket.rotation.z = k.usb_angle + Math.PI / 2;
      this.put('usb', socket);
    }

    const h = s.led_height;
    const up = s.mode === 'ceiling';
    const star = s.led_kind === 'star';
    const w = star ? 2.7 : s.led_d / 2;
    const led = star ? starBoard() : group(rod(w + 0.4, 0, 1, this.bulb), rod(w, 1, 1 + s.led_d * 0.9, this.bulb));
    const dome = new THREE.Mesh(new THREE.SphereGeometry(w, 24, 16), this.bulb);
    dome.position.z = star ? 4.3 : 1 + s.led_d * 0.9;
    led.add(dome);
    // From the back of the LED to the wall's side of its holder.
    const back = star ? 4.6 : up ? 3 : 4;
    led.position.z = up ? h - back : h + back;
    if (!up) led.rotation.x = Math.PI;
    // Its pads face the grooves; under a ceiling the notches beside them do.
    if (star) led.rotation.z = up ? -Math.PI / 6 : -k.arms;
    this.put('led', led);

    // Each leg bends twice: over its arm and down past the end of it. The long one is plus.
    // In a clear tube: over the disc and down along its inside.
    // A star has wires instead: along their grooves, then down in front of the posts, or under a
    // ceiling straight down past the board's edge.
    const out = star ? (up ? 8.9 : 7.5) : 1.27;
    const beside = star || up || k.tube ? 0 : 1.4;
    const start = star ? 2.4 : 0;
    const over = star ? (up ? 3 : (k.tube ? k.tube[1] - 1.5 : 12.1) - out) : k.tube ? k.tube[1] - 2.4 : 16.1;
    if (k.tube) this.put('glass', new THREE.Mesh(clearTube(k.tube), CLEAR));
    this.legs = [];
    const legs = group();
    const ends: THREE.Vector3[] = [];
    (star ? (up ? [1, 1] : [8, 8]) : k.tube ? [29.1 - over, 26.1 - over].map((d) => Math.min(d, s.tube_length - 14)) : [13, 10]).forEach((down, i) => {
      const stuff = star ? this.wireStuff[i] : steel;
      const second = group(rod(star ? 0.55 : 0.35, 0, down, stuff, 8));
      second.position.z = over;
      const first = group(rod(star ? 0.55 : 0.35, 0, over, stuff, 8), second);
      first.position.set(out, beside, -start);
      // From the pad across the board to the notch beside it.
      const pad = star && up ? [tube([new THREE.Vector3(6.4, 3.7, -start), new THREE.Vector3(8, 1.6, -start - 0.4), new THREE.Vector3(out, 0, -start)], stuff)] : [];
      const side = group(first, ...pad);
      side.rotation.z = i * Math.PI;
      legs.add(side);
      this.legs.push(first, second);
      const end = up ? new THREE.Vector3(out, 0, h - back + start - over - down) : new THREE.Vector3(out + over, beside, h + back - start - down);
      ends.push(end.applyAxisAngle(new THREE.Vector3(0, 0, 1), i * Math.PI + (up ? 0 : k.arms)));
    });
    legs.position.z = led.position.z;
    if (up) legs.rotation.x = Math.PI;
    else legs.rotation.z = k.arms;
    this.put('legs', legs);

    this.leads = ends.map((end, i) => {
      const x = i ? -1.2 : 1.2;
      const turn = i * Math.PI + (up ? 0 : k.arms);
      const way = new THREE.Vector3(Math.cos(turn), Math.sin(turn), 0);
      // `d` out along the arm, `off` beside it: clear of the post, which is 1.2 mm thick.
      const at = (d: number, z: number, off = 0) => way.clone().multiplyScalar(d).add(new THREE.Vector3(-way.y, way.x, 0).multiplyScalar(off)).setZ(z);
      const down = (): THREE.Vector3[] => {
        if (up) return star ? [end.clone().setZ(end.z + 1), end, at(5.2, h - 6), at(2.3, h - 8.6)] : [end];
        const from = [end.clone().setZ(end.z + 2), end];
        if (k.tube) {
          const [, r, z] = k.tube;
          return [...from, at(r - 1.5, z + (end.z - z) * 0.6), at(r - 2.2, z + 3.5), at(Math.max(r * 0.55, 3), z + 1.6), at(2.2, z)];
        }
        return [...from, ...(star ? [at(9, h - 9.6), at(2.3, h - 12.6)] : [at(12.5, h - 11.6, 1.6), at(7, h - 12, 1.5), at(2.3, h - 12.6, 0.3)])];
      };
      const points = [...down(), at(1.6, k.stem - 1)];
      // Down the ramp in the stem's foot and out through its window, 4 mm wide for both.
      points.push(new THREE.Vector3(x, 1.2, k.foot + 22), new THREE.Vector3(x * 0.9, -1, k.foot + 15), new THREE.Vector3(x * 0.9, -5.5, k.foot + 11.2), this.leadEnd(i));
      return tube(points, this.wireStuff[i]);
    });
    this.put('leads', group(...this.leads));
    this.wires = new THREE.Group();
    this.put('wires', this.wires);

    const spots = (name: string, z: number) =>
      this.put(name, group(...k.magnets.map(([x, y]) => {
        const m = corner ? onWall(Math.sign(x), rod(s.magnet_d / 2, z, z + s.magnet_h, steel)) : group(rod(s.magnet_d / 2, z, z + s.magnet_h, steel));
        m.position.set(x, y, k.base_height + (corner ? Math.abs(x) : 0));
        return m;
      })));
    spots('magnets', -s.magnet_h);
    spots('frame-magnets', 0);

    const clay = new THREE.TextureLoader().load(tiles, () => (this.dirty = true));
    clay.colorSpace = THREE.SRGBColorSpace;
    clay.anisotropy = 8;
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(6 * s.half, 6 * s.half * Math.max(s.tall, 1)), new THREE.MeshStandardMaterial({ map: clay, roughness: 0.9 }));
    floor.position.z = -0.5;
    this.put('tiles', floor);

    this.screws = [-1, 1].map(() => screw());
    this.put('screws', ...this.screws.map((o, i) => {
      const way = i ? 1 : -1;
      const place = group(o);
      place.position.set(way * k.hook[0], k.hook[1], 0);
      return corner ? onWall(way, place) : place;
    }));
    const ground: THREE.Mesh[] = (corner ? this.walls.all : [this.walls.first]).map((r) => r.mesh);
    if (up) ground.push(new THREE.Mesh(new THREE.CircleGeometry(520, 96), this.table));
    // A little behind what lies on it.
    for (const o of ground) o.position.z = -0.2;
    this.put('ground', ...ground);
  }

  /** Where a lead comes out of the foot of the stem. */
  private leadEnd(i: number) {
    return new THREE.Vector3(i ? -2.5 : 2.5, -11, this.kit.foot + 12);
  }

  /** The wires in the base, to wherever the stem is just now. */
  private wire(stem: THREE.Vector3, grown: number[]) {
    for (const o of this.wires.children as THREE.Mesh[]) o.geometry.dispose();
    this.wires.clear();
    const { kit: k, button: b, spec: s } = this;
    const pin = (side: number) => {
      const d = b.from - k.switch_wall + k.floor - 23;
      return new THREE.Vector3(Math.cos(b.angle) * d - Math.sin(b.angle) * side, Math.sin(b.angle) * d + Math.cos(b.angle) * side, b.z);
    };
    const source = (i: number) => {
      if (k.usb) {
        const [back, up] = s.usb_mount === 'plate' ? [11.5, s.usb_height / 2 + 1] : [s.usb_length - 1, 2];
        return new THREE.Vector3(i ? -4 : 4, back - k.usb[0], k.usb[1] + up).applyAxisAngle(new THREE.Vector3(0, 0, 1), k.usb_angle + Math.PI / 2);
      }
      const [x, y] = k.bay![0];
      if (s.mode !== 'corner') return new THREE.Vector3(-x - (i ? 6 : 3), y - 2, k.bay![1][2] - 1.5).applyAxisAngle(new THREE.Vector3(0, 0, 1), k.bay_turn);
      return new THREE.Vector3(2 - x, y + (i ? 3 : 6), k.bay![1][2] - 1.5).applyAxisAngle(new THREE.Vector3(0, 1, 0), Math.PI / 4);
    };
    const lead = (i: number) => this.leadEnd(i).add(stem);
    const at = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z);
    // While the stem stands beside the base its wires hang in a bow: the further apart the ends, the
    // higher it is, but under the cover, which is up on the stem. A corner's wires go along `way`,
    // each point as far out as its place between the two ends, which are `out`.
    const away = Math.min(stem.length() / 30, 1);
    const run = (a: THREE.Vector3, z: THREE.Vector3, grown: number, m: THREE.Material, way: THREE.Vector3[], out: [number, number]) => {
      const mid = a.clone().lerp(z, 0.5);
      mid.z = Math.max(a.z, z.z) + Math.min(a.distanceTo(z) * 0.22, 30);
      mid.z = Math.min(mid.z, k.base_height - 7 + stem.z + (coverUp(k) - 4) * away);
      mid.y -= 5;
      mid.x *= 1 - 0.2 * away; // highest over the base's wall
      const bow = new THREE.QuadraticBezierCurve3(a, mid.clone().multiplyScalar(2).addScaledVector(a, -0.5).addScaledVector(z, -0.5), z);
      const between = way.length
        ? way.map((p, i) => p.setZ(p.z + THREE.MathUtils.lerp(...out, (i + 1) / (way.length + 1))))
        : bow.getPoints(4).slice(1, -1);
      const o = tube([a, ...between, z], m);
      grow(o, grown);
      this.wires.add(o);
      return (o.geometry as THREE.TubeGeometry).parameters.path;
    };
    let [first, second] = [pin(2.5), pin(-2.5)];
    // A corner's base has a wall along its fold. It is open behind the button, at the USB-C board and
    // in front of the stem; in between the wires run beside it.
    let ways: THREE.Vector3[][] = [[], [], []];
    if (s.mode === 'corner') {
      [first, second] = [second, first];
      const y = second.y;
      if (k.usb) {
        const { y: from, z: low } = source(0);
        const high = Math.max(low, 17.5);
        ways = [
          [at(8.5, from + 6, high), at(8.5, -12, 17.5), at(8.5, 6, 17.5), at(8.5, y - 7, 17.5)],
          [at(3, y - 6, second.z + 5), at(8.5, y - 11, 22.5), at(8.5, 4, 22.5), at(8.5, -5, 22.5), at(5.5, -10.5, 21.5)],
          [at(-6.5, -16, 20), at(-6.5, from + 6, Math.max(low, 18))],
        ];
      } else {
        ways = [
          [at(-6.5, -31, 23), at(-6, y + 6, (19 + second.z) / 2)],
          [at(6, y + 6, (19 + second.z) / 2), at(6.5, -22, 19), at(5, -14.5, 20.5)],
          [at(-5.5, -14, 21.5), at(-4, -23, 25)],
        ];
      }
    }
    const plus = run(source(0), first, grown[0], this.wireStuff[0], ways[0], [0, 0]);
    if ((s.power === 'usb_c' || s.led_kind === 'star') && grown[0] > 0.5) {
      const resistor = rod(1.5, -3.5, 3.5, matt(0xd9b98a), 16);
      const u = s.mode === 'corner' ? 0.25 : 0.5;
      resistor.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), plus.getTangentAt(u));
      resistor.position.copy(plus.getPointAt(u));
      this.wires.add(resistor);
    }
    run(second, lead(0), grown[1], this.wireStuff[0], ways[1], [0, stem.z]);
    run(lead(1), source(1), grown[2], this.wireStuff[1], ways[2], [stem.z, 0]);
  }

  /** Shows a step at a time in it. */
  show(id: string, t: number, soon = !this.act) {
    // The first one is just there: there is no view yet to come from.
    this.act = script(id, this.kit, this.spec, this.button.angle);
    this.steer(this.act.on.includes('ground') && this.spec.mode !== 'ceiling');
    this.seek(t);
    this.look(soon);
  }

  seek(t: number) {
    this.t = t;
    this.pose(t);
  }

  private offset(name: string, t: number, to = new THREE.Vector3()) {
    const keys = this.act!.moves.findLast(([who]) => who.includes(name))?.slice(1) as Key[] | undefined;
    return keys ? to.set(between(keys, t, 1), between(keys, t, 2), between(keys, t, 3)) : to.set(0, 0, 0);
  }

  private pose(t: number) {
    const act = this.act!;
    const dial = (d: Dial, rest: number) => (act.dials?.[d] ? between(act.dials[d], t, 1) : rest);
    for (const o of new Set([...this.things.values()].flat())) o.visible = false;
    const shown = act.on.includes('shade') ? [...act.on, ...[...this.things.keys()].filter((n) => n.startsWith('side-'))] : act.on;
    const place = new THREE.Vector3();
    for (const name of shown) {
      // A side goes with the shade unless it moves by itself.
      const own = act.moves.some(([who]) => who.includes(name));
      if (name.startsWith('side-') && !own) continue;
      this.offset(name, t, place);
      for (const o of this.things.get(name) ?? []) {
        o.visible = true;
        if (o.userData.home === undefined) o.userData.home = o.position.clone();
        o.position.copy(o.userData.home).add(place);
      }
    }
    this.things.get('nut')![0].children[0].rotation.z = dial('nut', 1) * 5 * Math.PI;
    const bend = this.spec.mode === 'ceiling' ? 0 : dial('bend', 1);
    // First over the arm, then down.
    // A star's wires start on its front: they hang down and then move out into their grooves.
    if (this.spec.led_kind === 'star' && this.spec.mode !== 'ceiling') this.legs.forEach((l, i) => (l.rotation.y = i % 2 ? (bend * Math.PI) / 2 : Math.PI - (bend * Math.PI) / 2));
    else this.legs.forEach((l, i) => (l.rotation.y = (Math.min(Math.max(bend * 2 - (i % 2), 0), 1) * Math.PI) / 2));
    for (const l of this.leads) grow(l, dial('leads', 1));
    if (act.on.includes('wires')) this.wire(this.offset('stem', t), [dial('plus', 1), dial('middle', 1), dial('minus', 1)]);
    this.knob.position.z = -1.7 * dial('press', 0);
    const flying = act.on.includes('screws') && !act.on.includes('led');
    this.screws.forEach((o, i) => stunt(o, i, flying ? t : 1));
    const glow = dial('glow', 0);
    const night = dial('night', 0);
    this.bulb.emissiveIntensity = glow * 3;
    this.offset('led', t, this.lamp.position).z += this.spec.led_height;
    this.halo.position.copy(this.lamp.position);
    this.halo.material.opacity = glow;
    this.halo.visible = glow > 0;
    this.halo.scale.setScalar(this.spec.mode === 'ceiling' ? 60 : 85);
    this.lamp.intensity = glow * 3.2;
    // Lamp on in a dark room: the designer's light and colours (scene.ts). For the test alone the room only dims.
    const dim = act.on.includes('ground') ? 0 : glow;
    const mix = THREE.MathUtils.lerp;
    this.sky.intensity = mix(2 - dim * 0.9, 0.55 + glow * 0.25, night);
    this.key.intensity = mix(1.9 - dim, 0.55, night);
    const back = this.back.clone().lerp(new THREE.Color(0x141318), night);
    this.scene.background = back;
    this.print.color.set(0x3fbd97).lerp(new THREE.Color(PRINT), night);
    this.lid.color.set(0x2f9f8a).lerp(new THREE.Color(PRINT), night);
    this.table.color.set(0x9a9bb4).lerp(new THREE.Color(0x2a2b3b), night);
    for (const { mesh, targets } of this.walls.all) {
      // By day a corner only shows if its walls are not equally bright.
      const day = mesh === this.walls.second.mesh ? 0.47 : 0.62;
      const u = mesh.material.uniforms;
      u.uMap.value = targets.lamp.texture;
      u.uLive.value = 0;
      u.uBased.value = 1;
      u.uPower.value = glow * 1.15;
      u.uAmbient.value = mix(day, 0.045, night);
      u.uBack.value.copy(back);
    }
    this.dirty = true;
  }

  /** Stands where everything the step moves can be seen. */
  private look(soon: boolean) {
    const act = this.act!;
    if (!act.from) return this.stand(...this.front(), soon);
    const all = new THREE.Box3();
    const now = this.t;
    for (const t of [0, 0.5, 1]) {
      this.pose(t);
      for (const name of act.on) if (name !== 'ground' && name !== 'tiles') for (const o of this.things.get(name) ?? []) all.expandByObject(o);
    }
    if (act.on.includes('ground')) {
      // The screws and room for what they do on their way.
      const [x, y] = this.kit.hook;
      all.set(new THREE.Vector3(-x - 90, y - 55, 0), new THREE.Vector3(x + 90, y + 75, 70));
    }
    this.pose(now);
    const target = all.getCenter(new THREE.Vector3());
    const way = new THREE.Vector3(...act.from).normalize();
    // Measured across the view, so that a flat or a tall thing fills it as well as a round one.
    const right = this.up!.clone().cross(way).normalize();
    const up = way.clone().cross(right);
    const tan = Math.tan((FOV * Math.PI) / 360);
    let far = 0;
    for (let i = 0; i < 8; i++) {
      const p = new THREE.Vector3(i & 1 ? all.max.x : all.min.x, i & 2 ? all.max.y : all.min.y, i & 4 ? all.max.z : all.min.z).sub(target);
      far = Math.max(far, p.dot(way) + (1.02 * Math.max(Math.abs(p.dot(up)), Math.abs(p.dot(right)) / this.camera.aspect)) / tan);
    }
    this.stand(target.clone().addScaledVector(way, far), target, FOV, soon);
  }

  /** Where the designer shows the finished lamp from (scene.ts, look): its front view, or the room under a ceiling. */
  private front(): [THREE.Vector3, THREE.Vector3, number] {
    const { mode, ceiling, viewer } = this.spec;
    const tan = Math.tan((FOV * Math.PI) / 360);
    const fit = (half: number) => (half * 1.12) / Math.min(this.camera.aspect, 1);
    if (mode === 'ceiling') {
      const d = fit(Math.max(ceiling * 0.6, this.extent * 0.85)) / tan;
      return [new THREE.Vector3(d * 0.3, -d * 0.95, ceiling * 0.34), new THREE.Vector3(0, 0, ceiling * 0.56), FOV];
    }
    // From the viewer's eye in a corner: anywhere else the picture is skewed.
    const d = mode === 'corner' ? viewer : fit(this.extent) / tan;
    return [new THREE.Vector3(0, 0, d), new THREE.Vector3(), (Math.atan(fit(this.extent) / d) * 360) / Math.PI];
  }

  private stand(eye: THREE.Vector3, target: THREE.Vector3, fov: number, soon: boolean) {
    if (soon || calm()) {
      this.camera.position.copy(eye);
      this.camera.up.copy(this.up!);
      this.camera.fov = fov;
      this.camera.updateProjectionMatrix();
      this.controls.target.copy(target);
      this.controls.update();
      this.flight = undefined;
    } else this.flight = { t: 0, from: [this.camera.position.clone(), this.controls.target.clone(), this.camera.fov, this.camera.up.clone()], to: [eye, target, fov] };
    this.dirty = true;
  }

  private tick = (now: number) => {
    this.frame = requestAnimationFrame(this.tick);
    const dt = Math.min((now - this.last) / 1000, 0.05);
    this.last = now;
    if (!this.act) return;
    if (this.flight) {
      const f = this.flight;
      f.t = Math.min(f.t + dt / 0.9, 1);
      this.camera.position.lerpVectors(f.from[0], f.to[0], ease(f.t));
      this.controls.target.lerpVectors(f.from[1], f.to[1], ease(f.t));
      this.camera.fov = THREE.MathUtils.lerp(f.from[2], f.to[2], ease(f.t));
      this.camera.updateProjectionMatrix();
      // Tilts over on the way from the bench to the wall. The controls' limits only count once it is there.
      this.camera.up.lerpVectors(f.from[3], this.up!, ease(f.t)).normalize();
      this.camera.lookAt(this.controls.target);
      if (f.t === 1) this.flight = undefined;
      this.dirty = true;
    } else this.controls.update();
    if (this.playing) {
      this.seek(Math.min(this.t + dt / this.act.seconds, 1));
      if (this.t === 1) this.playing = false;
      this.ontime(this.t);
    }
    // A few rays a frame while the lamp is being hung: done before it goes on.
    if (this.act.on.includes('ground') && this.walls.cast(this.renderer, this.spec, 'lamp')) {
      for (const r of this.walls.all) r.mesh.material.uniforms.uCount.value = this.walls.rays.lamp;
      this.dirty = true;
    }
    if (!this.dirty) return;
    this.dirty = false;
    sharpDepth(this.camera, this.controls.target);
    this.renderer.render(this.scene, this.camera);
  };
}
