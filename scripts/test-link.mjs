// Run only from hidden_native_windows against its ephemeral SQLite library.
import assert from 'node:assert/strict'
const origin = process.env.LINK_ORIGIN
assert.equal(origin, 'http://127.0.0.1:48429')
const headers = {
  Origin: origin,
  Authorization: 'Bearer ' + process.env.LINK_CODE,
}
const post = (data, extra = {}) =>
  fetch(origin + '/api', {
    method: 'POST',
    headers: { ...headers, ...extra },
    body: Buffer.isBuffer(data) ? data : JSON.stringify(data),
    signal: AbortSignal.timeout(5000),
  })
assert.equal((await post({}, { Authorization: 'Bearer invalid' })).status, 401)
assert.equal(
  (await post({}, { Origin: 'https://example.invalid' })).status,
  403,
)
assert.equal((await post({ op: 'audio', ext: 'wav' })).status, 400)
assert.equal(
  (await post({ op: 'note', title: 'Essai mobile', body: 'مرحبا' })).status,
  200,
)

const { rows } = await (await post({ op: 'list' })).json()
assert(rows.some((row) => row.title === 'Essai mobile' && row.body === 'مرحبا'))
assert.equal(
  (await post(Buffer.alloc(64), { 'X-Format': 'wav', 'X-Title': 'Essai' }))
    .status,
  200,
)
const updated = await (await post({ op: 'list' })).json()
const meeting = updated.rows.find(
  (row) => row.kind === 'meeting' && row.title === 'Essai',
)
const file = await post({ op: 'play', id: meeting.id })
assert.equal(file.headers.get('content-type'), 'audio/wav')
assert.deepEqual(Buffer.from(await file.arrayBuffer()), Buffer.alloc(64))
assert.equal(
  (await post({ op: 'play', id: 'unknown', path: 'studio.db' })).status,
  400,
)
