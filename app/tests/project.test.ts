// Project files may come from anyone: what fits is taken, the rest is not.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_PICTURES, readProject } from '../src/lib/project.ts';
import { DEFAULTS } from '../src/lib/types.ts';

const source = { type: 'pattern', kind: 'tree', seed: 1, detail: 0.4 };
const read = (more: object) => readProject(JSON.stringify({ app: 'shadowgrove', version: 1, spec: {}, source, ...more }));

test('an older project without the newer settings gets their defaults', () => assert.deepEqual(read({}).spec, DEFAULTS));

test('only what fits is taken', () => {
  const { spec } = read({ spec: { half: 60, mode: 'x', power: 'usb_c', magnets: 'yes', bed: [1, 2], sides: 1e9, thickness: null, unheard: 1, constructor: 'x', placement: { width: 300, layout: 'heap', smooth: 1e9, ring_repeat: 1e9 } } });
  assert.deepEqual(spec, { ...DEFAULTS, half: 60, power: 'usb_c', sides: 8, placement: { ...DEFAULTS.placement, width: 300, smooth: 30, ring_repeat: 12 } });
});

test('several pictures: no more than a lamp takes, each of them tamed', () => {
  const p = read({ others: Array(40).fill({ source, placement: { smooth: 1e9 } }), below: 99 });
  assert.equal(p.others!.length, MOST_PICTURES - 1);
  assert.equal(p.below, MOST_PICTURES - 1);
  assert.equal(p.others![0].placement.smooth, 30);
});

test('what is no lamp is turned away', () => {
  for (const bad of ['', '{', 'null', '[]', '{"app":"other"}']) assert.throws(() => readProject(bad));
  const image = { type: 'image', name: 'a' }, own = { type: 'text', text: 'a', font: 'plain' };
  for (const s of [undefined, {}, { ...source, kind: 'x' }, { ...source, seed: -1 }, { ...image, url: 'https://example.com/a.png' }, { ...image, url: 'javascript:1' }, { type: 'text', text: 'a'.repeat(201), font: 'plain' }, { type: 'text', text: 'a', font: 'x' }, { ...own, own: 'x' }, { ...own, own: { name: 'a', url: 'https://example.com/a.woff2' } }, { ...own, own: { name: 'a', url: 'data:text/html,a' } }]) {
    assert.throws(() => read({ source: s }));
    assert.throws(() => read({ others: [{ source: s }] }));
  }
});

test('a corner lamp from before there were other shapes stays a diamond', () => {
  const shape = (spec: object) => { const s = read({ spec }).spec; return [s.sides, s.pointed, s.tall]; };
  assert.deepEqual(shape({ mode: 'corner', sides: 6 }), [4, true, 1]);
  assert.deepEqual(shape({ mode: 'corner', sides: 6, pointed: false, tall: 1.5 }), [6, false, 1.5]);
  assert.deepEqual(shape({ mode: 'wall', sides: 6 }), [6, false, 1]);
  assert.deepEqual(shape({ sides: 0, tall: 1e9 }), [0, false, 2]);
});
