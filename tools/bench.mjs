// Times the browser's engine as it is built now, on every kind of lamp.
//   node tools/bench.mjs [engine.wasm] [project.spec.json project.ink]
import { readFileSync } from 'node:fs';

const [wasm = 'app/src/lib/engine.wasm', own, ink] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(readFileSync(wasm), {});
const x = instance.exports;
const give = (b) => {
  const p = x.reserve(b.length) >>> 0;
  new Uint8Array(x.memory.buffer, p, b.length).set(b);
  return [p, b.length];
};
const text = (o) => give(new TextEncoder().encode(JSON.stringify(o)));
const read = (a) => {
  const [p, n] = [Number((a >> 32n) & 0xffffffffn), Number(a & 0xffffffffn)];
  const all = new Uint8Array(x.memory.buffer, p, n).slice();
  x.release(p, n);
  const m = new DataView(all.buffer).getUint32(0, true);
  const head = JSON.parse(new TextDecoder().decode(all.subarray(4, 4 + m)));
  if (head.error) throw new Error(head.error);
  return { head, size: n };
};
const time = (f, n = 5) => {
  const t = Array.from({ length: n }, () => {
    const s = performance.now();
    f();
    return performance.now() - s;
  }).sort((a, b) => a - b);
  return t[n >> 1];
};
const src = readFileSync(new URL('../app/src/lib/types.ts', import.meta.url), 'utf8');
const DEFAULTS = Function(`return ${src.match(/DEFAULTS: Spec = (\{[\s\S]*?\n\});/)[1]}`)();

function row(name, spec) {
  const at = (cell) => {
    const s = { ...spec, cell };
    let out;
    const ms = time(() => (out = read(x.build(0, ...text(s)))));
    return `${ms.toFixed(1).padStart(8)} ms ${String(out.head.parts.reduce((a, p) => a + p.triangles, 0)).padStart(8)} tri`;
  };
  const base = time(() => read(x.build(1, ...text(spec))), 3);
  console.log(name.padEnd(28), 'fine', at(spec.cell), '  draft', at(0.5), `  base ${base.toFixed(1).padStart(6)} ms`);
}

if (own) {
  const b = readFileSync(ink);
  const [w, h] = [b.readUInt32LE(0), b.readUInt32LE(4)];
  const load = () => read(x.set_picture(give(b.subarray(8))[0], w, h, 0));
  console.log(`own picture ${w} x ${h}: handed over in ${time(load).toFixed(1)} ms`);
  row('own project', { ...DEFAULTS, ...JSON.parse(readFileSync(own)) });
}
read(x.draw_pattern(...text({ kind: 'tree', seed: 1, detail: 0.4 })));
const with_ = (o, p = {}) => ({ ...DEFAULTS, ...o, placement: { ...DEFAULTS.placement, ...p } });
row('wall, 4 sides', with_({}));
row('wall, round', with_({ sides: 0 }));
row('wall, 6 sides, blackout', with_({ sides: 6, blackout: true }));
row('wall, round, surround', with_({ sides: 0 }, { surround: true }));
row('wall, 4 sides, hidden', with_({ hidden: 0.7, one_piece: true }));
row('corner', with_({ mode: 'corner', led_height: 140 }, { width: 760 }));
row('ceiling, round', with_({ mode: 'ceiling', sides: 0, led_height: 50 }, { width: 2300 }));
