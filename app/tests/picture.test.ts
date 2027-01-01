// A star that is drawn a little unevenly becomes exactly even; other pictures stay as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { compose, runOn, spread, trim } from '../src/lib/picture.ts';
import { DEFAULTS, type Ink, type Placement } from '../src/lib/types.ts';

const N = 600;
/** Draws `dark` into a square, with soft edges left out. */
const draw = (dark: (x: number, y: number) => boolean) => ({ w: N, h: N, round: 0, data: Uint8Array.from({ length: N * N }, (_, i) => (dark((i % N) - 300, 300 - Math.floor(i / N)) ? 255 : 0)) });
/** A star of `n` points, each `off` longer or shorter than it should be. */
const star = (n: number, skip: number, off: number) => {
  const at = (k: number) => { const [a, r] = [((k % n) / n) * 2 * Math.PI, 250 * (1 + off * Math.sin(7 * (k % n) + 1))]; return [r * Math.sin(a), r * Math.cos(a)]; };
  return draw((x, y) => Array.from({ length: n }, (_, k) => k).some((k) => {
    const [[a, b], [c, d]] = [at(k), at(k + skip)], [u, v] = [c - a, d - b], t = Math.min(1, Math.max(0, ((x - a) * u + (y - b) * v) / (u * u + v * v)));
    return Math.hypot(x - a - t * u, y - b - t * v) < 18;
  }));
};
/** Share of the dark that has nothing opposite it, a turn on. */
const unlike = (p: { w: number; h: number; data: Uint8Array }, n: number) => {
  const [mx, my, s, c] = [(p.w - 1) / 2, (p.h - 1) / 2, Math.sin((2 * Math.PI) / n), Math.cos((2 * Math.PI) / n)];
  let [dark, bad] = [0, 0];
  p.data.forEach((v, i) => {
    if (v < 128) return;
    const [x, y] = [(i % p.w) - mx, Math.floor(i / p.w) - my];
    dark++;
    if (!(p.data[Math.round(my + x * s + y * c) * p.w + Math.round(mx + x * c - y * s)] > 90)) bad++;
  });
  return bad / dark;
};

for (const [n, skip] of [[3, 1], [4, 1], [5, 2], [6, 2], [7, 2], [8, 3]])
  test(`a star with ${n} points`, () => {
    const [even, asDrawn] = [trim(star(n, skip, 0.012)), trim(star(n, skip, 0.012), true)];
    assert.ok(even.uneven && asDrawn.uneven);
    assert.ok(unlike(even, n) < 0.008, `${unlike(even, n)}`);
    assert.ok(unlike(asDrawn, n) > 2 * unlike(even, n) + 0.005, `as drawn: ${unlike(asDrawn, n)}`);
  });

test('what is not regular stays as it is', () => {
  const heart = draw((x, y) => ((x / 200) ** 2 + (y / 200) ** 2 - 1) ** 3 - (x / 200) ** 2 * (y / 200) ** 3 < 0);
  const missing = star(6, 2, 0);
  for (let i = 0; i < N * N; i++) if (Math.hypot((i % N) - 300, 300 - Math.floor(i / N) - 230) < 90) missing.data[i] = 0;
  const lines = draw((x, y) => Math.hypot(x, y) < 250 && ((x * 0.8 + y * 0.6) % 6 + 6) % 6 < 3);
  for (const p of [heart, missing, lines, draw((x, y) => Math.hypot(x, y) < 200)]) assert.ok(!trim(p).uneven);
});

test('with darkness around it, a dark edge is dark up to the last pixel', () => {
  const soft = (i: number) => Math.min(i % 9, Math.floor(i / 9), 8 - (i % 9), 8 - Math.floor(i / 9)) < 1;
  const square = { w: 9, h: 9, round: 0, data: Uint8Array.from({ length: 81 }, (_, i) => (soft(i) ? 90 : 255)) };
  assert.ok(runOn(square, false).every((v) => v === 255));
  const far = (i: number) => Math.hypot((i % 40) - 19.5, Math.floor(i / 40) - 19.5);
  const disc = { w: 40, h: 40, round: 18, data: Uint8Array.from({ length: 1600 }, (_, i) => 255 * Math.min(Math.max(18.5 - far(i), 0), 1)) };
  assert.ok(runOn(disc, false).every((v) => v === 255));
});

// ---- several pictures as one
const full = (w: number, h: number, v = 255): Ink => ({ w, h, round: 0, data: new Uint8Array(w * h).fill(v) });
const at = (more: Partial<Placement>): Placement => ({ ...DEFAULTS.placement, ...more });
const lamp = { inner: 100, middle: 60, ceiling: false, reach: 600 };
/** Darkness at a point of the wall. */
const look = (c: ReturnType<typeof compose>, x: number, y: number) => {
  const k = c.ink.w / c.placement.width;
  return c.ink.data[Math.floor(c.ink.h / 2 - (y - c.placement.y) * k) * c.ink.w + Math.floor(c.ink.w / 2 + (x - c.placement.x) * k)];
};

