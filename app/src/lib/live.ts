import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { runOn } from './picture';
import type { Built, Ink, Spec, Vec3 } from './types';

/** Points of the LED the live shadow is drawn from. */
const TAPS = 32;
/** So many of them are enough where they agree. */
const FIRST = 8;
/** Sheets that make up the live shade's wall. */
const SHEETS = 5;
/** From spec.rs and base.rs. */
const [SLIDE, FRAME, BOSS, STEM, SUNK] = [0.3, 3.4, 1.6, 5, 0.6];

/** Where the viewer sees a point of the wall: a corner's walls come towards them (spec.rs). Elsewhere they are infinitely far away. */
export function seen(x: number, y: number, viewer: number): [number, number] {
  const k = viewer === Infinity ? 1 : viewer / Math.max(viewer - Math.abs(x), viewer / 20);
  return [x * k, y * k];
}

type Point = [number, number];
/** Flat pieces the live preview makes a round shade of. */
const ROUND = 128;

/** Corners of the shade's inside, counter-clockwise from the bottom, for a shade with `half` 1 (outline.rs). */
function corners(s: Spec): Point[] {
  const n = s.sides || ROUND;
  const angle = s.sides ? Math.PI / n : 0;
  const first = turned(s) - Math.PI / 2 - angle;
  return Array.from({ length: n }, (_, k) => {
    const a = first + (k / n) * 2 * Math.PI;
    return [Math.cos(a) / Math.cos(angle), (Math.sin(a) / Math.cos(angle)) * s.tall];
  });
}
const turned = (s: Spec) => (s.pointed && s.sides === 4 ? Math.PI / 4 : 0);

/** Each side: outwards, how far out, how long, and how much of that is sideways. */
const flats = (c: Point[]) =>
  c.map(([x, y], k) => {
    const [dx, dy] = [c[(k + 1) % c.length][0] - x, c[(k + 1) % c.length][1] - y];
    const long = Math.hypot(dx, dy);
    return { n: [dy / long, -dx / long], d: (x * dy - y * dx) / long, long, flat: dx / long };
  });

/** The corners with every side `by` further out. */
function moved(c: Point[], by: number): Point[] {
  const sides = flats(c);
  return c.map(([x, y], k) => {
    const [a, b] = [sides[(k + c.length - 1) % c.length].n, sides[k].n];
    const far = by / (1 + a[0] * b[0] + a[1] * b[1]);
    return [x + far * (a[0] + b[0]), y + far * (a[1] + b[1])];
  });
}

/** The same outline with a corner wherever it crosses the fold of a room's corner. */
const folded = (c: Point[]): Point[] =>
  c.flatMap((a, k) => {
    const b = c[(k + 1) % c.length];
    return a[0] * b[0] < -1e-9 ? [a, [0, a[1] + ((b[1] - a[1]) * a[0]) / (a[0] - b[0])] as Point] : [a];
  });

/** Width and height of the regular shape with `half` 1. */
export function even(s: Spec): Point {
  const c = corners({ ...s, tall: 1 });
  return [0, 1].map((i) => Math.max(...c.map((p) => p[i])) - Math.min(...c.map((p) => p[i]))) as Point;
}

/** The smallest shade, as far as it is known: for another stretch the engine has yet to say. */
export const leastOf = (b: Pick<Built, 'least_half' | 'spec'> | null | undefined, s: Spec) => (!b ? 48 : b.spec.tall === s.tall ? b.least_half : 0);

/** The widest glue tab: a whole side, or a quarter of a round lamp (outline.rs, tab_room). */
export function tabRoom(s: Spec, half: number): number {
  const corner = s.mode === 'corner';
  const diamond = s.pointed && s.sides === 4 && s.tall === 1;
  const slant = corner ? Math.sqrt(1.5) : 1;
  if (!s.sides) return Math.floor(half * Math.min(s.tall, 1) * slant * Math.SQRT2);
  return Math.floor(half * Math.max(...flats(corners(s)).map((f) => f.long * (!corner ? 1 : diamond ? slant : Math.hypot(1, f.flat)))));
}

