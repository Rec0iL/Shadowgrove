import type { Font, Ink, OwnFont, Placement } from './types';

const MOST = 1200;

/** Any picture the browser can draw, as darkness: what is see-through or white counts as light. */
export async function inkFrom(url: string, asDrawn = false): Promise<Ink> {
  const img = new Image();
  img.src = url;
  await img.decode();
  // An SVG without a size of its own reports 0 in some browsers.
  const [iw, ih] = [img.naturalWidth || 1000, img.naturalHeight || 1000];
  const k = Math.min(MOST / Math.max(iw, ih), url.startsWith('data:image/svg') ? Infinity : 1);
  const [w, h] = [Math.max(1, Math.round(iw * k)), Math.max(1, Math.round(ih * k))];
  const canvas = new OffscreenCanvas(w, h);
  const c = canvas.getContext('2d', { willReadFrequently: true })!;
  c.drawImage(img, 0, 0, w, h);
  const px = c.getImageData(0, 0, w, h).data;
  const data = new Uint8Array(w * h);
  let clear = 0;
  let light = 0;
  let solid = 0;
  for (let i = 0; i < data.length; i++) {
    const [r, g, b, a] = [px[i * 4], px[i * 4 + 1], px[i * 4 + 2], px[i * 4 + 3]];
    const luma = 0.299 * r + 0.587 * g + 0.114 * b;
    if (a < 128) clear++;
    else {
      solid++;
      light += luma;
    }
    data[i] = Math.round((a / 255) * (255 - luma));
  }
  // A light drawing on nothing is meant as a silhouette, whatever its colour.
  if (clear > data.length * 0.02 && solid > 0 && light / solid > 150) {
    for (let i = 0; i < data.length; i++) data[i] = px[i * 4 + 3];
  }
  return trim({ w, h, data, round: 0 }, asDrawn);
}

/** A photo no larger than is of use, or the file as it is. */
export async function shrunk(file: Blob): Promise<Blob> {
  if (file.type === 'image/svg+xml') return file;
  const b = await createImageBitmap(file);
  const k = Math.min(MOST / Math.max(b.width, b.height), 1);
  const c = new OffscreenCanvas(Math.max(1, Math.round(b.width * k)), Math.max(1, Math.round(b.height * k)));
  const g = c.getContext('2d')!;
  g.imageSmoothingQuality = 'high';
  g.drawImage(b, 0, 0, c.width, c.height);
  b.close();
  // Unlike JPEG it keeps what is see-through.
  const small = await c.convertToBlob({ type: 'image/webp', quality: 0.92 });
  return k < 1 && small.size < file.size ? small : file;
}

const LETTERS: Record<Font, string> = {
  plain: "800 1px 'Red Hat Display Variable'",
  round: "600 1px 'Fredoka Variable'",
  script: "400 1px 'Pacifico'",
  serif: "400 1px 'Abril Fatface'",
  stencil: "400 1px 'Saira Stencil One'",
};
/** As CSS wants it, `px` high. What a font lacks, like Japanese, comes from the computer's own. */
export const letters = (font: Font, px: number, family = '') => `${family ? `${px}px '${family}'` : LETTERS[font].replace('1px', `${px}px`)}, system-ui, sans-serif`;

const families = new Map<string, Promise<string>>();
/** Makes a font of the user's ready and says which family it is. */
export function familyOf({ url }: OwnFont): Promise<string> {
  let family = families.get(url);
  if (!family) {
    const name = `own-${families.size}`;
    // As bytes: a project file from elsewhere must not get to name an address to load from.
    const load = async () => {
      const face = new FontFace(name, await (await fetch(url)).arrayBuffer());
      document.fonts.add(await face.load());
      return name;
    };
    families.set(url, (family = load().catch(() => Promise.reject(new Error('This font could not be read. Is it a TTF, OTF or WOFF file?')))));
  }
  return family;
}

