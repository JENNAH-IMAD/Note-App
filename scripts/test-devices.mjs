import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { mkdtempSync } from 'node:fs'
import { resolve } from 'node:path'
import { createRequire } from 'node:module'
const pw = createRequire(import.meta.url)(
  process.env.PLAYWRIGHT_PATH || 'playwright-core',
)
let code
const base = 'http://127.0.0.1:48438'
const server = spawn(process.execPath, ['start.mjs'], {
  cwd: resolve('mobile'),
  windowsHide: true,
  env: {
    ...process.env,
    STUDIO_HOST: '127.0.0.1',
    STUDIO_PORT: '48438',
    STUDIO_KEY: '',
    STUDIO_CERT: '',
    STUDIO_DATA: mkdtempSync(resolve('target/devices-')),
  },
})
const browsers = []
const post = (data, extra = {}) =>
  fetch(base + '/api', {
    method: 'POST',
    body: Buffer.isBuffer(data) ? data : JSON.stringify(data),
    headers: { Origin: base, Authorization: 'Bearer ' + code, ...extra },
  })
const timeout = setTimeout(() => {
  server.kill()
  process.exit(1)
}, 43000)
try {
  await new Promise((ok, fail) => {
    let output = ''
    server.stdout.on('data', (chunk) => {
      output += chunk
      code = output.match(/[a-f0-9]{64}/)?.[0]
      if (code && output.includes(base)) ok()
    })
    server.once('exit', () => fail(Error('Serveur indisponible')))
  })
  const manifest = await (await fetch(base + '/app.webmanifest')).json()
  assert.equal(manifest.icons.length, 2)
  for (const n of [180, 192, 512]) {
    const bytes = Buffer.from(
      await (await fetch(base + '/icon-' + n + '.png')).arrayBuffer(),
    )
    assert.equal(bytes.readUInt32BE(16), n)
  }
  async function device(engine, name) {
    const b = await pw[engine].launch({ headless: true, timeout: 10000 })
    browsers.push(b)
    const p = await b.newPage(
      name ? pw.devices[name] : { viewport: { width: 1280, height: 800 } },
    )
    p.setDefaultTimeout(9000)
    await p.goto(base)
    await p.waitForSelector('.empty')
    await p.click('#install')
    await p.waitForSelector('dialog[open]')
    await p.click('#cancel')
    await p.click('#link')
    await p.getByLabel('Code privé').fill(code)
    await p.click('#submit')
    await p.getByText(/Espace partagé/).waitFor()
    return p
  }
  const pc = await device('chromium')
  await pc.click('#add')
  await pc.getByLabel('Titre').fill('Projet Atlas')
  await pc.click('#submit')
  await pc.waitForSelector('article')
  const iphone = await device('webkit', 'iPhone 13')
  const android = await device('chromium', 'Pixel 5')
  for (const page of [iphone, android]) {
    await page.click('article .row')
    await page.getByLabel('Titre').fill('Point Casablanca')
  }
  await iphone.click('#submit')
  await iphone.getByText('Point Casablanca').waitFor()
  await android.click('#submit')
  await android.getByText(/Modification sur un autre/).waitFor()
  await android.click('#cancel')
  await pc.getByText('Point Casablanca').waitFor()
  await iphone.screenshot({ path: 'target/mobile-test/iphone.png' })
  await android.getByText('Point Casablanca').waitFor()
  await android.screenshot({ path: 'target/mobile-test/android.png' })
  const audio = Buffer.alloc(88)
  assert.equal(
    (
      await post(audio, {
        'X-Format': 'wav',
        'X-Title': 'Test',
        'X-Media-Type': 'audio/wav',
      })
    ).status,
    200,
  )
  const rows = (await (await post({ op: 'list' })).json()).rows
  const file = rows.find((r) => r.kind === 'meeting')
  assert.deepEqual(
    Buffer.from(await (await post({ ...file, op: 'play' })).arrayBuffer()),
    audio,
  )
  const group = rows.map(({ id, rev }) => ({ id, rev }))
  assert.equal(
    (await post({ op: 'batch', action: 'purge', items: group })).status,
    409,
  )
  assert.equal(
    (await post({ op: 'batch', action: 'trash', items: group })).status,
    200,
  )
  assert.equal(
    (
      await post({
        op: 'batch',
        action: 'purge',
        items: group.map((i) => ({ ...i, rev: i.rev + 1 })),
      })
    ).status,
    200,
  )
  assert.equal((await (await post({ op: 'list' })).json()).rows.length, 0)
  console.log('Desktop, iPhone, Android, conflits, fichier et corbeille OK')
} finally {
  await Promise.all(browsers.map((b) => b.close()))
  server.kill()
  clearTimeout(timeout)
}