/** The lamp's sizes as the engine will settle them (spec.rs). `least`: smallest shade the base fits in. */
export function sizes(s: Spec, least: number) {
  const half = Math.max(s.half, least);
  // A corner lamp is folded into the corner; heights are over the walls (spec.rs).
  const corner = s.mode === 'corner';
  const { sides, tall } = s;
  const turn = turned(s);
  const wide = corner ? Math.SQRT2 : 1;
  const viewer = corner ? s.viewer : Infinity;
  const angle = sides ? Math.PI / sides : 0;
  const outline = corners(s).map(([x, y]): Point => [x * half, y * half]);
  // From the axis to the nearest and the furthest point of its inside.
  const near = !sides ? half * Math.min(tall, 1) : tall === 1 ? half : Math.min(...flats(outline).map((f) => f.d));
  const far = Math.max(...outline.map(([x, y]) => Math.hypot(x, y)));
  const slot = s.switch_kind === 'slot';
  const button = slot ? s.slot_height + 2 * s.slot_rim : Math.max(s.switch_hole * 1.36, s.switch_hole + 3.5, 15, s.switch_head);
  const up = slot ? (s.slot_width + 2 * s.slot_rim + button) / 2 : (button / 2) * wide;
  const inside = Math.max(2.4 * wide + up + button / 2 + 1, s.power === 'battery' ? (s.led_kind === 'star' && s.cells === 'aaa' ? 15.6 : 18.1) * wide : 0);
  const base = corner ? inside + 3.2 * wide : Math.max(button + 6.6, 26);
  const strip = base + (s.magnets ? (s.magnet_h + 1.2) * wide + 0.8 + (s.frame_tabs ? s.tab_height : 0) : 1);
  const ceiling = s.mode === 'ceiling';
  const disc = Math.max(s.disc_height, strip + 45);
  const led = Math.min(Math.max(s.led_height, corner ? Math.max(strip + 36, base + 42) : strip + 25), ceiling ? disc - 25 : Infinity);
  const black = (s.blackout || s.placement.surround) && !ceiling;
  const limit = Math.max(led * s.reach, strip + 2);
  const top = ceiling ? disc : black ? led + 14 : limit;
  const ground = ceiling ? ((near - 4.25) * (s.ceiling - led)) / (disc - led) : seen((far * led) / (led - strip), 0, viewer)[0];
  return { half, tall, outline, near, far, angle, turn, viewer, base, strip, disc, led, black, limit, top, ground };
}
type Sizes = ReturnType<typeof sizes>;

/** What the lamp's base covers and how far light reaches: outlines on the wall as the viewer sees it. */
export function outlines(s: Spec, z: Sizes): { dead_zone: [number, number][]; reach: [number, number][] } {
  const ring = (height: number, half: number) => {
    const out: [number, number][] = [];
    for (let i = 0; i < 144; i++) {
      const a = ((i + 0.5) / 144) * 2 * Math.PI;
      const side = z.angle && Math.round(a / (2 * z.angle)) * 2 * z.angle;
      const r = half / Math.cos(z.angle ? a - side : 0);
      const [x, y] = [r * Math.cos(a - Math.PI / 2 + z.turn), r * Math.sin(a - Math.PI / 2 + z.turn) * z.tall];
      const up = height - z.led;
      if (s.mode === 'ceiling') {
        const k = (s.ceiling - z.led) / up;
        out.push([-x * k, y * k]);
        continue;
      }
      if (up >= -1e-6) continue;
      let k = z.led / -up;
      // An LED does not light what is behind it: that is where a corner's walls end up.
      if (s.mode === 'corner') k = Math.min(k, z.led / Math.max(Math.abs(x), 1e-9));
      out.push(seen(x * k, y * k, z.viewer));
    }
    return out;
  };
  if (s.mode === 'ceiling') return { dead_zone: [], reach: ring(z.disc, z.half * (1 - 4.25 / z.near)) };
  return { dead_zone: ring(z.strip, z.half), reach: ring(z.limit, z.half) };
}