/** A text, its lines one below the other. */
export async function inkFromText(text: string, font: Font, family = ''): Promise<Ink> {
  const lines = text.trim().split('\n').map((l) => l.trim());
  await document.fonts.load(letters(font, 100, family), text);
  const canvas = new OffscreenCanvas(1, 1);
  let c = canvas.getContext('2d')!;
  c.font = letters(font, 100, family);
  const wide = Math.max(...lines.map((l) => c.measureText(l).width), 1) / 100;
  const LINE = 1.25;
  const em = Math.min(300, MOST / (wide + 1), MOST / (lines.length * LINE + 1));
  // Room on all sides: a script's letters reach past their own width.
  [canvas.width, canvas.height] = [Math.ceil((wide + 1) * em), Math.ceil((lines.length * LINE + 1) * em)];
  c = canvas.getContext('2d', { willReadFrequently: true })!;
  c.font = letters(font, em, family);
  c.textAlign = 'center';
  c.textBaseline = 'middle';
  lines.forEach((l, i) => c.fillText(l, canvas.width / 2, (i + 0.5) * LINE * em + em / 2));
  const { width: w, height: h } = canvas;
  const px = c.getImageData(0, 0, w, h).data;
  return { ...trim({ w, h, data: Uint8Array.from({ length: w * h }, (_, i) => px[i * 4 + 3]), round: 0 }, true), uneven: false, em };
}

interface Regular {
  mid: [number, number];
  /** How often it looks the same in one turn. */
  turns: number;
  /** An axis it can be mirrored at, if there is one. */
  axis: number | null;
}

/** How a star, a flower or a mandala repeats itself round its middle, also one that is a little uneven. */
function regular(p: Ink, x0: number, y0: number, x1: number, y1: number): Regular | null {
  const dark = (x: number, y: number) => x >= 0 && y >= 0 && x < p.w && y < p.h && p.data[y * p.w + x] > 127;
  const at: [number, number][] = [];
  // Every so many pixels is enough to tell; an odd step does not fall in with a pattern.
  const step = Math.max(1, Math.round(((x1 - x0) * (y1 - y0)) / 40000)) | 1;
  let [sx, sy, n, all] = [0, 0, 0, 0];
  for (let y = y0; y <= y1; y++)
    for (let x = x0; x <= x1; x++) {
      if (all++ % step === 0) at.push([x, y]);
      if (!dark(x, y)) continue;
      sx += x;
      sy += y;
      n++;
    }
  if (!n) return null;
  const mid: [number, number] = [sx / n, sy / n];
  const far = Math.max(1, Math.round((x1 - x0) * 0.015));
  const round = [[0, 0], ...[far, far / 2].flatMap((r) => Array.from({ length: 8 }, (_, i) => [Math.round(r * Math.cos((i * Math.PI) / 4)), Math.round(r * Math.sin((i * Math.PI) / 4))]))];
  const SAME = 0.004;
  const most = at.length * SAME * 4;
  /** Share of light and dark that finds none of its own nearby, turned by `a` and mirrored if `m` is -1. */
  const off = (a: number, m: number) => {
    const [s, c] = [Math.sin(a), Math.cos(a)];
    let bad = 0;
    for (const [x, y] of at) {
      const dx = x - mid[0];
      const dy = (y - mid[1]) * m;
      const u = Math.round(mid[0] + dx * c - dy * s);
      const v = Math.round(mid[1] + dx * s + dy * c);
      const own = dark(x, y);
      let k = 0;
      while (k < round.length && dark(u + round[k][0], v + round[k][1]) !== own) k++;
      if (k === round.length && ++bad > most) break;
    }
    return bad / at.length;
  };
  for (let turns = 12; turns >= 3; turns--) {
    const turn = (2 * Math.PI) / turns;
    // What fits just as well half way between is a circle, or so fine that anything fits.
    if (off(turn, 1) > SAME || off(turn / 2, 1) < SAME * 4) continue;
    // Upright if it can be, else the middle of the angles that will do.
    const fits = (a: number) => off(a, -1) <= SAME;
    const good = Array.from({ length: 48 }, (_, i) => (i * turn) / 48).filter(fits);
    return { mid, turns, axis: fits(Math.PI) ? Math.PI : good.length ? good[good.length >> 1] : null };
  }
  return null;
}

