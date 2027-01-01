// A star that is drawn a little unevenly becomes exactly even; other pictures stay as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runOn, trim } from '../src/lib/picture.ts';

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