/** Shared by the wall and the shade: one change moves both. */
export const optics = {
  uInk: { value: null as THREE.Texture | null },
  uInkSize: { value: new THREE.Vector2(1, 1) },
  /** Darkness is `ink * x + y`; 0.5 is the outline. */
  uTone: { value: new THREE.Vector2(1, 0) },
  uSoft: { value: 0 },
  /** x, y, picture pixels per mm, rotation. */
  uPlace: { value: new THREE.Vector4() },
  /** Where a ring starts, how far it goes, how often it repeats (0: one flat picture). */
  uRing: { value: new THREE.Vector3() },
  uAround: { value: 0 },
  /** Radius of a round picture in its pixels, or 0. */
  uRound: { value: 0 },
  uKind: { value: 0 },
  uHalf: { value: 50 },
  /** Height stretched against the width. */
  uTall: { value: 1 },
  /** Half the angle of a side; 0 for round. */
  uAngle: { value: 0 },
  /** How far the sides are turned. */
  uTurn: { value: 0 },
  uLamp: { value: new THREE.Vector3() },
  /** Closed below x, open or closed above y, disc at z. */
  uLevel: { value: new THREE.Vector3() },
  uBlack: { value: 0 },
  uPost: { value: 0 },
  uCeiling: { value: 0 },
  /** From a corner to the viewer's eye. */
  uViewer: { value: 1 },
  uTaps: { value: [] as THREE.Vector3[] },
};

/** The engine's rays (shade.rs, picture.rs), for one point at a time. */
export const RAYS_GLSL = /* glsl */ `
  uniform sampler2D uInk;
  uniform vec2 uInkSize, uTone;
  uniform vec4 uPlace;
  uniform vec3 uRing, uLevel, uLamp, uTaps[${TAPS}];
  uniform float uSoft, uAround, uRound, uHalf, uAngle, uBlack, uPost, uTurn, uCeiling, uViewer, uTall;
  uniform int uKind;
  const float TURN = 6.283185307179586;

  float inkAt(vec2 px) {
    vec2 uv = px / uInkSize;
    if (uv.y < 0.0 || uv.y > 1.0 || (uRing.z == 0.0 && (uv.x < 0.0 || uv.x > 1.0))) return uAround;
    return textureLod(uInk, uv, uSoft).r * uTone.x + uTone.y;
  }
  /** Darkness wanted where the viewer sees a point of the wall. */
  float wanted(vec2 p) {
    if (uRing.z == 0.0) {
      vec2 d = p - uPlace.xy;
      float s = sin(uPlace.w), c = cos(uPlace.w);
      vec2 px = vec2(d.x * c + d.y * s, d.x * s - d.y * c) * uPlace.z;
      float ink = inkAt(uInkSize * 0.5 + px);
      return uRound > 0.0 ? mix(ink, uAround, clamp(length(px) - uRound + 0.5, 0.0, 1.0)) : ink;
    }
    float r = max(length(p), 1e-6);
    if (uKind == 2) p = vec2(-p.x, p.y) * max(2.0 * uRing.x - r, 0.0) / r;
    float o = (length(p) - uRing.x) / uRing.y;
    if (o <= 0.0) return 1.0;
    float turn = (atan(p.x, p.y) + uPlace.w) / TURN * uRing.z;
    return inkAt(vec2(fract(turn) * uInkSize.x, min((1.0 - o) * uInkSize.y, uInkSize.y - 0.5)));
  }
  /** Squeezed back to the regular shape: rays stay straight. */
  vec2 even(vec2 p) {
    return vec2(p.x, p.y / uTall);
  }
  /** Outward direction of the side a point of the regular shape lies on. */
  vec2 outward(vec2 p) {
    if (uAngle == 0.0) return p / max(length(p), 1e-6);
    float a = (floor((atan(p.y, p.x) + TURN * 0.25 - uTurn) / (2.0 * uAngle) + 0.5)) * 2.0 * uAngle - TURN * 0.25 + uTurn;
    return vec2(cos(a), sin(a));
  }
  /** Where the viewer sees a point of the wall: a corner's walls come towards them. */
  vec2 seen(vec2 p) {
    return uKind == 1 ? p * (uViewer / max(uViewer - abs(p.x), uViewer * 0.05)) : p;
  }
  /** Where a point of the shade's inside throws its shadow, seen from the light's middle. */
  vec2 lands(vec3 p) {
    float up = p.z - uLamp.z;
    if (uKind == 2) return vec2(-p.x, p.y) * (uCeiling - uLamp.z) / up;
    return seen(p.xy * (up < -1e-5 ? uLamp.z / -up : 1e9));
  }
  /** Whether there is material (above 0.5) at a point of the shade's inside. */
  float solidAt(vec3 p) {
    vec2 q = even(p.xy), n = outward(q);
    if (uKind == 2) return uHalf - dot(n, q) < 4.25 * length(even(n)) ? 1.0 : wanted(lands(p));
    if (p.z <= uLevel.x) return 1.0;
    if (p.z > uLevel.y) return uBlack;
    if (uPost > 0.0) {
      // Along the side, a millimetre of it is so long in the regular shape.
      float mm = 1.0 / length(vec2(n.y, n.x * uTall));
      float across = abs(n.x * q.y - n.y * q.x);
      if (uAngle == 0.0) {
        float a = (atan(q.y, q.x) / TURN) * 4.0 - 0.5;
        across = abs(a - floor(a + 0.5)) * TURN * uHalf / 4.0;
        if (across < uPost * mm) return 1.0;
      } else if (uHalf * tan(uAngle) - across < uPost * mm) return 1.0;
    }
    return wanted(lands(p));
  }
  /** The point of the shade's inside in the direction from \`eye\` to p, its height over the wall. */
  vec3 passes(vec3 eye, vec3 p) {
    if (uKind == 1) {
      // Folded flat: rays stay straight.
      float side = p.x < 0.0 ? -1.0 : 1.0;
      eye.z -= side * eye.x;
      p.z -= side * p.x;
    }
    vec3 d = p - eye;
    if (uKind == 2) return eye + d * ((uLevel.z - eye.z) / d.z);
    vec2 n = outward(even(p.xy));
    return eye + d * ((uHalf - dot(n, even(eye.xy))) / max(dot(n, even(d.xy)), 1e-6));
  }
  /** Share of the light that reaches a point of the wall. */
  float reaches(vec3 p) {
    // Behind the base itself.
    vec2 q = even(p.xy);
    if (uKind != 2 && dot(outward(q), q) <= uHalf) return 0.0;
    float lit = 0.0;
    for (int i = 0; i < ${TAPS}; i++) {
      lit += step(solidAt(passes(uLamp + uTaps[i], p)), 0.5);
      // Most of the wall is plainly lit or dark: only edges need every point.
      if (i == ${FIRST - 1} && (lit == 0.0 || lit == ${FIRST}.0)) return lit / ${FIRST}.0;
    }
    return lit / ${TAPS}.0;
  }
`;

