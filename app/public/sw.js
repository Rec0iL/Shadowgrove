// Shadowgrove without internet: whatever is online comes first, what was seen last steps in.
const KEPT = 'shadowgrove';
const PAGE = new URL('./', self.location).href;
const ALL = [PAGE, 'manifest.webmanifest', 'icon-192.png', 'icon-512.png'];

self.addEventListener('install', (e) => {
  self.skipWaiting();
  e.waitUntil(caches.open(KEPT).then((c) => c.addAll(ALL.map((u) => new Request(u, { cache: 'no-cache' })))));
});
self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));
self.addEventListener('fetch', (e) => {
  const { request } = e;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin || url.pathname.endsWith('/version.json')) return;
  // The page is the same under both of its names, whatever follows them.
  const plain = url.origin + url.pathname;
  const key = plain === PAGE || plain === `${PAGE}index.html` ? PAGE : request.url;
  const online = fetch(request).then((r) => {
    // Kept on the side: a large page on a slow line is shown while it still arrives.
    if (r.ok) {
      const copy = r.clone();
      e.waitUntil(caches.open(KEPT).then((c) => c.put(key, copy)).catch(() => {}));
    }
    return r;
  });
  e.waitUntil(online.catch(() => {}));
  e.respondWith(
    (async () => {
      const kept = await caches.match(key);
      if (!kept) return online;
      // A connection that hardly moves is no better than none, nor is a server in trouble.
      const slow = new Promise((ok) => setTimeout(ok, 4000, kept));
      return Promise.race([online.then((r) => (r.status < 400 ? r : kept), () => kept), slow]);
    })(),
  );
});