test('of two pictures, the upper one adds, cuts out or covers', () => {
  // Dark on the left half, 200 x 100 at the origin; the other, 40 x 40, is dark in its upper half.
  const low = { ink: { ...full(200, 100), data: Uint8Array.from({ length: 20000 }, (_, i) => (i % 200 < 100 ? 255 : 0)) }, placement: at({ width: 200 }) };
  const ink = { ...full(40, 40), data: Uint8Array.from({ length: 1600 }, (_, i) => (i < 800 ? 255 : 0)) };
  const two = (more: Partial<Placement>) => compose([low, { ink, placement: at({ width: 40, ...more }) }], lamp, 900);
  const adds = two({ x: 50 });
  assert.deepEqual([look(adds, -50, 0), look(adds, 50, 10), look(adds, 50, -10)], [255, 255, 0]);
  const cuts = two({ x: -50, joins: 'cuts' });
  assert.deepEqual([look(cuts, -50, 10), look(cuts, -50, -10), look(cuts, -90, 10)], [0, 255, 255]);
  const covers = two({ x: -50, joins: 'covers' });
  assert.deepEqual([look(covers, -50, 10), look(covers, -50, -10), look(covers, -90, -10)], [255, 0, 255]);
  // Light and dark swapped: its lower half is the dark one, also over nothing but light.
  const swapped = two({ x: 50, invert: true });
  assert.deepEqual([look(swapped, 50, 10), look(swapped, 50, -10), look(swapped, 90, 0)], [0, 255, 0]);
  // Turned a quarter to the left, its upper half is the left one.
  const turned = two({ x: 50, rotation: 90 });
  assert.deepEqual([look(turned, 40, 0), look(turned, 60, 0)], [255, 0]);
});

test('what the lowest picture says about its surroundings holds for all', () => {
  const ink = full(50, 50, 0);
  const c = compose([{ ink, placement: at({ width: 100, surround: true }) }, { ink: full(50, 50), placement: at({ width: 100, x: 400, joins: 'cuts' }) }], lamp, 900);
  assert.ok(c.placement.surround && !c.placement.invert);
  assert.deepEqual([look(c, 0, 0), look(c, 200, 0), look(c, 400, 0)], [0, 255, 0]);
});

test('darkness around the picture is around all of them', () => {
  const ground = { ink: full(50, 50, 0), placement: at({ width: 100, surround: true }) };
  // Light with a dark left half, beside the first, half over it, and round.
  const ink = { ...full(100, 100), data: Uint8Array.from({ length: 10000 }, (_, i) => (i % 100 < 50 ? 255 : 0)) };
  const beside = compose([ground, { ink, placement: at({ width: 100, x: 200 }) }], lamp, 900);
  assert.deepEqual([0, 100, 175, 225, 249, 252].map((x) => look(beside, x, 0)), [0, 255, 255, 0, 0, 255]);
  const over = compose([ground, { ink: full(50, 50, 0), placement: at({ width: 100, x: 60 }) }], lamp, 900);
  for (let x = -48; x < 109; x += 0.5) assert.equal(look(over, x, 0), 0, `no line at ${x}`);
  // A dark one leaves no trace: no line of light along its edge, straight, turned or round.
  const black = { ...full(100, 100), round: 49 };
  for (const two of [{ ink: full(100, 100), placement: at({ width: 100, x: 200 }) }, { ink: full(100, 100), placement: at({ width: 100, x: 200, rotation: 30 }) }, { ink: black, placement: at({ width: 100, x: 200 }) }]) {
    const c = compose([ground, two], lamp, 900);
    for (let x = 120; x < 252; x += 0.5) for (const y of [-40, 0, 30]) assert.ok(look(c, x, y) > 250, `light at ${x}, ${y}`);
  }
});

