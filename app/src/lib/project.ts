import { DEFAULTS, FONTS, PATTERNS, type Placement, type Source, type Spec } from './types.ts';

/** One of several pictures. */
export interface Layer {
  source: Source;
  placement: Placement;
}
/** The picture being worked on is `source` with the spec's placement; `others` lie below and above it. */
export interface Project {
  app: 'shadowgrove';
  version: 1;
  spec: Spec;
  source: Source;
  others?: Layer[];
  /** How many of the others lie below it. */
  below?: number;
}
export const MOST_PICTURES = 12;
export const MOST_LETTERS = 200;

type Words<T> = { [K in keyof T as T[K] extends string ? K : never]: readonly T[K][] };
/** What may stand where a word does. */
const WORDS: Words<Spec> & Words<Placement> = {
  mode: ['wall', 'corner', 'ceiling'],
  layout: ['flat', 'ring'],
  joins: ['adds', 'lights', 'cuts', 'either', 'covers'],
  power: ['battery', 'usb_c'],
  cells: ['aaa', 'aa'],
  usb_mount: ['board', 'plate'],
  switch_kind: ['button', 'slot'],
  led_kind: ['hat', 'star'],
  cover_picture: ['none', 'inlay', 'glued'],
};

/** Keeps what fits the spec's shape and drops the rest. */
function merge<T extends object>(base: T, from: unknown): T {
  const out = structuredClone(base) as Record<string, unknown>;
  if (from && typeof from === 'object')
    for (const [k, v] of Object.entries(from)) {
      const now = Object.hasOwn(out, k) ? out[k] : undefined;
      if (now === undefined || v === null || typeof v !== typeof now || Array.isArray(v) !== Array.isArray(now)) continue;
      if (typeof v === 'string' && !(WORDS as Record<string, readonly string[]>)[k]?.includes(v)) continue;
      if (Array.isArray(now)) out[k] = v.length === now.length && v.every((x: unknown) => typeof x === 'number') ? v : now;
      else out[k] = typeof now === 'object' ? merge(now as object, v) : v;
    }
  return out as T;
}

const within = (v: number, least: number, most: number) => Math.min(Math.max(v, least), most);
/** The page works with these itself, before the engine can put them right: a huge one would take hours. */
const tame = (p: Placement): Placement => ({ ...p, smooth: within(p.smooth, 0, 30), ring_repeat: within(Math.round(p.ring_repeat), 1, 12) });

/** A project file's text, which may come from anyone. */
export function readProject(text: string): Project {
  let p;
  try {
    p = JSON.parse(text);
  } catch {
    throw new Error('This project file is damaged and cannot be read.');
  }
  if (p?.app !== 'shadowgrove') throw new Error('This is not a Shadowgrove project.');
  const readable = (s: Source | undefined) =>
    (s?.type === 'image' && typeof s.name === 'string' && typeof s.url === 'string' && s.url.startsWith('data:image/')) ||
    (s?.type === 'pattern' && PATTERNS.includes(s.kind) && Number.isInteger(s.seed) && s.seed >= 0 && typeof s.detail === 'number') ||
    (s?.type === 'text' && typeof s.text === 'string' && !!s.text.trim() && s.text.length <= MOST_LETTERS && FONTS.includes(s.font) && (s.own === undefined || (typeof s.own?.name === 'string' && typeof s.own.url === 'string' && s.own.url.startsWith('data:font/'))));
  const more: Layer[] = Array.isArray(p.others) ? p.others.slice(0, MOST_PICTURES - 1) : [];
  if (!readable(p.source) || !more.every((l) => readable(l?.source))) throw new Error('The project has no picture this version can read.');
  const spec = merge(DEFAULTS, p.spec);
  spec.placement = tame(spec.placement);
  spec.sides = within(Math.round(spec.sides), 0, 8);
  spec.tall = within(spec.tall, 0.5, 2);
  // Before there were other shapes, every corner lamp was a diamond, whatever it said here.
  if (spec.mode === 'corner' && p.spec.pointed === undefined) [spec.sides, spec.pointed] = [4, true];
  const others = more.map((l) => ({ source: l.source, placement: tame(merge(DEFAULTS.placement, l.placement)) }));
  const below = Number.isInteger(p.below) ? within(p.below, 0, others.length) : 0;
  return { app: 'shadowgrove', version: 1, spec, source: p.source, others, below };
}
