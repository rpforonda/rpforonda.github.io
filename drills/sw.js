// Offline support for the Practice Planner.
// On install it caches the app shell: index.html plus every file it links to
// (Trunk gives those hashed names, so they are read from the page itself).
// Navigations go to the network first and fall back to the cached page;
// everything else from this site is served from the cache first.
// YouTube is never cached: videos need a connection.
const CACHE = "practice-planner-v1";
const SHELL = ["./", "manifest.webmanifest", "icons/icon-192.png", "icons/icon-512.png"];

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE);
      const res = await fetch("./", { cache: "no-cache" });
      const html = await res.clone().text();
      await cache.put("./", res);
      // Trunk minifies the page, so attribute values may be unquoted.
      const found = [...html.matchAll(/\b(?:href|src)=["']?([^"'\s>#?]+)/g)]
        .map((m) => m[1])
        .filter((u) => !/^(?:[a-z]+:)?\/\//i.test(u) && !u.startsWith("../"));
      await cache.addAll([...new Set([...SHELL.slice(1), ...found])]);
      await self.skipWaiting();
    })()
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) if (key !== CACHE) await caches.delete(key);
      await self.clients.claim();
    })()
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== location.origin) return;
  const scope = new URL(self.registration.scope);
  if (!url.pathname.startsWith(scope.pathname)) return;

  if (req.mode === "navigate") {
    event.respondWith(
      (async () => {
        try {
          const res = await fetch(req);
          if (res.ok) (await caches.open(CACHE)).put("./", res.clone());
          return res;
        } catch {
          return (await caches.match("./")) || Response.error();
        }
      })()
    );
    return;
  }

  event.respondWith(
    (async () => {
      const hit = await caches.match(req);
      if (hit) return hit;
      const res = await fetch(req);
      if (res.ok) (await caches.open(CACHE)).put(req, res.clone());
      return res;
    })()
  );
});
