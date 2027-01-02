// Every text there is, in every language: those in the page's source and those the engine writes.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { test } from 'node:test';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';
import { inflateRawSync } from 'node:zlib';
import { say, sayFile, type Texts } from '../src/lib/say.ts';

const src = new URL('../src/', import.meta.url);
const files = [...['', 'ui/', 'lib/'].flatMap((d) => fs.readdirSync(new URL(d, src)).map((f) => d + f))].filter((f) => /\.(svelte|ts)$/.test(f) && !/i18n|say|worker/.test(f));
const keys = new Set<string>(), spelt = new Set<string>();
for (const f of files) {
  const text = fs.readFileSync(new URL(f, src), 'utf8');
  for (const call of text.matchAll(/\bt\(((?:'(?:[^'\\]|\\.)*'|[^'()])*)/g)) for (const s of call[1].matchAll(/'((?:[^'\\]|\\.)*)'/g)) keys.add(s[1].replace(/\\(.)/g, '$1'));
  // The page's own copies of what the engine writes too: sentence by sentence.
  for (const m of text.matchAll(/\bsay\('([^']+)'\)/g)) spelt.add(m[1]);
  for (const e of text.matchAll(/(?:new Error\(|this\.error = )'([^']+)'/g)) if (/ /.test(e[1])) keys.add(e[1]);
}

/** What the engine says about lamps with every option in turn, in English. Each of several workers asks about its share. */
async function spoken(share: number) {
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('lib/engine.wasm', src)));
  const x = instance.exports as any;
  const ask = (f: string, text: string, ...first: number[]) => {
    const b = new TextEncoder().encode(text), at = x.reserve(b.length) >>> 0;
    new Uint8Array(x.memory.buffer, at, b.length).set(b);
    const r: bigint = x[f](...first, at, b.length), p = Number((r >> 32n) & 0xffffffffn), all = new Uint8Array(x.memory.buffer, p, Number(r & 0xffffffffn)).slice();
    x.release(p, all.length);
    const n = new DataView(all.buffer).getUint32(0, true), head = JSON.parse(new TextDecoder().decode(all.subarray(4, 4 + n)));
    if (head.error) throw new Error(head.error);
    return { head, body: all.subarray(4 + n) };
  };
  ask('draw_pattern', JSON.stringify({ kind: 'mandala', seed: 1, detail: 0 }));
  const base = ask('build', '{}', 1).head.spec, lines = new Set<string>(), docs = new Set<string>();
  const ways: Record<string, unknown[]> = { mode: ['wall', 'corner', 'ceiling'], power: ['battery', 'usb_c'], led_kind: ['hat', 'star'], cells: ['aaa', 'aa'], cap_picture: [false, true], cover_depth: [0.6, 3.2], side_numbers: [false, true], clear_tube: [false, true], switch_kind: ['button', 'slot'], usb_mount: ['board', 'plate'], magnets: [false, true], cover_picture: ['none', 'inlay', 'glued'], one_piece: [false, true], sides: [4, 0], pointed: [false, true], tall: [1, 1.6], tube_length: [10, 300], half: [70, 20] };
  // Each value of an option with each of any other.
  const all = Object.entries(ways).flatMap(([a, va], i) => Object.entries(ways).slice(i + 1).flatMap(([b, vb]) => va.flatMap((p) => vb.map((q) => ({ [a]: p, [b]: q })))));
  // And what hangs on three.
  for (const mode of ways.mode) for (const power of ways.power) for (const led_kind of ways.led_kind) for (const clear_tube of ways.clear_tube) all.push({ mode, power, led_kind, clear_tube });
  for (const mode of ways.mode) for (const pointed of ways.pointed) for (const tall of ways.tall) all.push({ mode, pointed, tall, half: 20 });
  for (const cells of ways.cells) all.push({ led_kind: 'star', power: 'battery', cells });
  for (const mode of ways.mode) all.push({ mode, cover_picture: 'inlay', cap_picture: true });
  for (const over of all.filter((_, i) => i % SHARES === share)) {
    const spec = JSON.stringify({ ...base, cell: 1.5, bridges: false, ...over });
    for (const what of [1, 0]) {
      const { head } = ask('build', spec, what);
      for (const s of [...head.notes, ...head.parts.map((p: any) => p.name), ...head.needs.flatMap((n: any) => [n.name, n.text]), ...head.steps.flatMap((n: any) => [n.title, n.text])]) lines.add(s);
    }
    docs.add(new TextDecoder().decode(ask('file', 'guide').body));
  }
  for (const over of [{}, { switch_kind: 'slot' }]) { ask('build', JSON.stringify({ ...base, ...over }), 2); docs.add(ask('file', 'test').head.note); }
  // The guide is the ZIP's first file; its data follows a header with two lengths in it.
  const zip = ask('file', 'bundle\nHallo Lampe').body, at = new DataView(zip.buffer, zip.byteOffset);
  assert.match(inflateRawSync(zip.subarray(30 + at.getUint16(26, true) + at.getUint16(28, true))).toString(), /^Hallo Lampe/, 'the guide handed over is in the ZIP');
  return { lines, docs };
}

