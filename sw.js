// Minimal offline support: the app shell works without a connection (the built-in index is inside index.html).
// Live database lookups always go to the network.
const CACHE = "jaano-awareness-v7";
const SHELL = ["./", "index.html", "manifest.webmanifest", "icons/favicon-32.png", "icons/logo-64.png", "icons/logo-128.png", "icons/logo-256.png", "icons/icon-192.png"];
// the Rust/WebAssembly engine and the larger images are cached the first time they load
const RUNTIME = /\/(pkg|icons|data)\//;

self.addEventListener("install", e => {
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(SHELL)).then(() => self.skipWaiting()));
});
self.addEventListener("activate", e => {
  e.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(k => k !== CACHE).map(k => caches.delete(k)))).then(() => self.clients.claim()));
});
self.addEventListener("fetch", e => {
  const req = e.request;
  const url = new URL(req.url);
  if (req.method !== "GET" || url.origin !== location.origin || url.pathname.startsWith("/api/")) return;
  if (req.mode === "navigate") {
    // network first, so updates show up immediately; fall back to the cached app offline
    e.respondWith(fetch(req).then(r => { const copy = r.clone(); caches.open(CACHE).then(c => c.put("index.html", copy)); return r; })
      .catch(() => caches.match("index.html")));
    return;
  }
  if (url.pathname.endsWith("/community-products.json")) {
    // reviewed community additions change often: network first, cached copy offline
    e.respondWith(fetch(req).then(r => { if (r.ok) { const copy = r.clone(); caches.open(CACHE).then(c => c.put(req, copy)); } return r; })
      .catch(() => caches.match(req)));
    return;
  }
  e.respondWith(caches.match(req).then(hit => hit || fetch(req).then(r => {
    if (r.ok && RUNTIME.test(url.pathname)) { const copy = r.clone(); caches.open(CACHE).then(c => c.put(req, copy)); }
    return r;
  })));
});
