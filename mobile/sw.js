const version = 'appel-121-sound-pack-3'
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
          './sounds/01-bouton.wav',
          './sounds/02-interrupteur-actif.wav',
          './sounds/03-interrupteur-inactif.wav',
          './sounds/04-reunion-demarrer.wav',
          './sounds/05-reunion-arreter.wav',
          './sounds/06-reunion-pause.wav',
          './sounds/07-reunion-reprendre.wav',
          './sounds/08-reunion-repere.wav',
          './sounds/09-note-ajouter.wav',
          './sounds/10-note-modifier.wav',
          './sounds/11-note-supprimer.wav',
          './sounds/12-note-restaurer.wav',
          './sounds/13-tache-terminee.wav',
          './sounds/14-transcription-prete.wav',
          './sounds/15-notification.wav',
          './sounds/16-alerte.wav',
          './sounds/17-erreur.wav',
          './sounds/18-rappel.wav',
          './sounds/19-micro-coupe.wav',
          './sounds/20-micro-actif.wav',
          './sounds/21-capture-ecran.wav',
          './sounds/22-capture-supprimee.wav',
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
