// A star that is drawn a little unevenly becomes exactly even; other pictures stay as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { compose, runOn, trim } from '../src/lib/picture.ts';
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
  const cuts = two({ x: -50, invert: true });
  assert.deepEqual([look(cuts, -50, 10), look(cuts, -50, -10), look(cuts, -90, 10)], [0, 255, 255]);
  const covers = two({ x: -50, hides: true });
  assert.deepEqual([look(covers, -50, 10), look(covers, -50, -10), look(covers, -90, -10)], [255, 0, 255]);
  // Turned a quarter to the left, its upper half is the left one.
  const turned = two({ x: 50, rotation: 90 });
  assert.deepEqual([look(turned, 40, 0), look(turned, 60, 0)], [255, 0]);
});

test('what the lowest picture says about its surroundings holds for all', () => {
  const ink = full(50, 50, 0);
  const c = compose([{ ink, placement: at({ width: 100, surround: true }) }, { ink: full(50, 50), placement: at({ width: 100, x: 400, invert: true }) }], lamp, 900);
  assert.ok(c.placement.surround && !c.placement.invert);
  assert.deepEqual([look(c, 0, 0), look(c, 200, 0), look(c, 400, 0)], [0, 255, 0]);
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