/** Every point as most of its counterparts round the middle are: a hand-drawn star gets even points.
 * The middle then lies on a pixel. */
function evened(p: Ink, { mid, turns, axis }: Regular): Uint8Array {
  const maps = Array.from({ length: turns }, (_, k) => (2 * Math.PI * k) / turns).flatMap((a) => (axis === null ? [[a, 1]] : [[a, 1], [a + axis, -1]]));
  const [ms, mc, mm] = [maps.map((m) => Math.sin(m[0])), maps.map((m) => Math.cos(m[0])), maps.map((m) => m[1])];
  const out = new Uint8Array(p.w * p.h);
  const seen = new Float32Array(maps.length);
  const [cx, cy] = mid.map(Math.round);
  const ink = (x: number, y: number) => (x >= 0 && y >= 0 && x < p.w && y < p.h ? p.data[y * p.w + x] : 0);
  for (let i = 0; i < out.length; i++) {
    const dx = (i % p.w) - cx;
    const dy = Math.floor(i / p.w) - cy;
    let same = true;
    for (let k = 0; k < seen.length; k++) {
      const u = mid[0] + dx * mc[k] - dy * mm[k] * ms[k];
      const v = mid[1] + dx * ms[k] + dy * mm[k] * mc[k];
      const x = Math.floor(u);
      const y = Math.floor(v);
      const a = u - x;
      const b = v - y;
      // In order from the start: a few numbers are sorted fastest like this.
      const d = Math.round((ink(x, y) * (1 - a) + ink(x + 1, y) * a) * (1 - b) + (ink(x, y + 1) * (1 - a) + ink(x + 1, y + 1) * a) * b);
      let j = k;
      for (; j > 0 && seen[j - 1] > d; j--) seen[j] = seen[j - 1];
      seen[j] = d;
      same &&= seen[0] === seen[k];
    }
    out[i] = same ? seen[0] : Math.round((seen[(seen.length - 1) >> 1] + seen[seen.length >> 1]) / 2);
  }
  return out;
}

/** Share of the dark that may change. More, and the drawing is meant to be uneven. */
const MENDED = 0.08;

/** Without the empty border, so size and middle are the drawing's own. */
export function trim(p: Ink, asDrawn = false): Ink {
  let [x0, y0, x1, y1] = [p.w, p.h, -1, -1];
  for (let y = 0; y < p.h; y++)
    for (let x = 0; x < p.w; x++)
      if (p.data[y * p.w + x] > 100) {
        x0 = Math.min(x0, x);
        x1 = Math.max(x1, x);
        y0 = Math.min(y0, y);
        y1 = Math.max(y1, y);
      }
  if (x1 < 0) throw new Error('This picture has no dark areas to make a shadow from.');
  // A star's middle is not that of its frame: where a picture looks the same when turned, the
  // frame grows until it is, so the star sits right on the lamp.
  const same = regular(p, x0, y0, x1, y1);
  let mid = same?.mid;
  let uneven = false;
  if (same && mid) {
    const even = evened(p, same);
    let [dark, changed] = [0, 0];
    for (let i = 0; i < even.length; i++) {
      dark += p.data[i];
      changed += Math.abs(p.data[i] - even[i]);
    }
    uneven = changed < dark * MENDED;
    if (uneven && !asDrawn) [p, mid] = [{ ...p, data: even }, [Math.round(mid[0]), Math.round(mid[1])]];
    const [w, h] = [Math.max(mid[0] - x0, x1 - mid[0]), Math.max(mid[1] - y0, y1 - mid[1])];
    [x0, x1, y0, y1] = [Math.floor(mid[0] - w), Math.ceil(mid[0] + w), Math.floor(mid[1] - h), Math.ceil(mid[1] + h)];
  }
  // One pixel of border keeps the outline's soft edge.
  [x0, y0, x1, y1] = [x0 - 1, y0 - 1, x1 + 1, y1 + 1];
  if (!mid) [x0, y0, x1, y1] = [Math.max(x0, 0), Math.max(y0, 0), Math.min(x1, p.w - 1), Math.min(y1, p.h - 1)];
  const [w, h] = [x1 - x0 + 1, y1 - y0 + 1];
  const data = new Uint8Array(w * h);
  // The frame may now reach past the picture.
  const [from, to] = [Math.max(x0, 0), Math.min(x1 + 1, p.w)];
  for (let y = Math.max(-y0, 0); y < Math.min(h, p.h - y0); y++) data.set(p.data.subarray((y + y0) * p.w + from, (y + y0) * p.w + to), y * w + from - x0);
  return { w, h, data, round: 0, uneven };
}