test('every combination of settings gives what it says', () => {
  // A chequered picture: 4 fields wide, 3 high. Dark at (u, v), from 0 to 1, or null close to an edge.
  const field = (u: number, v: number) => { const [a, b] = [u * 4, v * 3], near = (x: number) => Math.abs(x - Math.round(x)) < 0.12; return near(a) || near(b) ? null : (Math.floor(a) + Math.floor(b)) % 2 === 0; };
  const chequer = (round: number): Ink => ({ w: 240, h: 240, round, data: Uint8Array.from({ length: 57600 }, (_, i) => ((Math.floor((i % 240) / 60) + Math.floor(i / 240 / 80)) % 2 ? 0 : 255)) });
  const inks = [chequer(0), chequer(119)];
  /** Whether a picture is dark at a point of the wall: 'out' beyond its frame, null where it is too close to call. */
  const dark = (l: { ink: Ink; placement: Placement }, x: number, y: number) => {
    const p = l.placement;
    if (p.layout === 'ring') {
      const o = (Math.hypot(x, y) - lamp.inner) / p.ring_height;
      if (Math.abs(o) < 0.03 || Math.abs(o - 1) < 0.03) return null;
      if (o > 1) return 'out';
      const turn = Math.atan2(x, y) / (2 * Math.PI) + p.rotation / 360, f = o < 0 ? !p.invert : field(turn - Math.floor(turn), 1 - o);
      return f === null ? null : o < 0 || f !== p.invert;
    }
    const a = (p.rotation * Math.PI) / 180, [dx, dy] = [x - p.x, y - p.y], [u, v] = [(dx * Math.cos(a) + dy * Math.sin(a)) / p.width, (dx * Math.sin(a) - dy * Math.cos(a)) / p.width];
    const edge = (l.ink.round ? Math.hypot(u, v) : Math.max(Math.abs(u), Math.abs(v))) - 0.5;
    if (Math.abs(edge) < 0.03) return null;
    const f = field(u + 0.5, v + 0.5);
    return edge > 0 ? 'out' : f === null ? null : f !== p.invert;
  };
  const should = (layers: { ink: Ink; placement: Placement }[], x: number, y: number) => {
    let [all, free] = [false, false];
    for (const [no, l] of layers.entries()) {
      const d = dark(l, x, y);
      if (d === null) return null;
      if (no === 0) [all, free] = d === 'out' ? [l.placement.surround, l.placement.surround] : [d, false];
      else if (d !== 'out') {
        all = { covers: d, lights: all && d, either: all !== d, cuts: all && !d, adds: free ? d : all || d }[l.placement.joins];
        free = false;
      }
    }
    return all;
  };
  const both = [false, true], joins = ['adds', 'lights', 'cuts', 'either', 'covers'] as const;
  let [ways, points] = [0, 0];
  const check = (...layers: { ink: Ink; placement: Placement }[]) => {
    const c = compose(layers, lamp, 350), h = (c.placement.width * c.ink.h) / c.ink.w;
    ways++;
    for (let x = c.placement.x - c.placement.width / 2 + 2; x < c.placement.x + c.placement.width / 2 - 2; x += 17.3) for (let y = c.placement.y - h / 2 + 2; y < c.placement.y + h / 2 - 2; y += 19.1) {
      const is = should(layers, x, y);
      if (is === null || Math.hypot(x, y) < lamp.middle + 3) continue;
      points++;
      assert.ok(Math.abs(look(c, x, y) - (is ? 255 : 0)) < 60, `${JSON.stringify(layers.map((l) => [l.ink.round, l.placement]))} at ${x}, ${y}: ${look(c, x, y)}, should be ${is}`);
    }
  };
  for (const layout of ['flat', 'ring'] as const) for (const ink of inks) for (const invert of both) for (const surround of both) {
    const low = { ink, placement: at({ layout, invert, surround, width: 400, x: layout === 'flat' ? -60 : 0, ring_height: 120 }) };
    for (const second of ['flat', 'ring'] as const) for (const other of inks) for (const swap of both) for (const join of joins) {
      // Half over the first, half beside it, and turned.
      const high = { ink: other, placement: at({ layout: second, invert: swap, joins: join, width: 300, x: 180, y: 60, rotation: 20, ring_height: 160 }) };
      check(low, high);
      if (second === 'flat' && ink === other) for (const third of joins) for (const last of both) check(low, high, { ink, placement: at({ joins: third, invert: last, width: 200, x: 250, y: -120 }) });
    }
  }
  assert.ok(ways > 500 && points > 100_000, `${ways} ways, ${points} points`);
});

test('a ring stays a ring below a flat picture, and leaves the lamp itself free', () => {
  // The upper half of the strip is light.
  const strip = { ...full(400, 100), data: Uint8Array.from({ length: 40000 }, (_, i) => (i < 20000 ? 0 : 255)) };
  const c = compose([{ ink: strip, placement: at({ layout: 'ring', ring_height: 200 }) }, { ink: full(20, 20), placement: at({ width: 20 }) }], lamp, 900);
  assert.equal(c.placement.layout, 'flat');
  for (const a of [0.3, 2, 4]) assert.deepEqual([80, 150, 250].map((r) => look(c, r * Math.cos(a), r * Math.sin(a))), [255, 255, 0]);
  assert.deepEqual([look(c, 0, 0), look(c, 40, 0)], [255, 0]);
});

test('a picture far out does not cost the others their sharpness', () => {
  const c = compose([{ ink: full(50, 50), placement: at({ width: 100 }) }, { ink: full(50, 50), placement: at({ width: 100, x: 6000 }) }], lamp, 900);
  assert.ok(c.placement.width < 2000 && Math.max(c.ink.w, c.ink.h) <= 900);
});

test('pictures that come together lie side by side round the lamp', () => {
  for (const n of [2, 3, 4, 7, 12]) {
    const all = Array.from({ length: n }, (_, i) => ({ w: 300 + 90 * (i % 4), h: 300 }));
    const at = spread(all, 90, 416).map((p, i) => ({ ...p, r: Math.hypot(p.width, (p.width * all[i].h) / all[i].w) / 2 }));
    at.forEach((p, i) => {
      assert.ok(Math.hypot(p.x, p.y) - p.r > 88 && Math.hypot(p.x, p.y) + p.r < 418, `${n}: ${i} is off the lamp or on it`);
      at.slice(0, i).forEach((q, k) => assert.ok(Math.hypot(p.x - q.x, p.y - q.y) > p.r + q.r - 3, `${n}: ${i} is over ${k}`));
    });
  }
});
