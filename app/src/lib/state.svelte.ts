import { engine } from './engine';
import { sayFile, t } from './i18n.svelte';
import { inkFrom } from './picture';
import { DEFAULTS, PATTERNS, type Built, type Ink, type Mode, type PatternKind, type Source, type Spec } from './types';

const KEY = 'shadowgrove';
const RINGS: PatternKind[] = ['skyline', 'forest', 'mountains'];
export const isRing = (k: PatternKind) => RINGS.includes(k);

interface Project {
  app: 'shadowgrove';
  version: 1;
  spec: Spec;
  source: Source;
}

const plain = <T>(v: T): T => $state.snapshot(v) as T;

/** Keeps what fits the spec's shape and drops the rest. */
function merge<T extends object>(base: T, from: unknown): T {
  const out = structuredClone(base) as Record<string, unknown>;
  if (from && typeof from === 'object')
    for (const [k, v] of Object.entries(from)) {
      const now = out[k];
      if (now === undefined || v === null || typeof v !== typeof now || Array.isArray(v) !== Array.isArray(now)) continue;
      if (Array.isArray(now)) out[k] = v.length === now.length && v.every((x: unknown) => typeof x === 'number') ? v : now;
      else out[k] = typeof now === 'object' ? merge(now as object, v) : v;
    }
  return out as T;
}

function readProject(text: string): Project {
  let p;
  try {
    p = JSON.parse(text);
  } catch {
    throw new Error('This project file is damaged and cannot be read.');
  }
  if (p?.app !== 'shadowgrove') throw new Error('This is not a Shadowgrove project.');
  const s = p.source;
  const image = s?.type === 'image' && typeof s.url === 'string' && s.url.startsWith('data:image/');
  const pattern = s?.type === 'pattern' && PATTERNS.includes(s.kind) && Number.isInteger(s.seed) && s.seed >= 0 && typeof s.detail === 'number';
  if (!image && !pattern) throw new Error('The project has no picture this version can read.');
  return { app: 'shadowgrove', version: 1, spec: merge(DEFAULTS, p.spec), source: s };
}

/** What each kind of lamp starts with. */
const START: Record<Mode, (s: Spec) => void> = {
  wall: (s) => {
    s.led_height = 100;
    s.placement = { ...s.placement, x: 0, y: 0, width: 640, ring_height: 230 };
  },
  corner: (s) => {
    s.led_height = 180;
    s.placement = { ...s.placement, x: 0, y: 0, width: 390, ring_height: 85 };
  },
  ceiling: (s) => {
    s.led_height = 50;
    s.placement = { ...s.placement, x: 0, y: 0, width: 2300, ring_height: 900 };
  },
};

class Studio {
  spec = $state<Spec>(structuredClone(DEFAULTS));
  source = $state<Source>({ type: 'pattern', kind: 'tree', seed: 1, detail: 0.4 });
  ink = $state.raw<Ink | null>(null);
  shade = $state.raw<Built | null>(null);
  base = $state.raw<Built | null>(null);
  /** The parts are not yet those of what is set. */
  stale = $state(true);
  busy = $state(false);
  /** In English, for `t`. */
  error = $state('');
  message = $state('');
  past = $state.raw<string[]>([]);
  future = $state.raw<string[]>([]);

  onbuilt = (_kind: 'base' | 'shade', _built: Built) => {};
  /** What is set has changed: to be shown at once, the parts follow. */
  onaim = (_spec: Spec, _ink: Ink) => {};

  private running = false;
  /** Counts what is asked for; what was built for an older one is not shown. */
  private wish = 0;
  private asked = 0;
  private made = 0;
  private baseKey = '';
  private settle = 0;
  private note = 0;
  private toast = 0;
  private now = '';
  private pictureNo = 0;
  private pictures: Promise<void> = Promise.resolve();

  /** Whether a dragged picture snaps: a habit of the user, not part of the project. */
  snap = $state(localStorage.getItem('shadowgrove-snap') !== 'off');

  setSnap(on: boolean) {
    this.snap = on;
    localStorage.setItem('shadowgrove-snap', on ? 'on' : 'off');
  }

