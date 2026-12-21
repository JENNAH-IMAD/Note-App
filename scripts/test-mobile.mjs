import { createRequire } from 'node:module'
import { spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { mkdirSync } from 'node:fs'
import { join } from 'node:path'
import assert from 'node:assert/strict'
const require = createRequire(import.meta.url)
const pw = require(
  process.env.PLAYWRIGHT_PATH ||
    join(
      process.env.APPDATA,
      'npm/node_modules/@playwright/cli/node_modules/playwright',
    ),
)
const root = fileURLToPath(new URL('../', import.meta.url)),
  out = join(root, 'target', 'mobile-test')
mkdirSync(out, { recursive: true })
const server = spawn(process.execPath, ['server.mjs'], {
  cwd: join(root, 'mobile'),
  windowsHide: true,
  env: {
    ...process.env,
    STUDIO_HOST: '127.0.0.1',
    STUDIO_PORT: '48427',
    STUDIO_CODE: '',
    STUDIO_KEY: '',
    STUDIO_CERT: '',
  },
})
const watchdog = setTimeout(() => {
  console.error('Délai du test dépassé')
  server.kill()
  process.exit(1)
}, 45000)
watchdog.unref()
const base = 'http://127.0.0.1:48427'
try {
  await new Promise((resolve, reject) => {
    server.stdout.once('data', resolve)
    server.once('exit', () => reject(Error('Port indisponible')))
  })
  for (const engine of ['chromium', 'webkit']) {
    if (process.env.ENGINE && engine !== process.env.ENGINE) continue
    console.log(engine, 'starting')
    const browser = await pw[engine].launch({
      timeout: 12000,
      executablePath: process.env[engine.toUpperCase() + '_EXE'],
      headless: true,
      args:
        engine === 'chromium'
          ? [
              '--use-fake-device-for-media-stream',
              '--use-fake-ui-for-media-stream',
            ]
          : [],
    })
    try {
      const p = await browser.newPage({ viewport: { width: 390, height: 844 } })
      p.setDefaultTimeout(6500)
      const errors = []
      p.on('pageerror', (e) => errors.push(String(e)))
      const click = (s) => p.locator(s).click()
      await p.goto(base, { waitUntil: 'domcontentloaded' })
      console.log(engine, 'loaded')
      await p.waitForSelector('.empty')
      const cue = await p.request.get(base + '/sounds/04-reunion-demarrer.wav')
      assert.equal(cue.status(), 200)
      assert.equal(cue.headers()['content-type'], 'audio/wav')
      assert.equal((await cue.body()).subarray(0, 4).toString(), 'RIFF')
      await click('#sounds')
      assert.equal(await p.locator('#sounds').getAttribute('aria-pressed'), 'false')
      await p.reload()
      assert.equal(await p.locator('#sounds').getAttribute('aria-pressed'), 'false')
      await click('#sounds')
      if (engine === 'chromium')
        await p.waitForFunction(async () =>
          Boolean((await navigator.serviceWorker.getRegistration())?.active),
        )
      await p.reload()
      await p.waitForSelector('.empty')
      for (const title of ['Point hebdomadaire', 'Plan de projet']) {
        await click('#add')
        await p.getByRole('heading', { name: 'Nouvelle note' }).waitFor()
        await p.getByLabel('Titre').fill(title)
        await p
          .getByLabel('Contenu')
          .fill('Préparer la présentation et revoir les délais.')
        await click('#submit')
        await p.getByText(title, { exact: false }).first().waitFor()
      }
      await p.screenshot({ path: join(out, engine + '-notes.png') })
      await p.locator('#find').fill('HEBDOMADAIRE')
      assert.equal(await p.locator('article').count(), 1)
      await click('article .row')
      await p.getByLabel('Titre').fill('Point hebdomadaire modifié')
      await click('#submit')
      await p.getByText('Point hebdomadaire modifié').waitFor()
      await p.locator('#find').fill('')
      assert.equal(await p.locator('article').count(), 2)
      await click('#select')
      await p.getByText('Tout sélectionner').click()
      await click('#actions .danger')
      await click('#submit')
      await p.waitForSelector('.empty')
      await click('[data-section=trash]')
      assert.equal(await p.locator('article').count(), 2)
      await p.locator('[aria-label=Restaurer]').first().click()
      await click('#submit')
      await p.waitForFunction(
        () => document.querySelectorAll('article').length === 1,
      )
      await click('#select')
      await p.getByText('Tout sélectionner').click()
      await click('#actions .danger')
      await click('#submit')
      await p.waitForSelector('.empty')
      await click('[data-section=task]')
      await click('#add')
      await p.getByLabel('Titre').fill('Confirmer le devis')
      await click('#submit')
      await click('[aria-label="Changer le statut"]')
      await p.getByText('Terminée').waitFor()
      if (engine === 'chromium') await p.context().setOffline(true)
      await p.reload()
      await p.waitForSelector('article')
      if (engine === 'chromium') await p.context().setOffline(false)
      for (const width of [320, 390, 780, 1280]) {
        await p.setViewportSize({ width, height: 760 })
        assert(
          await p.evaluate(
            () => document.documentElement.scrollWidth <= innerWidth,
          ),
        )
      }
      await click('#theme')
      await p.screenshot({ path: join(out, engine + '-desktop.png') })
      await p.setViewportSize({ width: 390, height: 844 })
      await click('[data-section=meeting]')
      if (engine === 'chromium') {
        await p.evaluate(() => {
          window.captureCues = []
          const play = HTMLMediaElement.prototype.play
          HTMLMediaElement.prototype.play = function () {
            if (this.src.includes('/sounds/')) window.captureCues.push(this.src)
            return play.call(this)
          }
        })
        await click('#record')
        await click('#submit')
        await p.waitForSelector('#capture.on')
        await p.screenshot({
          path: join(out, 'island.png'),
          animations: 'disabled',
        })
        assert.equal(
          await p.locator('#island').getAttribute('aria-expanded'),
          'false',
        )
        await click('#island')
        await p.waitForFunction(
          () => document.querySelector('#controls').offsetWidth === 170,
        )
        await p.setViewportSize({ width: 320, height: 700 })
        const rect = await p.locator('#capture').boundingBox()
        assert(rect.x >= 0 && rect.x + rect.width <= 320)
        await p.setViewportSize({ width: 390, height: 844 })
        await click('#pause')
        await p.waitForSelector('#capture.paused')
        assert.equal(await p.evaluate(() => window.captureCues.some((url) => url.endsWith('06-reunion-pause.wav'))), false)
        p.once('dialog', (dialog) => dialog.accept())
        await click('#capture-sounds')
        assert.equal(await p.locator('#capture-sounds').getAttribute('aria-pressed'), 'true')
        await click('#island')
        await click('#pause')
        await p.waitForFunction(() => window.captureCues.some((url) => url.endsWith('07-reunion-reprendre.wav')))
        await p.waitForFunction(
          () => document.querySelector('#time').textContent !== '00:00',
        )
        await p.screenshot({ path: join(out, 'capture.png') })
        await click('#stop')
        await p.waitForSelector('audio')
        await click('#submit')
        await p.waitForSelector('article')
        // Supply video from a blank canvas and audio from a synthetic oscillator.
        await p.evaluate(() => {
          navigator.mediaDevices.getDisplayMedia = async () => {
            const canvas = document.createElement('canvas')
            const ctx = canvas.getContext('2d')
            const display = canvas.captureStream(12)
            const ac = new AudioContext()
            const tone = ac.createOscillator()
            const out = ac.createMediaStreamDestination()
            tone.connect(out)
            tone.start()
            display.addTrack(out.stream.getAudioTracks()[0])
            const tick = setInterval(() => {
              if (display.active) ctx.fillRect(0, 0, 100, 100)
              else {
                clearInterval(tick)
                ac.close()
              }
            }, 80)
            return display
          }
        })
        await click('#record')
        await p.getByLabel(/Partager aussi/).check()
        await click('#submit')
        await click('#island')
        await p.waitForFunction(
          () => document.querySelector('#time').textContent !== '00:00',
        )
        await click('#stop')
        await p.waitForSelector('video')
        await p.waitForFunction(
          () => document.querySelector('video').videoWidth > 0,
        )
        await click('#submit')
        await p.waitForFunction(
          () => document.querySelectorAll('article').length === 2,
        )
      }
      await click('#link')
      await p.getByLabel('Code privé').fill('invalide')
      await click('#submit')
      await p.getByText('Code incorrect ou expiré.').waitFor()
      assert.deepEqual(errors, [])
      console.log(engine, 'OK')
    } finally {
      await browser.close()
    }
  }
} finally {
  server.kill()
}