/** Where the live shade and the live cover picture have material, as GLSL. */
export const SHADE = 'solidAt(passes(uLamp, vAt))';
export const COVER = 'wanted(seen(vAt.xy))';
/** The cap is round and in the middle, and so much closer to the viewer's eye (base.rs, pictured_cap). */
export const CAP = 'wanted(uKind == 1 ? vAt.xy * (uViewer / (uViewer - vAt.z)) : vAt.xy)';

/** The same material, drawn only where `solid` is above 0.5. */
export function pierced(of: THREE.MeshStandardMaterial, solid: string): THREE.MeshStandardMaterial {
  const m = of.clone();
  m.customProgramCacheKey = () => solid;
  m.onBeforeCompile = (p) => {
    Object.assign(p.uniforms, optics);
    p.vertexShader = p.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vAt;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvAt = position;');
    p.fragmentShader = p.fragmentShader
      .replace('#include <common>', `#include <common>\nvarying vec3 vAt;\n${RAYS_GLSL}`)
      // Last: the flat shading needs the pixels next to a hole.
      .replace('#include <dithering_fragment>', `#include <dithering_fragment>\nif (${solid} < 0.5) discard;`);
  };
  return m;
}

/** The unpierced shade: sheets from its inside to its outside, every point on its ray from the light. */
export function shell(s: Spec, z: Sizes): THREE.BufferGeometry {
  const at: number[] = [];
  const index: number[] = [];
  const corner = s.mode === 'corner';
  const c = corner ? folded(z.outline) : z.outline;
  const n = c.length;
  const flat = s.mode === 'ceiling';
  for (let k = 0; k < SHEETS; k++) {
    const out = (k / (SHEETS - 1)) * s.thickness;
    const first = at.length / 3;
    if (flat) {
      const up = 1 + out / (z.disc - z.led);
      at.push(0, 0, z.disc + out);
      for (let i = 0; i <= n; i++) {
        const [x, y] = c[i % n];
        at.push(x * up, y * up, z.disc + out);
        if (i < n) index.push(first, first + i + 1, first + i + 2);
      }
      continue;
    }
    for (let i = 0; i <= n; i++) {
      const [x, y] = c[i % n];
      // Round it is equally thick everywhere, with flat sides the nearest one is as thick as asked for.
      const wide = 1 + out / (s.sides ? z.near : (z.half * z.tall) / Math.hypot((x / z.half) * z.tall, y / z.half / z.tall));
      const over = corner ? Math.abs(x * wide) : 0;
      for (const v of [0, z.strip, z.top]) at.push(x * wide, y * wide, (v ? z.led + (v - z.led) * wide : 0) + over);
      if (i === n) continue;
      const b = first + i * 3;
      for (const q of [b, b + 1]) index.push(q, q + 3, q + 4, q, q + 4, q + 1);
    }
  }
  // The upper edge, from the first sheet to the last.
  const last = (SHEETS - 1) * (n + 1) * 3;
  for (let i = 2; !flat && i < n * 3; i += 3) index.push(i, last + i, last + i + 3, i, last + i + 3, i + 3);
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(at, 3));
  g.setIndex(index);
  return g;
}