  async start() {
    try {
      const saved = localStorage.getItem(KEY);
      if (saved) {
        const p = readProject(saved);
        this.spec = p.spec;
        this.source = p.source;
      }
    } catch {
      // An older or damaged save: start fresh.
    }
    this.now = this.text();
    await this.loadPicture();
    this.request();
  }

  // ---- changes

  /** Call after changing the spec. `live`: the change goes on (a slider being dragged). */
  changed(live = false) {
    this.aim();
    clearTimeout(this.settle);
    this.settle = window.setTimeout(() => this.request(), live ? 120 : 0);
    this.remember();
  }

  private aim() {
    this.wish++;
    this.stale = true;
    if (this.ink) this.onaim(plain(this.spec), this.ink);
  }

  async setSource(source: Source) {
    const ring = source.type === 'pattern' && isRing(source.kind);
    const was = this.source.type === 'pattern' && isRing(this.source.kind);
    const at = this.spec.placement;
    const kept = { source: plain(this.source), placement: plain(at) };
    // What was set for a picture of the user's: a pattern shows no sliders for the last two.
    if (source.type === 'pattern' && this.source.type === 'image') [at.invert, at.threshold, at.smooth] = [false, 0.5, 0];
    this.source = source;
    if (ring !== was || source.type === 'image') at.layout = ring ? 'ring' : 'flat';
    if (await this.loadPicture()) this.changed();
    else {
      this.source = kept.source;
      this.spec.placement = kept.placement;
    }
  }

  setMode(mode: Mode) {
    if (mode === this.spec.mode) return;
    this.spec.mode = mode;
    START[mode](this.spec);
    this.changed();
  }

  async open(file: File) {
    try {
      if (file.size > 25e6) throw new Error('This file is larger than 25 MB. Try a smaller one.');
      if (/\.json$/i.test(file.name)) {
        const p = readProject(await file.text());
        this.spec = p.spec;
        this.source = p.source;
        await this.loadPicture();
        this.changed();
        this.say(t('Opened {0}', file.name));
        return;
      }
      if (!file.type.startsWith('image/')) throw new Error('Choose an SVG, PNG, JPG or WebP picture, or a saved project.');
      const url = await new Promise<string>((ok, no) => {
        const r = new FileReader();
        r.onload = () => ok(r.result as string);
        r.onerror = () => no(new Error('The file could not be read.'));
        r.readAsDataURL(file);
      });
      await this.setSource({ type: 'image', name: file.name, url });
    } catch (e) {
      this.fail(e);
    }
  }

  /** Makes the current source the engine's picture. False when it cannot be used. */
  private loadPicture(): Promise<boolean> {
    const no = ++this.pictureNo;
    const source = plain(this.source);
    const load = this.pictures.then(async () => {
      if (no !== this.pictureNo) return true;
      try {
        if (source.type === 'pattern') {
          const { kind, seed, detail } = source;
          this.ink = await engine.pattern({ kind, seed, detail });
        } else {
          const ink = await inkFrom(source.url, source.as_drawn);
          await engine.picture(ink);
          this.ink = ink;
        }
        return true;
      } catch (e) {
        this.fail(e instanceof DOMException ? new Error('This picture could not be read. Is the file damaged?') : e);
        return false;
      }
    });
    this.pictures = load.then(() => {});
    return load;
  }

  // ---- building

  private request() {
    this.aim();
    this.asked = this.wish;
    if (!this.running) void this.run();
  }