const SHARES = 6;
if (!isMainThread) {
  parentPort!.postMessage(await spoken(workerData));
  process.exit();
}
const said = await Promise.all(Array.from({ length: SHARES }, (_, i) => new Promise<Awaited<ReturnType<typeof spoken>>>((ok, no) => new Worker(new URL(import.meta.url), { workerData: i }).on('message', ok).on('error', no))));
const [lines, docs] = (['lines', 'docs'] as const).map((k) => new Set(said.flatMap((s) => [...s[k]])));
for (const s of spelt) lines.add(s);
if (process.env.LIST) { const open = new Set<string>(); for (const s of lines) say({}, 'de', s, (m) => open.add(m)); for (const d of docs) sayFile({}, 'de', d, (m) => open.add(m)); console.log(JSON.stringify({ page: [...keys], engine: [...open] })); }

const gaps = (s: string) => [...new Set(s.match(/\{\d\}/g))].sort().join();
for (const f of fs.readdirSync(new URL('lib/i18n/', src))) {
  const lang = f.slice(0, 2), texts: Texts = JSON.parse(fs.readFileSync(new URL(`lib/i18n/${f}`, src), 'utf8'));
  test(`every text in ${lang}`, () => {
    const missing = new Set([...keys].filter((k) => !(k in texts)));
    for (const s of lines) say(texts, lang, s, (m) => missing.add(m));
    for (const d of docs) sayFile(texts, lang, d, (m) => missing.add(m));
    assert.deepEqual([...missing], []);
  });
  test(`${lang} keeps every number and counts as it should`, () => {
    const forms = new Intl.PluralRules(lang).resolvedOptions().pluralCategories;
    for (const [key, v] of Object.entries(texts)) {
      for (const s of typeof v === 'string' ? [v] : Object.values(v)) { assert.equal(gaps(s), gaps(key), key); assert.ok(s.trim(), key); }
      if (typeof v !== 'string') assert.ok(Object.keys(v).every((c) => forms.includes(c as any)) && v.other, `${key}: ${Object.keys(v)}`);
    }
  });
}

test('sentences, names in lists and numbers are found', () => {
  const de = { 'Push button for a {0} mm hole': 'Taster für ein {0}-mm-Loch', 'It stays on.': 'Er bleibt an.', Shade: 'Schirm', 'Fit it': 'Einbauen' };
  assert.equal(say(de, 'de', 'It stays on. Push button for a 5.2 mm hole.'), 'Er bleibt an. Taster für ein 5.2-mm-Loch.');
  assert.equal(sayFile(de, 'de', '## Shade\n| Shade | 1.0 x 2.0 |\n- 2 x Push button for a 19 x 13 mm hole. It stays on.\n1. **Fit it.** It stays on.'), '## Schirm\n| Schirm | 1.0 x 2.0 |\n- 2 x Taster für ein 19 x 13-mm-Loch. Er bleibt an.\n1. **Einbauen.** Er bleibt an.');
  assert.equal(say(de, 'en', 'It stays on.'), 'It stays on.');
});

test('no English text in the page goes past the translations', () => {
  const plain = /^(Shadowgrove|Impressum &amp; Datenschutz|Impressum|LED|3MF|STL|AAA?|A?A?A? ?1\.5 V|[23] × AAA?|Ag|USB-C|6R8|mm|cm|g|[^A-Za-z]*)$/, left: string[] = [];
  for (const f of files.filter((f) => f.endsWith('.svelte') && !f.includes('Imprint'))) {
    const page = fs.readFileSync(new URL(f, src), 'utf8').replace(/<(script|style)[^]*?<\/\1>|<!--[^]*?-->/g, '');
    for (const m of page.matchAll(/\s(?:label|hint|title|aria-label|alt)="([^"{]*)"|\blabel: '([^']*)'/g)) left.push(m[1] ?? m[2]);
    // What is left between the tags once everything in braces is gone.
    let bare = page;
    for (let was = ''; was !== bare; ) [was, bare] = [bare, bare.replace(/\{[^{}]*\}/g, '')];
    for (const m of bare.replace(/=>/g, '').matchAll(/>([^<>]+)</g)) left.push(...m[1].split('\n'));
  }
  assert.deepEqual(left.map((s) => s.trim()).filter((s) => !plain.test(s)), []);
});
