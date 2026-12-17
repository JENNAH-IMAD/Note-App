// One private workspace per instance. This database is independent of studio.db.
import { DatabaseSync } from 'node:sqlite'
import { randomUUID } from 'node:crypto'
import { isAbsolute, join } from 'node:path'
import { mkdirSync } from 'node:fs'

const folder = process.env.STUDIO_DATA
if (
  !folder ||
  !isAbsolute(folder) ||
  !/^[a-f0-9]{64}$/i.test(process.env.STUDIO_CODE || '')
)
  throw Error(
    'Définis STUDIO_DATA (chemin absolu) et STUDIO_CODE (32 octets aléatoires en hexadécimal).',
  )
mkdirSync(folder, { recursive: true, mode: 0o700 })
const db = new DatabaseSync(join(folder, 'appel-partage.sqlite'))
db.exec(`PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS items(
 id TEXT PRIMARY KEY, rev INTEGER NOT NULL, doc TEXT NOT NULL, media BLOB
)`)
const read = db.prepare('SELECT rev,doc FROM items WHERE id=?')
const update = db.prepare(
  'UPDATE items SET doc=?, rev=rev+1 WHERE id=? AND rev=?',
)
const insert = db.prepare('INSERT INTO items VALUES(?,1,?,?)')
const remove = db.prepare('DELETE FROM items WHERE id=? AND rev=?')
const list = db.prepare('SELECT id,rev,doc FROM items ORDER BY rowid DESC')
const playback = db.prepare('SELECT media FROM items WHERE id=?')
const types = new Set([
  'audio/wav',
  'audio/ogg',
  'audio/mp4',
  'audio/webm',
  'video/mp4',
  'video/webm',
])

function checked(item) {
  const row = read.get(item.id)
  if (!row || row.rev !== item.rev) throw Error('conflict')
  return JSON.parse(row.doc)
}
function edit(q) {
  if (q.op === 'batch') {
    if (
      !['trash', 'restore', 'purge'].includes(q.action) ||
      !Array.isArray(q.items)
    )
      throw Error()
    for (const item of q.items) {
      const doc = checked(item)
      if (Boolean(doc.trash) !== (q.action !== 'trash')) throw Error('conflict')
      if (q.action === 'purge') remove.run(item.id, item.rev)
      else
        update.run(
          JSON.stringify({ ...doc, trash: q.action === 'trash' }),
          item.id,
          item.rev,
        )
    }
    return
  }
  if (q.op === 'done') {
    const doc = checked(q)
    if (doc.kind !== 'task' || doc.trash || typeof q.done !== 'boolean')
      throw Error()
    update.run(JSON.stringify({ ...doc, done: q.done }), q.id, q.rev)
    return
  }
  if (
    !['task', 'note'].includes(q.op) ||
    !q.title?.trim() ||
    q.title.length > 250
  )
    throw Error()
  const doc = q.id ? checked(q) : { kind: q.op }
  if (doc.kind !== q.op || doc.trash) throw Error()
  doc.title = q.title.trim()
  doc.body = String(q.body || '')
  doc.date = String(q.date || '').slice(0, 10)
  if (q.id) update.run(JSON.stringify(doc), q.id, q.rev)
  else insert.run(randomUUID(), JSON.stringify(doc), null)
}
export function handle(q, bytes, send, res) {
  if (bytes) {
    if (!types.has(q.mime) || !q.title?.trim() || q.title.length > 250)
      throw Error()
    insert.run(
      randomUUID(),
      JSON.stringify({
        kind: 'meeting',
        title: q.title,
        mime: q.mime,
        playable: true,
        date: new Date().toISOString().slice(0, 10),
      }),
      bytes,
    )
    return send(200, { ok: true })
  }
  if (q.op === 'list')
    return send(200, {
      shared: true,
      rows: list
        .all()
        .map(({ id, rev, doc }) => ({ ...JSON.parse(doc), id, rev })),
    })
  if (q.op === 'play') {
    const doc = checked(q)
    if (!doc.playable || doc.trash) throw Error()
    res.writeHead(200, { 'Content-Type': doc.mime })
    return res.end(playback.get(q.id).media)
  }
  db.exec('BEGIN IMMEDIATE')
  try {
    edit(q)
    db.exec('COMMIT')
  } catch (err) {
    db.exec('ROLLBACK')
    if (err.message === 'conflict')
      return send(409, {
        error:
          'Modification sur un autre appareil. Actualise avant de réessayer.',
      })
    throw err
  }
  send(200, { ok: true })
}