/** The ink with what lies just inside its edge going on past it, as in the engine (picture.rs, `run_on`). */
export function runOn(ink: Ink, ring: boolean): Uint8Array {
  const { w, h, data, round } = ink;
  const out = new Uint8Array(w * h);
  const inside = (i: number, n: number) => Math.min(Math.max(i, Math.min(2, (n - 1) >> 1)), n - 1 - Math.min(2, (n - 1) >> 1));
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      let [u, v] = [x, y];
      if (ring || round <= 2) [u, v] = [ring ? x : inside(x, w), inside(y, h)];
      else {
        const [dx, dy] = [x + 0.5 - w / 2, y + 0.5 - h / 2];
        const far = Math.hypot(dx, dy);
        if (far > round - 1) [u, v] = [Math.floor(w / 2 + (dx * (round - 2)) / far), Math.floor(h / 2 + (dy * (round - 2)) / far)];
      }
      out[y * w + x] = data[v * w + u];
    }
  return out;
}

/** Blurred and shifted so that the outline is at 128, like the engine does (picture.rs, `prepared`). */
function prepared(ink: Ink, p: Placement): Uint8Array {
  const { w, h } = ink;
  const r = Math.round(p.smooth);
  const shift = Math.round((0.5 - p.threshold) * 255);
  let data = ink.data;
  /** Running mean over 2r + 1 along lines of `n`, `step` apart. */
  const blur = (src: Uint8Array, n: number, lines: number, step: number, stride: number, wraps: boolean) => {
    const out = new Uint8Array(src.length);
    for (let l = 0; l < lines; l++) {
      const at = (i: number) => src[l * stride + (wraps ? (i + n * r) % n : Math.min(Math.max(i, 0), n - 1)) * step];
      let sum = 0;
      for (let i = -r; i <= r; i++) sum += at(i);
      for (let i = 0; i < n; i++) {
        out[l * stride + i * step] = Math.round(sum / (2 * r + 1));
        sum += at(i + r + 1) - at(i - r);
      }
    }
    return out;
  };
  for (let k = 0; r && k < 2; k++) data = blur(blur(data, w, h, 1, w, p.layout === 'ring'), h, w, w, 1, false);
  return shift ? data.map((v) => Math.min(Math.max(v + shift, 0), 255)) : data;
}
const ready = new WeakMap<Ink, { as: string; data: Uint8Array }>();

/** What a composition has to know of the lamp. */
export interface Ground {
  /** Where a ring starts, and the free middle that the lamp itself covers. */
  inner: number;
  middle: number;
  ceiling: boolean;
  /** How far light reaches. */
  reach: number;
}

/** Several pictures as one, as they lie on the wall. The first is the ground; what it leaves around it stays as it
 * says, except where a further one lies: darkness around the picture is around all of them. Each further one joins
 * what is behind it in its own way (`Joins`). At most `most` pixels wide and high. */