/** Where the magnets sit (outline.rs, magnet_spots). */
function magnetSpots(s: Spec, z: Sizes, half: number): Point[] {
  const c = moved(z.outline, half - z.half);
  const n = c.length;
  if (!s.sides) return [1, 3, 5, 7].map((k) => c[(k * n) / 8]);
  const middles = c.map(([x, y], k): Point => [(x + c[(k + 1) % n][0]) / 2, (y + c[(k + 1) % n][1]) / 2]);
  if (s.mode !== 'corner') return c;
  if (z.turn && z.tall === 1) return middles;
  const off = ([x]: Point) => Math.abs(x) > s.magnet_d + 4;
  const spots = c.filter(off);
  return spots.length < 4 ? [...spots, ...middles.filter(off)] : spots;
}

/** The cover's plain top, and the area its picture can take (base.rs), as sheets up to its height. */
export function lid(s: Spec, z: Sizes): { top: THREE.BufferGeometry; picture: THREE.BufferGeometry } | null {
  if (s.cover_picture === 'none' || s.mode === 'ceiling' || s.placement.layout === 'ring') return null;
  const glued = s.cover_picture === 'glued';
  const gap = glued ? 0.3 : -0.5;
  const half = s.magnets ? z.half - SLIDE : z.half - 0.1;
  const corner = s.mode === 'corner';
  const magnet = (s.magnet_d + s.clearance) / 2;
  const spots = s.magnets ? magnetSpots(s, z, half - s.magnet_d / 2 - 2.6) : [];
  const plate = (edge: number, stem: number, hole: number) => {
    const c = moved(z.outline, edge - z.half);
    if (corner) {
      const shape = new THREE.Shape(folded(c).filter(([x]) => x > -1e-6).map(([x, y]) => new THREE.Vector2(x, y)));
      shape.lineTo(0, stem);
      shape.absarc(0, 0, stem, Math.PI / 2, -Math.PI / 2, true);
      for (const [x, y] of spots) if (x > 0) shape.holes.push(new THREE.Path().absellipse(x, y, hole * Math.SQRT1_2, hole, 0, 2 * Math.PI, false, 0));
      const right = new THREE.ShapeGeometry(shape, 24);
      const left = right.clone().scale(-1, 1, 1);
      left.setIndex(Array.from(left.index!.array).reverse());
      const both = mergeGeometries([right, left])!;
      const p = both.attributes.position;
      for (let i = 0; i < p.count; i++) p.setZ(i, Math.abs(p.getX(i)));
      both.computeVertexNormals();
      return both;
    }
    const shape = new THREE.Shape(c.map(([x, y]) => new THREE.Vector2(x, y)));
    shape.holes.push(new THREE.Path().absarc(0, 0, stem, 0, 2 * Math.PI));
    for (const [x, y] of spots) shape.holes.push(new THREE.Path().absarc(x, y, hole, 0, 2 * Math.PI));
    return new THREE.ShapeGeometry(shape, 24);
  };
  const stem = STEM + s.clearance;
  const top = plate(half, stem, magnet).translate(0, 0, z.base + 0.03);
  const flat = plate(s.magnets ? z.half - 0.1 - FRAME - gap : half - 1.2, stem + gap, magnet + BOSS + gap);
  const sheets = Array.from({ length: glued ? SHEETS : 1 }, (_, k) => flat.clone().translate(0, 0, z.base + 0.06 + (k / (SHEETS - 1)) * SUNK));
  return { top, picture: mergeGeometries(sheets)! };
}

