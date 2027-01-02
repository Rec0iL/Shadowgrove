import { engine } from './engine';
import { sayFile, t } from './i18n.svelte';
import { leastOf, outlines, sizes } from './live';
import { compose, familyOf, inkFrom, inkFromText, shrunk, spread } from './picture';
import { MOST_PICTURES, readProject, type Layer, type Project } from './project';
import { store, type Kept } from './store';
import { DEFAULTS, type Built, type Ink, type Mode, type OwnFont, type PatternKind, type Placement, type Source, type Spec } from './types';

const KEY = 'shadowgrove';
const RINGS: PatternKind[] = ['skyline', 'forest', 'mountains'];
export const isRing = (k: PatternKind) => RINGS.includes(k);

/** Longest side of several pictures as one: while something is dragged, and for the parts. */
const [QUICK, FINE] = [700, 1800];

const plain = <T>(v: T): T => $state.snapshot(v) as T;

const same = (a: Source, b: Source) => JSON.stringify(a) === JSON.stringify(b);
const unreadable = (e: unknown) => (e instanceof DOMException ? new Error('This picture could not be read. Is the file damaged?') : e);

const dataUrl = (file: Blob) =>
  new Promise<string>((ok, no) => {
    const r = new FileReader();
    r.onload = () => ok(r.result as string);
    r.onerror = () => no(new Error('The file could not be read.'));
    r.readAsDataURL(file);
  });

/** A state to come back to, and the saved lamp it belongs to. */
interface Step {
  text: string;
  lamp: string;
}
/** A picture that may still be on its way. */
type Shown = Layer & { ink: Ink | null };
/** Whatever lies lowest says what happens around the pictures: it takes that over from the one before. */
const lowest = (l: Shown, was: Shown): Shown => ({ ...l, placement: { ...plain(l.placement), surround: was.placement.surround } });