export function compose(layers: { ink: Ink; placement: Placement }[], g: Ground, most: number): { ink: Ink; placement: Placement } {
  const rings = (p: Placement) => p.layout === 'ring';
  // Left, bottom, right, top of each on the wall.
  const boxes = layers.map(({ ink, placement: p }) => {
    if (rings(p)) {
      const r = g.ceiling ? g.inner * 1.05 : g.inner + p.ring_height;
      return [-r, -r, r, r];
    }
    const a = (p.rotation * Math.PI) / 180;
    const [s, c] = [Math.abs(Math.sin(a)), Math.abs(Math.cos(a))];
    const [w, h] = [p.width / 2, ((p.width / 2) * ink.h) / ink.w];
    return [p.x - w * c - h * s, p.y - w * s - h * c, p.x + w * c + h * s, p.y + w * s + h * c];
  });
  // Nobody sees what is far out of the light: it would only cost sharpness.
  const far = g.reach * 2.5;
  const [l, b, r, t] = [0, 1, 2, 3].map((k) => (k < 2 ? Math.max(Math.min(...boxes.map((x) => x[k])), -far) : Math.min(Math.max(...boxes.map((x) => x[k])), far)));
  const [wide, high] = [Math.max(r - l, 20), Math.max(t - b, 20)];
  const fine = Math.max(...layers.map(({ ink, placement: p }) => (rings(p) ? (ink.w * p.ring_repeat) / (2 * Math.PI * (g.inner + (g.ceiling ? 0 : p.ring_height / 2))) : ink.w / p.width)));
  const k = Math.min(fine, (most - 8) / Math.max(wide, high));
  // A border of a few pixels: what lies round the picture begins inside it.
  const [w, h] = [Math.ceil(wide * k) + 8, Math.ceil(high * k) + 8];
  const [mx, my] = [(l + r) / 2, (b + t) / 2];
  const out = new Uint8Array(w * h);
  const ground = layers[0].placement;
  if (ground.surround) out.fill(255);
  /** How much of the darkness at a pixel is only what surrounds the pictures. */
  const bare = new Uint8Array(ground.surround ? w * h : 0).fill(255);
  layers.forEach(({ ink, placement: p }, no) => {
    const around = no === 0 && p.surround ? 255 : 0;
    const swap = p.invert;
    const as = [p.layout, p.threshold, p.smooth, ground.surround].join();
    let kept = ready.get(ink);
    if (kept?.as !== as) ready.set(ink, (kept = { as, data: prepared(ground.surround ? { ...ink, data: runOn(ink, rings(p)) } : ink, p) }));
    const data = kept!.data;
    const ring = rings(p);
    /** Of a pixel that may lie outside. */
    const at = (i: number, j: number) => {
      if (ring) i = (i + ink.w) % ink.w;
      // Else there would be a line of light round it in the dark.
      if (no) [i, j] = [Math.min(Math.max(i, 0), ink.w - 1), Math.min(Math.max(j, 0), ink.h - 1)];
      if (i < 0 || j < 0 || i >= ink.w || j >= ink.h) return around;
      const v = data[j * ink.w + i];
      return swap ? 255 - v : v;
    };
    const a = (p.rotation * Math.PI) / 180;
    const [s, c] = [Math.sin(a), Math.cos(a)].map((v) => (v * ink.w) / p.width);
    const box = boxes[no];
    const [x0, x1] = [Math.max(Math.floor((box[0] - mx) * k + w / 2) - 1, 0), Math.min(Math.ceil((box[2] - mx) * k + w / 2) + 1, w)];
    const [y0, y1] = [Math.max(Math.floor(h / 2 - (box[3] - my) * k) - 1, 0), Math.min(Math.ceil(h / 2 - (box[1] - my) * k) + 1, h)];
    const { w: iw, h: ih, round } = ink;
    const [cx, cy, lift] = [mx + (0.5 - w / 2) / k, my + (h / 2 - 0.5) / k, a / (2 * Math.PI)];
    // Plain numbers only from here on: this runs for every pixel while something is dragged.
    for (let row = y0; row < y1; row++) {
      const y = cy - row / k;
      for (let col = x0; col < x1; col++) {
        const x = cx + col / k;
        /** How much of this picture's own frame is here. */
        let own = 1;
        let u = 0;
        let v = 0;
        let solid = false;
        if (ring) {
          let r = Math.sqrt(x * x + y * y);
          if (!g.ceiling && r < g.middle) continue;
          if (g.ceiling) r = Math.max(2 * g.inner - r, 0);
          const o = (r - g.inner) / p.ring_height;
          if (o > 1) own = 0;
          solid = o <= 0;
          const turn = (Math.atan2(g.ceiling ? -x : x, y) / (2 * Math.PI) + lift) * p.ring_repeat;
          u = (turn - Math.floor(turn)) * iw;
          v = Math.min((1 - o) * ih, ih - 0.5);
        } else {
          u = (x - p.x) * c + (y - p.y) * s;
          v = (x - p.x) * s - (y - p.y) * c;
          if (round) own = Math.min(Math.max(round + 0.5 - Math.sqrt(u * u + v * v), 0), 1);
          u += iw / 2;
          v += ih / 2;
          if (u < 0 || v < 0 || u > iw || v > ih) own = 0;
        }
        if (own === 0 && no) continue;
        let d = 255;
        if (!solid) {
          const fx = Math.floor(u - 0.5);
          const fy = Math.floor(v - 0.5);
          const px = u - 0.5 - fx;
          const py = v - 0.5 - fy;
          if (fx >= 0 && fy >= 0 && fx < iw - 1 && fy < ih - 1) {
            const q = fy * iw + fx;
            d = (data[q] * (1 - px) + data[q + 1] * px) * (1 - py) + (data[q + iw] * (1 - px) + data[q + iw + 1] * px) * py;
            if (swap) d = 255 - d;
          } else d = (at(fx, fy) * (1 - px) + at(fx + 1, fy) * px) * (1 - py) + (at(fx, fy + 1) * (1 - px) + at(fx + 1, fy + 1) * px) * py;
          if (round && !ring && !no) d = around + (d - around) * own;
        }
        const i = row * w + col;
        if (!no) {
          out[i] = d;
          if (around) bare[i] = 255 * (1 - own);
          continue;
        }
        const free = ground.surround ? bare[i] : 0;
        const rest = free * (1 - own);
        if (free) bare[i] = rest;
        if (p.joins === 'covers') out[i] += (d - out[i]) * own;
        else if (p.joins === 'lights') out[i] = Math.min(out[i], 255 - (255 - d) * own);
        // Darkness around counts here: otherwise letters turn over where the picture behind them ends.
        else if (p.joins === 'either') out[i] = Math.abs(out[i] - d * own);
        else if (p.joins === 'cuts') out[i] = Math.min(out[i], 255 - d * own);
        else out[i] = Math.max(out[i] - free, d * own) + rest;
      }
    }
  });
  return { ink: { w, h, data: out, round: 0 }, placement: { ...ground, layout: 'flat', x: mx, y: my, width: w / k, rotation: 0, invert: false, threshold: 0.5, smooth: 0 } };
}

