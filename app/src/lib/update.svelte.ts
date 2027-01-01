declare const __BUILD__: string;
export const BUILD = __BUILD__;

/** Whether a newer version is online than the one in this tab. */
export const update = $state({ ready: false });

/** Makes the page installable and usable offline, and looks now and then for a newer one.
 * Opened from a file or while being developed there is nothing to do. */
export function watchForUpdates() {
  if (!location.protocol.startsWith('http') || BUILD === 'dev') return;
  const link = document.createElement('link');
  link.rel = 'manifest';
  link.href = './manifest.webmanifest';
  document.head.append(link);
  navigator.serviceWorker?.register('./sw.js').catch(() => {});
  let last = 0;
  const look = async () => {
    if (update.ready || document.hidden || Date.now() - last < 60_000) return;
    last = Date.now();
    try {
      const r = await fetch('./version.json', { cache: 'no-store' });
      if (r.ok && (await r.json()).build !== BUILD) update.ready = true;
    } catch {
      // Offline: nothing new to be had.
    }
  };
  void look();
  setInterval(look, 15 * 60_000);
  document.addEventListener('visibilitychange', look);
}
