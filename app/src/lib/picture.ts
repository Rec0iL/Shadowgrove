import type { Ink } from './types';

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
