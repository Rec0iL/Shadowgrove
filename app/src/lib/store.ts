/** What is too large for localStorage: saved lamps, the photo of the wall. Stays in this browser. */
const db = () =>
  new Promise<IDBDatabase>((ok, no) => {
    const r = indexedDB.open('shadowgrove', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('kept');
    r.onsuccess = () => ok(r.result);
    r.onerror = () => no(r.error);
  });
let opened: Promise<IDBDatabase> | undefined;

async function run<T>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  opened ??= db();
  opened.catch(() => (opened = undefined));
  const t = (await opened).transaction('kept', mode);
  const r = f(t.objectStore('kept'));
  // Written for good only when the whole transaction is through.
  await new Promise<void>((ok, no) => {
    t.oncomplete = () => ok();
    t.onabort = t.onerror = () => no(t.error ?? r.error);
  });
  return r.result;
}

export const store = {
  get: <T>(key: string) => run<T | undefined>('readonly', (s) => s.get(key)),
  set: (key: string, value: unknown) => run('readwrite', (s) => s.put(value, key)),
  drop: (key: string) => run('readwrite', (s) => s.delete(key)),
  all: <T>(prefix: string) => run<T[]>('readonly', (s) => s.getAll(IDBKeyRange.bound(prefix, `${prefix}\uffff`))),
};

/** A saved lamp, under `lamp:` and its id. */
export interface Kept {
  id: string;
  name: string;
  when: number;
  /** A small picture of it. */
  face: Blob | null;
  /** The project file's text. */
  text: string;
}

/** The photo of the user's own wall, under `wall`. Points as shares of its width and height. */
export interface Wall {
  photo: Blob;
  /** Two ends of something of a known length, in mm. */
  from: [number, number];
  to: [number, number];
  length: number;
  /** Where the lamp hangs. */
  lamp: [number, number];
}
