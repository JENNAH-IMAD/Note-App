// Start a standalone private workspace without changing the shell environment.
import { randomBytes } from 'node:crypto'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isIP } from 'node:net'

const [host, cert, key] = process.argv.slice(2)
if (
  host &&
  (!cert ||
    !key ||
    !/^[a-z0-9.-]+$/.test(host) ||
    (isIP(host) && host === '0.0.0.0'))
)
  throw Error(
    'Utilise node start.mjs nom-prive chemin-certificat.pem chemin-cle.pem ou node start.mjs pour ce PC uniquement.',
  )
process.chdir(fileURLToPath(new URL('.', import.meta.url)))
Object.assign(process.env, {
  STUDIO_HOST: host || '127.0.0.1',
  STUDIO_CERT: cert || '',
  STUDIO_KEY: key || '',
  STUDIO_DATA:
    process.env.STUDIO_DATA || join(homedir(), '.appel-studio', 'partage'),
  STUDIO_CODE: randomBytes(32).toString('hex'),
})
process.argv.push('--shared')
await import('./server.mjs')
console.log(
  'Code confidentiel de la session (accès complet)\n' + process.env.STUDIO_CODE,
)
console.log('Ctrl+C pour arrêter le service et révoquer ce code.')