  private async run() {
    this.running = true;
    while (this.made < this.asked) {
      const wish = this.wish;
      this.busy = true;
      try {
        await this.pictures;
        const spec = plain(this.spec);
        const key = JSON.stringify([
          spec.mode, spec.sides, spec.half, spec.led_height, spec.disc_height, spec.power, spec.switch_kind, spec.switch_hole, spec.switch_head, spec.slot_width, spec.slot_height, spec.slot_rim,
          spec.magnets, spec.magnet_d, spec.magnet_h, spec.clearance, spec.led_kind, spec.led_d, spec.bed, spec.frame_tabs && [spec.tab_height, spec.tab_width, spec.tab_thickness],
          spec.clear_tube && [spec.tube_outer, spec.tube_inner, spec.tube_length],
          // Only a cover with a picture on it has to follow the picture.
          spec.cover_picture !== 'none' && [spec.cover_picture, this.pictureNo, spec.placement, spec.min_width, spec.cell],
        ]);
        if (key !== this.baseKey) {
          this.base = await engine.build('base', spec);
          this.baseKey = key;
          this.onbuilt('base', this.base);
        }
        const built = await engine.build('shade', spec);
        this.made = wish;
        if (wish !== this.wish) continue;
        this.shade = built;
        this.stale = false;
        this.error = '';
        this.onbuilt('shade', built);
      } catch (e) {
        this.made = wish;
        this.baseKey = '';
        if ((e as { crashed?: boolean }).crashed) await this.loadPicture();
        this.error = 'The shade could not be worked out with these settings. Undo the last change and try again.';
        console.error(e);
      }
    }
    this.busy = false;
    this.running = false;
  }

  // ---- undo and saving

  private text() {
    return JSON.stringify({ app: 'shadowgrove', version: 1, spec: this.spec, source: this.source } satisfies Project);
  }

  private remember() {
    clearTimeout(this.note);
    this.note = window.setTimeout(() => {
      const text = this.text();
      if (text === this.now) return;
      this.past = [...this.past.slice(-60), this.now];
      this.future = [];
      this.now = text;
      this.save();
    }, 420);
  }

  private save() {
    try {
      localStorage.setItem(KEY, this.now);
    } catch {
      // Too large a picture for the browser's storage: the project file still works.
    }
  }

  private async step(from: 'past' | 'future') {
    clearTimeout(this.note);
    const other = from === 'past' ? 'future' : 'past';
    // A change made just now has not been noted yet.
    const text = this.text();
    if (text !== this.now) {
      if (from === 'future') return;
      this.past = [...this.past, this.now];
      this.now = text;
    }
    const to = this[from].at(-1);
    if (!to) return;
    this[from] = this[from].slice(0, -1);
    this[other] = [...this[other], this.now];
    const picture = JSON.stringify(this.source);
    const p = JSON.parse(to) as Project;
    this.now = to;
    this.spec = p.spec;
    this.source = p.source;
    if (JSON.stringify(p.source) !== picture) await this.loadPicture();
    this.request();
    this.save();
  }

  undo = () => this.step('past');
  redo = () => this.step('future');

  reset() {
    this.spec = structuredClone(DEFAULTS);
    void this.setSource({ type: 'pattern', kind: 'tree', seed: 1, detail: 0.4 });
  }

  // ---- files

  private put(name: string, body: BlobPart, type = 'application/octet-stream') {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([body], { type }));
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
  }

  saveProject() {
    this.put('lamp.shadowgrove.json', this.text(), 'application/json');
  }

  savePicture(blob: Blob | null) {
    if (blob) this.put('shadowgrove-preview.png', blob, 'image/png');
  }

  /** Waits until what is on screen is final, then hands over the file. */
  async download(name: string) {
    try {
      clearTimeout(this.settle);
      if (name === 'test') await engine.build('test', plain(this.spec));
      else {
        if (this.stale) this.request();
        while (this.running) await new Promise((ok) => setTimeout(ok, 40));
        if (this.error) return;
      }
      // The engine writes English: the building steps go back in, in the user's language.
      const guide = name === 'bundle' ? `\n${sayFile(new TextDecoder().decode((await engine.file('guide')).bytes))}` : '';
      const f = await engine.file(name + guide);
      this.put(f.name, f.bytes);
      if (f.note) this.put('shadowgrove-test-print.md', sayFile(f.note), 'text/markdown');
      this.say(t('Saved {0}', f.name));
    } catch (e) {
      this.fail(e);
    }
  }

  say(text: string) {
    this.message = text;
    clearTimeout(this.toast);
    this.toast = window.setTimeout(() => (this.message = ''), 3200);
  }

  private fail(e: unknown) {
    this.say(t(e instanceof Error ? e.message : String(e)));
  }
}

export const studio = new Studio();