/** Where pictures that come together go: side by side round the lamp, from `inner` to `outer`, none over another. */
export function spread(pictures: { w: number; h: number }[], inner: number, outer: number) {
  const s = Math.sin(Math.PI / pictures.length);
  const r = Math.min((outer - inner) / 2, (outer * s) / (1 + s));
  return pictures.map(({ w, h }, i) => {
    const a = (2 * Math.PI * i) / pictures.length;
    return { x: Math.round((outer - r) * Math.sin(a)), y: Math.round((outer - r) * Math.cos(a)), width: Math.round((2 * r * w) / Math.hypot(w, h)) };
  });
}

/** Paints ink into a canvas in the text's colour, scaled to fit. */
export function paint(canvas: HTMLCanvasElement, ink: Ink, colour: string) {
  const full = new OffscreenCanvas(ink.w, ink.h);
  const c = full.getContext('2d')!;
  const img = c.createImageData(ink.w, ink.h);
  for (let i = 0; i < ink.data.length; i++) img.data[i * 4 + 3] = ink.data[i];
  c.putImageData(img, 0, 0);
  c.globalCompositeOperation = 'source-in';
  c.fillStyle = colour;
  c.fillRect(0, 0, ink.w, ink.h);
  const { width: w, height: h } = canvas;
  const k = Math.min(w / ink.w, h / ink.h);
  const o = canvas.getContext('2d')!;
  o.clearRect(0, 0, w, h);
  o.imageSmoothingQuality = 'high';
  o.drawImage(full, (w - ink.w * k) / 2, (h - ink.h * k) / 2, ink.w * k, ink.h * k);
}