/** A plain skin over the built cap, and one for its picture: its top, and its side as deep as the picture goes. */
export function capSkins(built: THREE.Box3, depth: number): THREE.BufferGeometry[] {
  // CAP in base.rs: the picture goes through the cap's top at most.
  const deep = Math.min(depth, 1.6);
  return [0.05, 0.1].map((out) => {
    const r = built.max.x + out;
    return new THREE.CylinderGeometry(r, r, deep, 96).rotateX(Math.PI / 2).translate(0, 0, built.max.z + out - deep / 2);
  });
}

let shown: Ink | undefined;
let shownAs = '';

/** Sets the shared values. Costs microseconds, unless the picture itself is another one. */
export function aim(s: Spec, z: Sizes, ink: Ink) {
  const o = optics;
  const p = s.placement;
  const as = p.surround ? p.layout : '';
  if (ink !== shown || as !== shownAs) {
    [shown, shownAs] = [ink, as];
    o.uInk.value?.dispose();
    const t = new THREE.DataTexture(p.surround ? runOn(ink, p.layout === 'ring') : ink.data, ink.w, ink.h, THREE.RedFormat);
    t.unpackAlignment = 1;
    t.wrapS = THREE.RepeatWrapping;
    t.magFilter = THREE.LinearFilter;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.generateMipmaps = true;
    t.needsUpdate = true;
    o.uInk.value = t;
    o.uInkSize.value.set(ink.w, ink.h);
  }
  o.uTone.value.set(p.invert ? -1 : 1, (p.invert ? 1 : 0) + 0.5 - p.threshold);
  // The engine's two running means over 2r + 1 pixels are about as wide as this.
  o.uSoft.value = p.smooth >= 0.5 ? Math.log2((2 * Math.round(p.smooth) + 1) * 0.8) : 0;
  o.uPlace.value.set(p.x, p.y, ink.w / p.width, (p.rotation * Math.PI) / 180);
  o.uRing.value.set(z.ground, p.ring_height, p.layout === 'ring' ? p.ring_repeat : 0);
  o.uAround.value = p.surround ? 1 : 0;
  o.uRound.value = ink.round;
  o.uKind.value = s.mode === 'ceiling' ? 2 : s.mode === 'corner' ? 1 : 0;
  o.uHalf.value = z.half;
  o.uTall.value = z.tall;
  o.uAngle.value = z.angle;
  o.uTurn.value = z.turn;
  o.uLamp.value.set(0, 0, z.led);
  o.uLevel.value.set(z.strip, z.limit, z.disc);
  o.uBlack.value = z.black ? 1 : 0;
  o.uPost.value = z.black && !(p.surround && s.bridges) ? s.bridge_width : 0;
  o.uCeiling.value = s.ceiling;
  o.uViewer.value = s.viewer;
  // Spread like the points the exact shadow is drawn from.
  o.uTaps.value = Array.from({ length: TAPS }, (_, i) => new THREE.Vector3(...ledPoint(i, s.led_spot)));
}

/** A sequence that covers the glowing ball evenly wherever it stops. */
export function ledPoint(i: number, across: number): Vec3 {
  const z = 1 - 2 * ((0.5 + i * 0.7548776662) % 1);
  const a = 2 * Math.PI * ((0.5 + i * 0.5698402909) % 1);
  const q = Math.sqrt(1 - z * z) * (across / 2);
  return [q * Math.cos(a), q * Math.sin(a), (z * across) / 2];
}
