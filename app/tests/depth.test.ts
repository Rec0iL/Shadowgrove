import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nearest } from '../src/lib/depth.ts';

test('from every distance the picture in the cover is told from the cover', () => {
  for (let d = 40; d <= 16000; d += 40) {
    const step = d ** 2 / (nearest(d) * 2 ** 24);
    assert.ok(step < 0.6 / 10, `from ${d} mm the view only tells ${step.toFixed(2)} mm apart`);
  }
});
