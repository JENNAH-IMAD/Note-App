// Standard Node only. The Windows app supplies the session secret and owns SQLite.
import http from 'node:http'
import https from 'node:https'
import {
  createReadStream,
  readFileSync,
  writeFileSync,
  renameSync,
  existsSync,
  unlinkSync,
} from 'node:fs'
import { createHash, timingSafeEqual } from 'node:crypto'
import { setTimeout as wait } from 'node:timers/promises'
import { pipeline } from 'node:stream/promises'
import { createWriteStream } from 'node:fs'

const hub = process.argv.includes('--shared') ? await import('./hub.mjs') : null
const code = process.env.STUDIO_CODE
const hash = (s) => createHash('sha256').update(s).digest()
const host = process.env.STUDIO_HOST || '127.0.0.1'
const tls = process.env.STUDIO_CERT && process.env.STUDIO_KEY
if (host !== '127.0.0.1' && !tls) throw Error('HTTPS requis sur le réseau')
const port = Number(process.env.STUDIO_PORT || 48217)
const origin = (tls ? 'https' : 'http') + '://' + host + ':' + port
const pages = new Map(
  Object.entries({
    'index.html': 'text/html',
    'app.webmanifest': 'application/manifest+json',
    'style.css': 'text/css',
    'app.js': 'text/javascript',
    'sw.js': 'text/javascript',
    'icon-180.png': 'image/png',
    'icon-192.png': 'image/png',
    'icon-512.png': 'image/png',
    'icon.svg': 'image/svg+xml',
  }),
)
for (const name of ["01-bouton","02-interrupteur-actif","03-interrupteur-inactif","04-reunion-demarrer","05-reunion-arreter","06-reunion-pause","07-reunion-reprendre","08-reunion-repere","09-note-ajouter","10-note-modifier","11-note-supprimer","12-note-restaurer","13-tache-terminee","14-transcription-prete","15-notification","16-alerte","17-erreur","18-rappel","19-micro-coupe","20-micro-actif","21-capture-ecran","22-capture-supprimee"]) {
  pages.set('sounds/' + name + '.wav', 'audio/wav')
}
let pending = false
// The session code expires and is revoked after repeated wrong attempts.
// The Windows app sees the process exit and reads the reason from the file below.
const ttl = Number(process.env.STUDIO_TTL_MIN || 480) * 60000
const maxFailures = 10
let failures = 0
function revoke(reason) {
  if (!hub)
    try {
      writeFileSync('closed.tmp', reason)
      renameSync('closed.tmp', 'closed')
    } catch {}
  else console.log('Liaison coupée : ' + reason)
  server.close()
  setTimeout(() => process.exit(1), 150).unref()
}
const server = tls
  ? https.createServer({
      cert: readFileSync(process.env.STUDIO_CERT),
      key: readFileSync(process.env.STUDIO_KEY),
    })
  : http.createServer()
server.on('request', async (req, res) => {
  const send = (status, data) => {
    res.writeHead(status, { 'Content-Type': 'application/json' })
    res.end(JSON.stringify(data))
  }
  res.setHeader('Cache-Control', 'no-store')
  res.setHeader('X-Content-Type-Options', 'nosniff')
  res.setHeader(
    'Content-Security-Policy',
    "default-src 'self'; media-src 'self' blob:; img-src 'self' data:; frame-ancestors 'none'; object-src 'none'; base-uri 'none'",
  )
  if (req.headers.host !== host + ':' + port)
    return send(403, { error: 'Adresse incorrecte' })
  const file = req.url === '/' ? 'index.html' : req.url.slice(1)
  if (req.method === 'GET' && pages.has(file)) {
    const type = pages.get(file)
    res.writeHead(200, { 'Content-Type': type.startsWith('audio/') ? type : type + ';charset=utf-8' })
    return res.end(readFileSync(file))
  }
  if (
    req.method !== 'POST' ||
    req.url !== '/api' ||
    req.headers.origin !== origin
  )
    return send(403, { error: 'Accès refusé' })
  if (
    !code ||
    !timingSafeEqual(
      hash(req.headers.authorization || ''),
      hash('Bearer ' + code),
    )
  ) {
    if (!code) return send(401, { error: 'Code incorrect ou expiré.' })
    failures++
    // Slow down guessing, then revoke the code for every client.
    await wait(Math.min(failures * 400, 3000))
    if (failures >= maxFailures) {
      send(429, { error: 'Trop de codes incorrects. Liaison coupée sur le PC.' })
      return revoke('locked')
    }
    return send(401, { error: 'Code incorrect ou expiré.' })
  }
  failures = 0
  if (!hub && pending)
    return send(409, { error: 'Synchronisation en cours, réessaie.' })
  pending = !hub
  try {
    const audio = req.headers['x-format']
    const limit = audio ? (hub ? 64 : 256) * 1024 * 1024 : 256000
    const size = Number(req.headers['content-length'])
    if (!size || size > limit)
      return send(413, { error: 'Fichier vide ou trop volumineux.' })
    if (hub) {
      const chunks = []
      for await (const part of req) chunks.push(part)
      const bytes = Buffer.concat(chunks)
      const q = audio
        ? {
            title: decodeURIComponent(req.headers['x-title']),
            mime: req.headers['x-media-type'],
          }
        : JSON.parse(bytes.toString())
      return hub.handle(q, audio ? bytes : null, send, res)
    }
    let body
    if (audio) {
      if (!['webm', 'ogg', 'mp4', 'wav', 'm4a'].includes(audio)) throw Error()
      await pipeline(req, createWriteStream('upload', { flags: 'wx' }))
      body = JSON.stringify({
        op: 'audio',
        ext: audio,
        title: decodeURIComponent(req.headers['x-title']),
      })
    } else {
      const chunks = []
      for await (const part of req) chunks.push(part)
      body = Buffer.concat(chunks).toString()
      if (JSON.parse(body).op === 'audio') throw Error()
    }
    writeFileSync('in.tmp', body)
    renameSync('in.tmp', 'request')
    for (let i = 0; i < 600; i++) {
      if (existsSync('response')) {
        const reply = JSON.parse(readFileSync('response', 'utf8'))
        unlinkSync('response')
        if (reply.stream) {
          res.setHeader('Content-Type', reply.mime)
          res.setHeader('Cache-Control', 'no-store, private')
          await pipeline(createReadStream(reply.stream), res)
          return
        }
        return send(reply.error ? 400 : 200, reply)
      }
      await wait(50)
    }
    send(504, {
      error:
        'Le Studio ne répond plus. Vérifie la bibliothèque avant de réessayer.',
    })
    // An abandoned reply must never be returned to another request.
    server.close()
    setTimeout(() => process.exit(1), 150).unref()
  } catch {
    if (!res.headersSent) send(400, { error: 'Requête invalide.' })
  } finally {
    if (!hub && code && existsSync('upload')) unlinkSync('upload')
    pending = false
  }
})
server.listen(port, host, () => {
  if (code && !hub) {
    writeFileSync('address', origin)
    renameSync('address', 'ready')
  } else console.log(origin)
})
if (code && !hub) {
  if (ttl > 0) setTimeout(() => revoke('expired'), ttl).unref()
  process.stdin.resume()
  process.stdin.on('end', () => process.exit())
}