const PLACES: Record<Mode, (s: Spec) => void> = {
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

/** What each kind of lamp starts with. A lamp with four sides stands on a corner in a corner, and flat elsewhere. */
const start = (mode: Mode, s: Spec) => {
  s.mode = mode;
  s.pointed = mode === 'corner' && s.sides === 4;
  PLACES[mode](s);
};

const isProject = (f: File) => /\.json$/i.test(f.name);
/** The sides of the lamp where added pictures go, one after the other. */
const SPOTS = [[0, 1], [0, -1], [1, 0], [-1, 0], [1, 1], [-1, 1], [1, -1], [-1, -1]];

class Studio {
  spec = $state<Spec>(structuredClone(DEFAULTS));
  source = $state<Source>({ type: 'pattern', kind: 'tree', seed: 1, detail: 0.4 });
  ink = $state.raw<Ink | null>(null);
  others = $state.raw<(Layer & { ink: Ink })[]>([]);
  below = $state(0);
  shade = $state.raw<Built | null>(null);
  base = $state.raw<Built | null>(null);
  /** The parts are not yet those of what is set. */
  stale = $state(true);
  busy = $state(false);
  /** In English, for `t`. */
  error = $state('');
  message = $state('');
  past = $state.raw<Step[]>([]);
  future = $state.raw<Step[]>([]);

  onbuilt = (_kind: 'base' | 'shade', _built: Built) => {};
  /** What is set has changed: to be shown at once, the parts follow. */
  onaim = (_spec: Spec, _ink: Ink) => {};
  /** Much of the picture is about to change at once. */
  onleap = () => {};

  private running = false;
  /** Counts what is asked for; what was built for an older one is not shown. */
  private wish = 0;
  private asked = 0;
  private made = 0;
  private baseKey = '';
  private settle = 0;
  private note = 0;
  private toast = 0;
  private now: Step = { text: '', lamp: '' };
  private pictures: Promise<void> = Promise.resolve();
  private steps: Promise<void> = Promise.resolve();
  /** What the engine has as its picture, and how many it has had. */
  private sent: Ink | null = null;
  private sentNo = 0;
  private drawn = new Map<string, Ink>();
  private composed = { as: '', most: 0, inks: [] as Ink[], is: null as ReturnType<typeof compose> | null };

  /** Whether a dragged picture snaps: a habit of the user, not part of the project. */
  snap = $state(localStorage.getItem('shadowgrove-snap') !== 'off');
  /** Whether light and dark are swapped and the surroundings darkened in one go. */
  linked = $state(localStorage.getItem('shadowgrove-linked') !== 'off');

  setSnap(on: boolean) {
    this.snap = on;
    localStorage.setItem('shadowgrove-snap', on ? 'on' : 'off');
  }

  setLinked(on: boolean) {
    this.linked = on;
    localStorage.setItem('shadowgrove-linked', on ? 'on' : 'off');
  }

  // ---- several pictures

  /** All of them, the lowest first. */
  layers = $derived.by(() => {
    const here = { source: this.source, placement: this.spec.placement, ink: this.ink };
    return [...this.others.slice(0, this.below), here, ...this.others.slice(this.below)];
  });
  /** What the lamp is built from: several pictures become one. */
  flat = $derived(this.others.length > 0 || this.spec.placement.layout === 'flat');

  private whole(most: number): [Spec, Ink] | null {
    const spec = plain(this.spec);
    if (!this.ink) return null;
    if (!this.others.length) return [spec, this.ink];
    const layers = this.layers.map((l) => ({ ink: l.ink!, placement: plain(l.placement) }));
    const ground = { ...spec, placement: layers[0].placement };
    const z = sizes(ground, leastOf(this.base, ground));
    const reach = Math.max(...outlines(ground, z).reach.map(([x, y]) => Math.hypot(x, y)));
    const g = { inner: z.ground, middle: z.far, ceiling: spec.mode === 'ceiling', reach };
    const as = JSON.stringify([layers.map((l) => l.placement), g]);
    const c = this.composed;
    if (!c.is || c.as !== as || c.most !== most || c.inks.length !== layers.length || c.inks.some((k, i) => k !== layers[i].ink))
      this.composed = { as, most, inks: layers.map((l) => l.ink), is: compose(layers, g, most) };
    const { ink, placement } = this.composed.is!;
    return [{ ...spec, placement }, ink];
  }

  /** Lays the pictures out anew; `at` is the one to work on. */
  private lay(layers: Shown[], at: number) {
    const { source, placement, ink } = layers[at];
    this.others = layers.filter((_, i) => i !== at).map((l) => ({ source: plain(l.source), placement: plain(l.placement), ink: l.ink! }));
    this.below = at;
    this.source = plain(source);
    this.spec.placement = plain(placement);
    this.ink = ink;
  }

  /** Works on another picture from here on. Changes nothing of the lamp, so it is no step to undo. */
  pick(at: number) {
    if (at === this.below || !this.layers[at] || !this.ink) return;
    const noted = this.text() === this.now.text;
    this.lay(this.layers, at);
    if (!noted) return;
    this.now = { ...this.now, text: this.text() };
    void this.save();
  }

  /** One more picture, on top of the others. */
  async add(source: Source) {
    try {
      if (this.others.length + 1 >= MOST_PICTURES) throw new Error('That is as many pictures as one lamp can take.');
      const ink = await this.inkOf(source);
      if (!this.ink) return false;
      const spec = plain(this.spec);
      const z = sizes(spec, leastOf(this.base, spec));
      // Above the lamp, where it can be seen and reached, or on the next side of it that is free.
      const width = Math.round(Math.min(z.ground * 2.2, (z.ground * 1.4 * ink.w) / ink.h));
      const height = (width * ink.h) / ink.w;
      const round = SPOTS.map(([x, y]) => ({ x: Math.round(x * (z.ground * 1.15 + width / 2)), y: Math.round(y * (z.ground * 1.15 + height / 2)) }));
      const spots = spec.mode === 'ceiling' ? [{ x: 0, y: 0 }, ...round] : round;
      const free = spots.find(({ x, y }) => !this.layers.some(({ placement: p }) => Math.abs(p.x - x) < width / 2 && Math.abs(p.y - y) < height / 2));
      const placement = { ...DEFAULTS.placement, width, ...(free ?? spots[0]) };
      const layers = [...this.layers, { source, placement, ink }];
      this.lay(layers, layers.length - 1);
      this.changed();
      return true;
    } catch (e) {
      this.fail(unreadable(e));
      return false;
    }
  }

  remove(at: number) {
    if (!this.others.length) return;
    const layers = this.layers.filter((_, i) => i !== at);
    if (at === 0) layers[0] = lowest(layers[0], this.layers[0]);
    this.lay(layers, Math.min(at === this.below ? at : this.below - (at < this.below ? 1 : 0), layers.length - 1));
    this.changed();
  }

  /** Darkens around the pictures or no longer: the lowest one says so for all. */
  darken() {
    const [low, ...rest] = this.layers;
    this.lay([{ ...low, placement: { ...plain(low.placement), surround: !low.placement.surround } }, ...rest], this.below);
    this.changed();
  }

  /** Puts a picture elsewhere in the pile. */
  move(from: number, to: number) {
    if (from === to || !this.layers[from] || !this.layers[to]) return;
    const order = this.layers.map((_, i) => i);
    order.splice(to, 0, ...order.splice(from, 1));
    const layers = order.map((i) => this.layers[i]);
    const low = order.indexOf(0);
    if (low) {
      layers[low] = { ...layers[low], placement: { ...plain(layers[low].placement), surround: false } };
      layers[0] = lowest(layers[0], this.layers[0]);
    }
    this.lay(layers, order.indexOf(this.below));
    this.changed();
  }

  /** The user's own fonts used since the page was opened. */
  fonts = $state.raw<(OwnFont & { family: string })[]>([]);

  private async ready(font: OwnFont) {
    const family = await familyOf(font);
    if (!this.fonts.some((f) => f.family === family)) this.fonts = [...this.fonts, { ...plain(font), family }];
    return family;
  }

  /** Writes the text in a font of the user's. */
  async useFont(file: Blob, name: string) {
    try {
      // shortcut: every step to undo holds the font, keep fonts apart from the project if larger ones are needed.
      if (file.size > 4e6) throw new Error('This font is larger than 4 MB. Try a smaller one.');
      const own = { name, url: await dataUrl(new Blob([file], { type: 'font/ttf' })) };
      await this.ready(own);
      if (this.source.type === 'text') await this.setSource({ ...plain(this.source), own } as Source);
    } catch (e) {
      this.fail(e);
    }
  }

  /** The picture of a source. The last ones are kept: undoing and switching take no time then. */
  private async inkOf(source: Source): Promise<Ink> {
    const key = JSON.stringify(source);
    let ink = this.drawn.get(key);
    if (!ink) {
      if (source.type === 'pattern') ink = await engine.pattern({ kind: source.kind, seed: source.seed, detail: source.detail });
      else if (source.type === 'text') ink = await inkFromText(source.text, source.font, source.own && (await this.ready(source.own)));
      else ink = await inkFrom(source.url, source.as_drawn);
    }
    this.drawn.delete(key);
    this.drawn.set(key, ink);
    while (this.drawn.size > 2 * MOST_PICTURES) this.drawn.delete(this.drawn.keys().next().value!);
    return ink;
  }

  /** All of a project at once, or nothing of it if one of its pictures cannot be read. */
  private async take(p: Project) {
    const ink = await this.inkOf(p.source);
    const others = await Promise.all((p.others ?? []).map(async (l) => ({ ...l, ink: await this.inkOf(l.source) })));
    this.spec = p.spec;
    this.source = p.source;
    this.ink = ink;
    this.others = others;
    this.below = p.below ?? 0;
  }

  /** The saved lamp that is being worked on, by its id. */
  lamp = $state(localStorage.getItem('shadowgrove-lamp') ?? '');

  setLamp(id: string) {
    this.lamp = id;
    // Otherwise it goes along with the change that is about to be noted.
    if (this.text() !== this.now.text) return;
    this.now = { ...this.now, lamp: id };
    void this.save();
  }

  async start() {
    try {
      const saved = localStorage.getItem(KEY) ?? (await store.get<string>('now').catch(() => undefined));
      if (saved) await this.take(readProject(saved));
    } catch {
      // An older or damaged save: start fresh.
    }
    this.now = { text: this.text(), lamp: this.lamp };
    if (!this.ink) await this.loadPicture();
    this.request();
  }

  // ---- changes

  /** Call after changing the spec. `live`: the change goes on (a slider being dragged). */
  changed(live = false) {
    if (!live) this.onleap();
    this.aim(live ? QUICK : FINE);
    clearTimeout(this.settle);
    this.settle = window.setTimeout(() => this.request(), live ? 120 : 0);
    this.remember();
  }

  private aim(most: number) {
    this.wish++;
    this.stale = true;
    const whole = this.whole(most);
    if (whole) this.onaim(...whole);
  }

  /** Says whether the picture could be read. */
  async setSource(source: Source) {
    const ring = source.type === 'pattern' && isRing(source.kind);
    const was = this.source.type === 'pattern' && isRing(this.source.kind);
    const at = this.spec.placement;
    const kept = { source: plain(this.source), placement: plain(at) };
    // What was set for a picture of the user's: the others show no sliders for the last two.
    if (source.type !== 'image' && this.source.type === 'image') [at.invert, at.threshold, at.smooth] = [false, 0.5, 0];
    const typing = source.type === 'text' && this.source.type === 'text';
    this.source = source;
    if (!typing && (ring !== was || source.type !== 'pattern')) at.layout = ring ? 'ring' : 'flat';
    if (await this.loadPicture()) {
      this.changed(typing);
      return true;
    }
    this.each(source, (l) => ({ ...l, ...kept }));
    await this.loadPicture();
    return false;
  }

  setMode(mode: Mode) {
    if (mode === this.spec.mode) return;
    const size = () => sizes(plain(this.spec), leastOf(this.base, this.spec)).ground;
    const [was, before] = [plain(this.spec.placement), size()];
    start(mode, this.spec);
    if (this.others.length) {
      // Several pictures grow or shrink together, so that they stay as they are to each other.
      const k = size() / before;
      const grow = (p: Placement) => ({ ...p, x: Math.round(p.x * k), y: Math.round(p.y * k), width: Math.round(p.width * k), ring_height: Math.round(p.ring_height * k) });
      this.spec.placement = grow(was);
      this.others = this.others.map((l) => ({ ...l, placement: grow(l.placement) }));
    }
    this.changed();
  }

  /** Several files at once: the first picture replaces the one worked on, the others join it on the lamp. With `more` all of them join. */
  async openAll(files: FileList | null | undefined, more = false) {
    // The browser empties its list as soon as the event is over.
    const all = [...(files ?? [])];
    const project = all.find(isProject);
    if (project) return void (await this.open(project));
    let come = 0;
    for (const file of all) if (await this.open(file, more)) [more, come] = [true, come + 1];
    // Nothing else is on the lamp: otherwise what is there keeps its place and each new one finds its own.
    if (come < 2 || this.layers.length !== come) return;
    const z = sizes(plain(this.spec), leastOf(this.base, this.spec));
    const spots = spread(this.layers.map((l) => l.ink!), z.ground * 1.15, Math.max(this.layers[0].placement.width * 0.65, z.ground * 2.5));
    this.lay(this.layers.map((l, i) => ({ ...l, placement: { ...plain(l.placement), rotation: 0, ...spots[i] } })), this.below);
    this.changed();
  }

  /** `more`: a picture is added to the others and does not replace the one worked on. Says whether it worked. */
  async open(file: File, more = false): Promise<boolean> {
    try {
      if (file.size > 25e6) throw new Error('This file is larger than 25 MB. Try a smaller one.');
      if (isProject(file)) {
        await this.take(readProject(await file.text()));
        this.setLamp('');
        this.changed();
        this.say(t('Opened {0}', file.name));
        return true;
      }
      if (!file.type.startsWith('image/')) throw new Error('Choose an SVG, PNG, JPG or WebP picture, or a saved project.');
      const url = await dataUrl(await shrunk(file));
      const source: Source = { type: 'image', name: file.name, url };
      return await (more ? this.add(source) : this.setSource(source));
    } catch (e) {
      this.fail(unreadable(e));
      return false;
    }
  }

  /** Back to the usual settings. What the lamp is for, its pictures and the printer stay. */
  reset() {
    const { mode, placement, bed } = plain(this.spec);
    const spec = structuredClone(DEFAULTS);
    start(mode, spec);
    this.spec = { ...spec, placement, bed };
    this.changed();
    this.say(t('Everything is as at the start. Undo brings your settings back.'));
  }

  /** Opens one of the saved lamps. Undo leads back to what was there before. */
  async openKept(l: Kept): Promise<boolean> {
    try {
      void this.noteNow();
      await this.take(readProject(l.text));
      this.setLamp(l.id);
      this.changed();
      this.say(t('Opened {0}', l.name));
      return true;
    } catch (e) {
      this.fail(unreadable(e));
      return false;
    }
  }

  /** Changes whichever pictures have this source. By now another one may be worked on, or it is gone. */
  private each(source: Source, to: (l: Shown) => Shown) {
    if (this.layers.some((l) => same(l.source, source))) this.lay(this.layers.map((l) => (same(l.source, source) ? to(l) : l)), this.below);
  }

  /** Draws the picture being worked on. False when it cannot be used. */
  private loadPicture(): Promise<boolean> {
    const source = plain(this.source);
    const load = this.pictures.then(async () => {
      // Typed over or taken away in the meantime.
      if (!this.layers.some((l) => same(l.source, source))) return true;
      try {
        const ink = await this.inkOf(source);
        this.each(source, (l) => {
          // Letters keep their size while a text gets longer.
          const placement = plain(l.placement);
          if (ink.em && l.ink?.em) placement.width = Math.round((placement.width * ink.w * l.ink.em) / (ink.em * l.ink.w));
          return { source, ink, placement };
        });
        return true;
      } catch (e) {
        this.fail(unreadable(e));
        return false;
      }
    });
    this.pictures = load.then(() => {});
    return load;
  }

  // ---- building

  private request() {
    this.aim(FINE);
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
        const whole = this.whole(FINE);
        if (!whole) break;
        const [spec, ink] = whole;
        if (ink !== this.sent) {
          this.sent = null;
          await engine.picture(ink);
          this.sent = ink;
          this.sentNo++;
        }
        // All but what only the shade has: a base built too often is slow, one built too seldom is wrong.
        const { one_piece, reach, blackout, ceiling, hidden, seed, bridges, bridge_width, braces, load, led_spot, side_numbers, viewer, placement, min_width, cell, ...own } = spec;
        // Only a cover with a picture on it has to follow the picture.
        const key = JSON.stringify([own, spec.cover_picture !== 'none' && [viewer, this.sentNo, placement, min_width, cell]]);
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
        // A crashed engine has forgotten the picture too.
        this.sent = null;
        this.error = 'The shade could not be worked out with these settings. Undo the last change and try again.';
        console.error(e);
      }
    }
    this.busy = false;
    this.running = false;
  }

  // ---- undo and saving

  private text() {
    const more = this.others.length ? { others: this.others.map(({ source, placement }) => ({ source, placement })), below: this.below } : {};
    return JSON.stringify({ app: 'shadowgrove', version: 1, spec: this.spec, source: this.source, ...more } satisfies Project);
  }

  /** Everything there is to know about the lamp, as a project file has it. */
  project = $derived(this.text());

  private remember() {
    clearTimeout(this.note);
    this.note = window.setTimeout(() => this.noteNow(), 420);
  }

  /** Notes the last change for undo and keeps it, without waiting for a pause. */
  noteNow() {
    clearTimeout(this.note);
    const text = this.text();
    // Before the last lamp is read there is nothing to keep: it would be overwritten.
    if (!this.now.text || text === this.now.text) return Promise.resolve();
    this.past = [...this.past.slice(-60), this.now];
    this.future = [];
    this.now = { text, lamp: this.lamp };
    return this.save();
  }

  /** Keeps what was noted last. The lamp it belongs to goes with it: another tab may have another one. */
  async save() {
    const { text, lamp } = this.now;
    if (!text) return;
    try {
      localStorage.setItem(KEY, text);
    } catch {
      // Too large for there, with a picture or two. What lies there is older than this, but better than nothing.
      try {
        await store.set('now', text);
      } catch {
        return;
      }
      if (this.now.text !== text) return;
      localStorage.removeItem(KEY);
    }
    localStorage.setItem('shadowgrove-lamp', lamp);
  }

  private async step(from: 'past' | 'future') {
    clearTimeout(this.note);
    const other = from === 'past' ? 'future' : 'past';
    // A change made just now has not been noted yet.
    const text = this.text();
    if (text !== this.now.text) {
      if (from === 'future') return;
      this.past = [...this.past, this.now];
      this.now = { text, lamp: this.lamp };
    }
    const to = this[from].at(-1);
    if (!to) return;
    await this.take(JSON.parse(to.text) as Project);
    this.lamp = to.lamp;
    this[from] = this[from].slice(0, -1);
    this[other] = [...this[other], this.now];
    this.now = to;
    this.onleap();
    this.request();
    void this.save();
  }

  /** One after the other, however fast the keys are pressed. */
  private queue = (from: 'past' | 'future') => (this.steps = this.steps.then(() => this.step(from)).catch((e) => this.fail(e)));
  undo = () => this.queue('past');
  redo = () => this.queue('future');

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
      if (name === 'test') await engine.build('test', this.whole(FINE)?.[0] ?? plain(this.spec));
      else {
        if (this.stale) this.request();
        while (this.running) await new Promise((ok) => setTimeout(ok, 40));
        if (this.error) return;
      }
      // The engine writes English: the building steps go back in, in the user's language.
      // The project goes along, so that the lamp can be changed later.
      const guide = name === 'bundle' ? `\n${sayFile(new TextDecoder().decode((await engine.file('guide')).bytes))}\0${this.text()}` : '';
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

  fail(e: unknown) {
    this.say(t(e instanceof Error ? e.message : String(e)));
  }
}

export const studio = new Studio();
