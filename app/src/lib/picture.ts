import type { Ink } from './types';

const MOST = 1200;

/** Any picture the browser can draw, as darkness: what is see-through or white counts as light. */
export async function inkFrom(url: string): Promise<Ink> {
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
  return trim({ w, h, data, round: 0 });
}

/** Without the empty border, so size and middle are the drawing's own. */
function trim(p: Ink): Ink {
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
  // One pixel of border keeps the outline's soft edge.
  [x0, y0, x1, y1] = [Math.max(x0 - 1, 0), Math.max(y0 - 1, 0), Math.min(x1 + 1, p.w - 1), Math.min(y1 + 1, p.h - 1)];
  const [w, h] = [x1 - x0 + 1, y1 - y0 + 1];
  const data = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) data.set(p.data.subarray((y + y0) * p.w + x0, (y + y0) * p.w + x0 + w), y * w);
  return { w, h, data, round: 0 };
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
