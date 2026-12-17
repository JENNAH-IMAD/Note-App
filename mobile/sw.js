const version = 'appel-121-devices'
self.addEventListener('install', (event) =>
  event.waitUntil(
    caches
      .open(version)
      .then((cache) =>
        cache.addAll([
          './',
          './style.css',
          './app.js',
          './app.webmanifest',
          './icon.svg',
          './icon-180.png',
          './icon-192.png',
          './icon-512.png',
        ]),
      ),
  ),
)
self.addEventListener('activate', (event) =>
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((k) => k.startsWith('appel-') && k !== version)
            .map((k) => caches.delete(k)),
        ),
      ),
  ),
)
self.addEventListener('fetch', (event) => {
  if (
    event.request.method === 'GET' &&
    new URL(event.request.url).origin === location.origin
  )
    event.respondWith(
      caches
        .open(version)
        .then(
          async (cache) =>
            (await cache.match(event.request)) || fetch(event.request),
        ),
    )
})
