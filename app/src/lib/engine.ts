import EngineWorker from './engine.worker?worker&inline';
import type { Built, Ink, Pattern, Spec } from './types';

const worker = new EngineWorker();
const waiting = new Map<number, { ok: (v: any) => void; no: (e: Error) => void }>();
let next = 0;

worker.onmessage = (e: MessageEvent) => {
  const w = waiting.get(e.data.id);
  waiting.delete(e.data.id);
  if (e.data.error) w?.no(Object.assign(new Error(e.data.error), { crashed: e.data.crashed }));
  else w?.ok(e.data.result);
};

function ask<T>(message: object): Promise<T> {
  const id = next++;
  return new Promise((ok, no) => {
    waiting.set(id, { ok, no });
    worker.postMessage({ id, ...message });
  });
}

export const engine = {
  picture: (ink: Ink) => ask<null>({ do: 'picture', ink }),
  pattern: (pattern: Pattern) => ask<Ink>({ do: 'pattern', pattern }),
  thumb: (pattern: Pattern) => ask<Ink>({ do: 'thumb', pattern }),
  build: (what: 'shade' | 'base' | 'test', spec: Spec) => ask<Built>({ do: 'build', what, spec }),
  file: (name: string) => ask<{ name: string; note: string | null; bytes: Uint8Array<ArrayBuffer> }>({ do: 'file', name }),
};
