import wasmUrl from './engine.wasm?url&inline';
import type { Part, PartHead } from './types';

interface Exports {
  memory: WebAssembly.Memory;
  reserve(len: number): number;
  release(ptr: number, len: number): void;
  set_picture(ptr: number, w: number, h: number): bigint;
  draw_pattern(ptr: number, len: number): bigint;
  build(what: number, ptr: number, len: number): bigint;
  file(ptr: number, len: number): bigint;
}

const module = fetch(wasmUrl)
  .then((r) => r.arrayBuffer())
  .then((b) => WebAssembly.compile(b));
const start = async () => (await WebAssembly.instantiate(await module)).exports as unknown as Exports;
let main = start();
/** Draws previews without touching the picture in use. */
let side: Promise<Exports> | undefined;

function give(x: Exports, bytes: Uint8Array): [number, number] {
  const ptr = x.reserve(bytes.length) >>> 0;
  new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
  return [ptr, bytes.length];
}

const text = (x: Exports, s: string) => give(x, new TextEncoder().encode(s));

function read(x: Exports, answer: bigint): { head: any; body: Uint8Array } {
  const ptr = Number((answer >> 32n) & 0xffffffffn);
  const len = Number(answer & 0xffffffffn);
  // A copy: the module's memory may move with the next call.
  const all = new Uint8Array(x.memory.buffer, ptr, len).slice();
  x.release(ptr, len);
  const n = new DataView(all.buffer).getUint32(0, true);
  const head = JSON.parse(new TextDecoder().decode(all.subarray(4, 4 + n)));
  if (head.error) throw new Error(head.error);
  return { head, body: all.slice(4 + n) };
}

function parts(heads: PartHead[], body: Uint8Array): Part[] {
  let at = 0;
  return heads.map((h) => {
    const positions = new Float32Array(body.buffer, at, h.points * 3);
    at += h.points * 12;
    const indices = new Uint32Array(body.buffer, at, h.triangles * 3);
    at += h.triangles * 12;
    return { ...h, positions, indices };
  });
}

const WHAT = { shade: 0, base: 1, test: 2 } as const;

async function run(m: any): Promise<{ result: unknown; hand?: Transferable[] }> {
  if (m.do === 'thumb') {
    side ??= start();
    const x = await side;
    const { head, body } = read(x, x.draw_pattern(...text(x, JSON.stringify(m.pattern))));
    return { result: { w: head.w, h: head.h, round: head.round, data: body }, hand: [body.buffer] };
  }
  const x = await main;
  switch (m.do) {
    case 'picture': {
      const [ptr] = give(x, m.ink.data);
      read(x, x.set_picture(ptr, m.ink.w, m.ink.h));
      return { result: null };
    }
    case 'pattern': {
      const { head, body } = read(x, x.draw_pattern(...text(x, JSON.stringify(m.pattern))));
      return { result: { w: head.w, h: head.h, round: head.round, data: body }, hand: [body.buffer] };
    }
    case 'build': {
      const { head, body } = read(x, x.build(WHAT[m.what as keyof typeof WHAT], ...text(x, JSON.stringify(m.spec))));
      return { result: { ...head, parts: parts(head.parts, body) }, hand: [body.buffer] };
    }
    case 'file': {
      const { head, body } = read(x, x.file(...text(x, m.name)));
      return { result: { ...head, bytes: body }, hand: [body.buffer] };
    }
  }
  throw new Error(`unknown request ${m.do}`);
}

// One after the other: a build must see the picture sent before it.
let queue = Promise.resolve();
self.onmessage = (e: MessageEvent) => {
  queue = queue.then(async () => {
    const { id, ...m } = e.data;
    try {
      const { result, hand } = await run(m);
      postMessage({ id, result }, { transfer: hand ?? [] });
    } catch (err) {
      // After a crash inside the module its state cannot be trusted.
      if (err instanceof WebAssembly.RuntimeError) {
        main = start();
        side = undefined;
      }
      postMessage({ id, error: err instanceof Error ? err.message : String(err), crashed: err instanceof WebAssembly.RuntimeError });
    }
  });
};
