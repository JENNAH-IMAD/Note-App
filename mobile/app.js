'use strict'
const $ = (selector) => document.querySelector(selector)
const icons = {
  note: 'M5 3h10l4 4v14H5ZM9 11h6M9 15h6M14 3v5h5',
  task: 'M4 4h16v16H4ZM8 12l3 3 5-6',
  meeting: 'M3 10v4M7 6v12M11 3v18M15 8v8M19 5v14M23 10v4',
  trash: 'M3 6h18M6 6l1 15h10l1-15M9 6V3h6v3M10 10v7M14 10v7',
  sun: 'M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1 1M18 18l1 1M19 5l-1 1M6 18l-1 1',
  box: 'M4 4h16v16H4Z',
  tick: 'M4 12l6 6L20 6',
  restore: 'M3 4v7h7M3 11a9 9 0 1 1 2 7',
}
function icon(name) {
  const ns = 'http://www.w3.org/2000/svg',
    svg = document.createElementNS(ns, 'svg'),
    p = document.createElementNS(ns, 'path')
  for (const [k, v] of Object.entries({
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    'stroke-width': '1.8',
    'stroke-linecap': 'round',
    'stroke-linejoin': 'round',
    'aria-hidden': 'true',
  }))
    svg.setAttribute(k, v)
  p.setAttribute('d', icons[name])
  svg.append(p)
  return svg
}
function el(tag, text = '', css = '') {
  const node = document.createElement(tag)
  node.textContent = text
  node.className = css
  return node
}
function button(label, action, symbol, css = '') {
  const b = el('button', symbol ? '' : label, css)
  b.type = 'button'
  b.setAttribute('aria-label', label)
  if (symbol) b.append(icon(symbol))
  b.onclick = () =>
    Promise.resolve()
      .then(action)
      .catch((err) => notice(err.message))
  return b
}
const names = {
  note: ['Mes notes', 'Nouvelle note', 'Rassemble tes idées et tes décisions.'],
  task: [
    'Mes tâches',
    'Ajouter',
    'Organise tes prochaines actions par échéance.',
  ],
  meeting: [
    'Réunions',
    'Importer',
    'Enregistre une réunion ou importe un fichier audio.',
  ],
  trash: ['Corbeille', '', 'Les éléments supprimés apparaîtront ici.'],
}
let section = 'note',
  rows = [],
  selected = new Set(),
  selecting = false,
  code = '',
  shared = false,
  timer,
  url,
  submit,
  rec,
  pausedAt,
  start,
  interval
const dialog = $('dialog'),
  fields = $('#fields')
const store = new Promise((resolve, reject) => {
  const open = indexedDB.open('appel-studio', 1)
  open.onupgradeneeded = () =>
    open.result.createObjectStore('items', { keyPath: 'id' })
  open.onsuccess = () => resolve(open.result)
  open.onerror = () => reject(open.error)
})
async function local(fn) {
  const db = await store
  return new Promise((resolve, reject) => {
    const tx = db.transaction('items', 'readwrite'),
      items = tx.objectStore('items')
    const result = fn(items)
    tx.oncomplete = () => resolve(result?.result)
    tx.onabort = () => reject(tx.error || Error('Stockage indisponible'))
  })
}
let activeSound
const soundSetting = $('#sounds')
function updateSoundSetting() {
  const enabled = localStorage.getItem('appel.sounds') !== 'off'
  soundSetting.textContent = enabled ? 'Sons activés' : 'Sons désactivés'
  soundSetting.setAttribute('aria-pressed', String(enabled))
}
function stopSound() {
  activeSound?.pause()
  activeSound = undefined
}
async function sound(id, wait = false, control = false) {
  if ((rec && !(control && localStorage.getItem('appel.captureSounds') === 'on')) ||
      localStorage.getItem('appel.sounds') === 'off') return
  stopSound()
  const player = new Audio('./sounds/' + id + '.wav')
  activeSound = player
  try {
    const completed = new Promise((resolve) => {
      player.addEventListener('ended', resolve, { once: true })
      player.addEventListener('pause', resolve, { once: true })
    })
    await player.play()
    if (wait) await completed
  } catch {
    // Browser policies and missing audio output must not affect the action.
  } finally {
    if (wait && activeSound === player) stopSound()
  }
}
soundSetting.onclick = () => {
  const enabled = localStorage.getItem('appel.sounds') !== 'off'
  localStorage.setItem('appel.sounds', enabled ? 'off' : 'on')
  if (enabled) stopSound()
  else void sound('02-interrupteur-actif')
  updateSoundSetting()
}
updateSoundSetting()
const captureSoundSetting = $('#capture-sounds')
function updateCaptureSoundSetting() {
  captureSoundSetting.setAttribute('aria-pressed', String(localStorage.getItem('appel.captureSounds') === 'on'))
}
captureSoundSetting.onclick = () => {
  const enabled = localStorage.getItem('appel.captureSounds') === 'on'
  if (!enabled && !window.confirm('Activer les sons pendant la capture ? Ils peuvent être audibles dans le fichier de réunion.')) return
  localStorage.setItem('appel.captureSounds', enabled ? 'off' : 'on')
  if (enabled && rec) stopSound()
  updateCaptureSoundSetting()
}
updateCaptureSoundSetting()

function notice(message) {
  if (dialog.open) {
    $('#error').textContent = message
    return
  }
  clearTimeout(timer)
  $('#toast').textContent = message
  timer = setTimeout(() => ($('#toast').textContent = ''), 4500)
}
async function api(data, blob, secret = code) {
  const headers = { Authorization: 'Bearer ' + secret }
  if (blob) {
    headers['X-Media-Type'] = blob.type
      .split(';')[0]
      .replace('audio/x-wav', 'audio/wav')
      .replace('audio/x-m4a', 'audio/mp4')
    headers['X-Title'] = encodeURIComponent(data.title)
    headers['X-Format'] = blob.type.includes('ogg')
      ? 'ogg'
      : blob.type.includes('wav')
        ? 'wav'
        : blob.type.startsWith('video/mp4')
          ? 'mp4'
          : /mp4|m4a/.test(blob.type)
            ? 'm4a'
            : 'webm'
  }
  const response = await fetch('/api', {
    method: 'POST',
    headers,
    body: blob || JSON.stringify(data),
  })
  if (data.op === 'play' && response.ok) return response.blob()
  if (response.status === 413)
    throw Error(
      'Fichier trop volumineux. Limite de 64 Mio sur l’espace partagé et 256 Mio sur le PC.',
    )
  const reply = await response.json()
  if (!response.ok) throw Error(reply.error || 'Connexion indisponible.')
  return reply
}
async function refresh() {
  const previous = code
  const fresh = previous
    ? (await api({ op: 'list' })).rows
    : await local((items) => items.getAll())
  if (previous !== code) return
  rows = fresh
  render()
}
function modal(title, action, callback) {
  fields.replaceChildren()
  $('#form h2').textContent = title
  $('#error').textContent = ''
  $('#submit').textContent = action
  $('#submit').className = action === 'Supprimer' ? 'danger' : 'accent'
  submit = callback
  dialog.showModal()
}
function input(label, value = '', type = 'text') {
  const control = el(type === 'area' ? 'textarea' : 'input')
  if (type !== 'area') control.type = type
  control.value = value || ''
  control.setAttribute('aria-label', label)
  control.dir = 'auto'
  if (type === 'text') control.maxLength = 250
  const wrap = el('label', label)
  wrap.append(control)
  fields.append(wrap)
  return control
}
$('#form').onsubmit = async (e) => {
  e.preventDefault()
  if ($('#submit').disabled) return
  $('#submit').disabled = true
  try {
    await submit()
    dialog.close()
    await refresh()
  } catch (err) {
    void sound('17-erreur')
    notice(err.message)
  } finally {
    $('#submit').disabled = false
  }
}
$('#cancel').onclick = () => dialog.close()
dialog.onclose = () => {
  if (url) URL.revokeObjectURL(url)
  url = null
  fields.replaceChildren()
}
async function save(item) {
  if (code) await api({ op: item.kind, ...item })
  else
    await local((items) =>
      items.put({
        ...item,
        id: item.id ?? crypto.randomUUID(),
        updated: Date.now(),
      }),
    )
}
function edit(item = { kind: section }) {
  if (item.kind === 'meeting' || item.editable === false) {
    modal(item.title, 'Fermer', () => {})
    if (code && item.playable) {
      const load = button('Lire l’enregistrement', async () => {
        load.disabled = true
        load.textContent = 'Chargement…'
        try {
          const blob = await api({ op: 'play', id: item.id, rev: item.rev })
          if (!load.isConnected || !dialog.open) return
          const media = el(blob.type.startsWith('video/') ? 'video' : 'audio')
          media.controls = true
          media.src = url = URL.createObjectURL(blob)
          media.onerror = () =>
            notice('Lecture indisponible dans ce navigateur.')
          load.replaceWith(media)
          media.play().catch(() => {})
        } finally {
          load.disabled = false
          load.textContent = 'Lire l’enregistrement'
        }
      })
      fields.append(load)
    }
    if (item.blob) {
      const media = el(item.blob.type.startsWith('video/') ? 'video' : 'audio')
      media.controls = true
      media.src = url = URL.createObjectURL(item.blob)
      fields.append(media)
      const a = el('a', 'Télécharger le fichier')
      a.href = url
      a.download =
        item.title +
        '.' +
        (item.blob.type.includes('mp4')
          ? 'mp4'
          : item.blob.type.includes('ogg')
            ? 'ogg'
            : item.blob.type.includes('wav')
              ? 'wav'
              : 'webm')
      fields.append(a)
    }
    fields.append(
      el(
        'pre',
        item.body || item.state || 'Audio enregistré sur cet appareil.',
      ),
    )
    return
  }
  if (item.kind === 'task' && code && !shared && item.id) return toggle(item)
  modal(
    item.id != null
      ? 'Modifier'
      : item.kind === 'task'
        ? 'Nouvelle tâche'
        : 'Nouvelle note',
    'Enregistrer',
    async () => {
      if (!title.value.trim()) throw Error('Indique un titre.')
      await save({
        ...item,
        title: title.value.trim(),
        body: body?.value || '',
        date: date?.value || '',
      })
      void sound(item.id != null ? '10-note-modifier' : '09-note-ajouter')
    },
  )
  const title = input('Titre', item.title)
  title.required = true
  const body = item.kind === 'note' ? input('Contenu', item.body, 'area') : null
  const date =
    item.kind === 'task' ? input('Échéance', item.date, 'date') : null
  title.focus()
}
async function toggle(item) {
  if (code)
    await api({ op: 'done', id: item.id, rev: item.rev, done: !item.done })
  else await save({ ...item, done: !item.done })
  void sound(item.done ? '03-interrupteur-inactif' : '13-tache-terminee')
  await refresh()
}
function change(items, op) {
  if (op === 'delete') void sound('16-alerte')
  const permanent = section === 'trash' && op === 'delete'
  modal(
    permanent
      ? 'Supprimer définitivement ?'
      : op === 'restore'
        ? 'Restaurer la sélection ?'
        : 'Déplacer dans la corbeille ?',
    op === 'restore' ? 'Restaurer' : 'Supprimer',
    async () => {
      if (shared)
        await api({
          op: 'batch',
          action: permanent ? 'purge' : op === 'restore' ? 'restore' : 'trash',
          items: items.map(({ id, rev }) => ({ id, rev })),
        })
      else if (code) {
        await api({ op: 'trash', id: items[0].id, rev: items[0].rev })
      } else
        await local((db) => {
          for (const i of items)
            permanent
              ? db.delete(i.id)
              : db.put({ ...i, trash: op !== 'restore' })
        })
      reset()
      void sound(op === 'restore' ? '12-note-restaurer' : '11-note-supprimer')
    },
  )
  fields.append(
    el(
      'p',
      items.length +
        ' élément(s)' +
        (permanent ? ' · Cette action est irréversible.' : ''),
    ),
  )
}
function reset() {
  selecting = false
  selected.clear()
}
function go(next) {
  if (next !== section) void sound('01-bouton')
  section = next
  reset()
  $('#find').value = ''
  render()
}
function render() {
  const [heading, create, empty] = names[section]
  $('h1').textContent = heading
  $('#add').textContent = create
  $('#add').hidden = !create
  $('#link').textContent = code ? 'Déconnecter' : 'Connexion'
  $('#scope').textContent = shared
    ? 'Espace partagé · synchronisé'
    : code
      ? 'Bibliothèque du PC · connexion privée'
      : 'Sur cet appareil · stockage local'
  document.querySelectorAll('nav button').forEach((b) => {
    b.hidden = !!code && !shared && b.dataset.section === 'trash'
    b.setAttribute(
      'aria-current',
      b.dataset.section === section ? 'page' : 'false',
    )
  })
  const query = $('#find').value.trim().toLowerCase()
  const data = rows.filter(
    (i) =>
      (section === 'trash' ? i.trash : !i.trash && i.kind === section) &&
      [i.title, i.body].join(' ').toLowerCase().includes(query),
  )
  if (!code)
    data.sort((a, b) =>
      section === 'task'
        ? Number(!!a.done) - Number(!!b.done) ||
          (a.date || '9999').localeCompare(b.date || '9999')
        : b.updated - a.updated,
    )
  const actions = $('#actions'),
    list = $('#list')
  actions.replaceChildren()
  list.replaceChildren()
  $('#select').hidden = !data.length || (!!code && !shared)
  $('#select').textContent = selecting ? 'Annuler' : 'Sélectionner'
  if (selecting && (!code || shared)) {
    const group = data.filter((i) => selected.has(i.id)),
      all = group.length === data.length
    actions.append(
      button(all ? 'Désélectionner' : 'Tout sélectionner', () => {
        selected = new Set(all ? [] : data.map((i) => i.id))
        render()
      }),
      el('small', group.length + ' / ' + data.length),
    )
    if (group.length) {
      if (section === 'trash')
        actions.append(button('Restaurer', () => change(group, 'restore')))
      actions.append(
        button('Supprimer', () => change(group, 'delete'), null, 'danger'),
      )
    }
  }
  for (const item of data) {
    const row = el('article')
    const choose = () => {
      if (selected.has(item.id)) selected.delete(item.id)
      else selected.add(item.id)
      render()
    }
    if (selecting)
      row.append(
        button(
          'Sélectionner ' + item.title,
          choose,
          selected.has(item.id) ? 'task' : 'box',
        ),
      )
    else if (section === 'task')
      row.append(
        button(
          'Changer le statut',
          () => toggle(item),
          item.done ? 'task' : 'box',
        ),
      )
    const line = button(
      item.title,
      selecting
        ? choose
        : section === 'trash'
          ? () => change([item], 'restore')
          : () => edit(item),
      item.kind === 'task' ? null : item.kind,
      'row',
    )
    if (item.kind === 'task') line.replaceChildren()
    const info = el('span', item.title)
    info.dir = 'auto'
    info.append(
      el(
        'small',
        item.kind === 'task'
          ? item.done
            ? 'Terminée'
            : item.date || 'À faire'
          : item.state || item.body || item.date || 'Sans contenu',
      ),
    )
    line.append(info)
    row.append(line)
    if (!selecting && (!code || shared || section === 'note')) {
      if (section === 'trash')
        row.append(
          button('Restaurer', () => change([item], 'restore'), 'restore'),
        )
      row.append(
        button(
          'Supprimer ' + item.title,
          () => change([item], 'delete'),
          'trash',
        ),
      )
    }
    if (!code && item.blob && !item.trash)
      row.append(button('Envoyer', () => connect(item)))
    list.append(row)
  }
  if (!data.length) {
    const box = el('div', '', 'empty')
    box.append(
      icon(section),
      el(
        'h2',
        query
          ? 'Aucun résultat'
          : section === 'trash'
            ? 'Corbeille vide'
            : 'Pour commencer',
      ),
      el('p', query ? 'Essaie un autre mot.' : empty),
    )
    if (!query && section === 'meeting' && rec) {
      box.querySelector('h2').textContent =
        rec.state === 'paused' ? 'En pause' : 'Enregistrement en cours'
      box.querySelector('p').textContent =
        'Touche le chrono en haut pour mettre en pause, reprendre ou arrêter.'
    }
    list.append(box)
  }
}
function connect(item) {
  modal(
    item ? 'Envoyer' : 'Connexion',
    item ? 'Envoyer' : 'Connexion',
    async () => {
      const secret = token.value.trim()
      if (item) {
        await api({ title: item.title }, item.blob, secret)
        return
      }
      const result = await api({ op: 'list' }, null, secret)
      shared = !!result.shared
      code = secret
      rows = result.rows
      go('note')
    },
  )
  fields.append(
    el(
      'p',
      'Saisis le code de ton espace partagé ou de la liaison activée dans les réglages du Studio Windows. Les données locales restent séparées.',
    ),
  )
  const token = input('Code privé', '', 'password')
  token.required = true
}
$('#link').onclick = () => {
  if (rec) return notice('Termine la capture avant de changer de bibliothèque.')
  if (code) {
    code = ''
    shared = false
    rows = []
    go('note')
    refresh().catch((e) => notice(e.message))
  } else connect()
}
function keepRecording(blob) {
  modal(
    'Enregistrement terminé',
    code ? 'Envoyer' : 'Enregistrer',
    async () => {
      if (!title.value.trim()) throw Error('Indique un titre.')
      const data = {
        kind: 'meeting',
        title: title.value.trim(),
        date: new Date().toLocaleDateString('fr-FR'),
      }
      if (code) await api(data, blob)
      else await save({ ...data, blob })
      go('meeting')
    },
  )
  const title = input(
    'Titre',
    'Réunion du ' + new Date().toLocaleString('fr-FR'),
  )
  title.required = true
  fields.append(
    el(
      'p',
      shared
        ? 'Envoi vers ton espace partagé, jusqu’à 64 Mio.'
        : code
          ? 'Le PC lancera la transcription si Whisper est prêt.'
          : 'Tu pourras envoyer cet audio au PC pour le transcrire.',
    ),
  )
  const audio = el(blob.type.startsWith('video/') ? 'video' : 'audio')
  audio.controls = true
  audio.src = url = URL.createObjectURL(blob)
  fields.append(audio)
  const download = el('a', 'Télécharger une copie')
  download.href = url
  download.download =
    'Appel-Studio.' +
    (blob.type.includes('mp4')
      ? 'mp4'
      : blob.type.includes('ogg')
        ? 'ogg'
        : blob.type.includes('wav')
          ? 'wav'
          : 'webm')
  fields.append(download)
}
function showControls(expanded) {
  $('#capture').classList.toggle('open', expanded)
  $('#island').setAttribute('aria-expanded', String(expanded))
  $('#controls').inert = !expanded
}
$('#island').onclick = () =>
  showControls(!$('#capture').classList.contains('open'))
document.addEventListener('pointerdown', (e) => {
  if (rec && !e.target.closest('#capture')) showControls(false)
})
async function begin(screen, includeMic) {
  let stream, mixer
  const sources = []
  function release() {
    sources.forEach((s) => s.getTracks().forEach((t) => t.stop()))
    stream?.getTracks().forEach((t) => t.stop())
    mixer?.close().catch(() => {})
  }
  try {
    if (!navigator.mediaDevices || !window.MediaRecorder)
      throw Error('Capture indisponible. Utilise HTTPS ou importe un audio.')
    stream = screen
      ? await navigator.mediaDevices.getDisplayMedia({
          video: true,
          audio: true,
        })
      : await navigator.mediaDevices.getUserMedia({ audio: true })
    sources.push(stream)
    if (screen && includeMic) {
      const mic = await navigator.mediaDevices.getUserMedia({ audio: true })
      sources.push(mic)
      if (stream.getAudioTracks().length === 0) {
        stream = new MediaStream([
          ...stream.getVideoTracks(),
          ...mic.getAudioTracks(),
        ])
        notice(
          'Le navigateur partage uniquement l’image. Le micro reste actif.',
        )
      } else {
        mixer = new AudioContext()
        await mixer.resume()
        const output = mixer.createMediaStreamDestination()
        for (const source of sources)
          mixer.createMediaStreamSource(source).connect(output)
        stream = new MediaStream([
          ...stream.getVideoTracks(),
          ...output.stream.getAudioTracks(),
        ])
      }
    }
    if (!stream.getAudioTracks().length)
      throw Error('Active le partage du son ou le microphone pour transcrire.')
    await Promise.race([
      sound('04-reunion-demarrer', true),
      new Promise((resolve) => setTimeout(resolve, 600)),
    ])
    stopSound()
    const chunks = []
    rec = new MediaRecorder(stream)
    rec.ondataavailable = (e) => {
      if (e.data.size) chunks.push(e.data)
    }
    rec.onstop = () => {
      const type = rec.mimeType.split(';')[0] || chunks[0]?.type || 'audio/webm'
      clearInterval(interval)
      release()
      rec = null
      $('#capture').className = ''
      $('#record').hidden = false
      render()
      if (!chunks.length) return notice('Aucun son capturé.')
      void sound('05-reunion-arreter')
      const review = () => keepRecording(new Blob(chunks, { type }))
      if (dialog.open) dialog.addEventListener('close', review, { once: true })
      else review()
    }
    stream.getTracks().forEach(
      (t) =>
        (t.onended = () => {
          if (rec?.state === 'recording' || rec?.state === 'paused') rec.stop()
        }),
    )
    rec.start(1000)
    start = Date.now()
    pausedAt = 0
    $('#capture').className = 'on'
    showControls(false)
    render()
    $('#record').hidden = true
    $('#time').textContent = '00:00'
    $('#pause').textContent = 'Pause'
    interval = setInterval(() => {
      const s = Math.floor(((pausedAt || Date.now()) - start) / 1000)
      $('#time').textContent = [Math.floor(s / 60), s % 60]
        .map((n) => String(n).padStart(2, '0'))
        .join(':')
    }, 500)
  } catch (e) {
    release()
    rec = null
    throw e
  }
}
function record() {
  if (rec) return
  modal('Démarrer la capture ?', 'Démarrer', () =>
    begin(screen?.checked, mic?.checked),
  )
  fields.append(
    el(
      'p',
      'Microphone de cet appareil. Obtiens l’accord des participants et garde cette fenêtre ouverte.',
    ),
  )
  const screen = navigator.mediaDevices?.getDisplayMedia
    ? input('Partager aussi l’écran et son audio si disponible', '', 'checkbox')
    : null
  const mic = screen
    ? input('Inclure le microphone avec l’écran', '', 'checkbox')
    : null
  if (mic) {
    mic.checked = true
    mic.parentElement.hidden = true
    screen.onchange = () => {
      mic.parentElement.hidden = !screen.checked
    }
    mic.onchange = () => void sound(mic.checked ? '02-interrupteur-actif' : '03-interrupteur-inactif')
  }
}
$('#record').onclick = record
$('#pause').onclick = () => {
  if (rec.state === 'recording') {
    rec.pause()
    pausedAt = Date.now()
    void sound('06-reunion-pause', false, true)
    $('#pause').textContent = 'Reprendre'
  } else if (rec.state === 'paused') {
    rec.resume()
    start += Date.now() - pausedAt
    pausedAt = 0
    void sound('07-reunion-reprendre', false, true)
    $('#pause').textContent = 'Pause'
  }
  $('#capture').classList.toggle('paused', !!pausedAt)
  render()
}
$('#stop').onclick = () => {
  if (rec && rec.state !== 'inactive') rec.stop()
}
$('#add').onclick = () => {
  if (section !== 'meeting') return edit()
  const f = el('input')
  f.type = 'file'
  f.accept = 'audio/webm,audio/mp4,audio/ogg,audio/wav,video/mp4,video/webm'
  f.onchange = () => {
    if (f.files[0]) {
      if (
        !/^(audio|video)\/(webm|mp4|ogg|wav|x-wav|x-m4a)$/.test(f.files[0].type)
      )
        return notice('Utilise un fichier WAV, M4A, OGG, MP4 ou WebM.')
      keepRecording(f.files[0])
    }
  }
  f.click()
}
$('#select').onclick = () => {
  selecting = !selecting
  selected.clear()
  render()
}
$('#find').oninput = () => {
  selected.clear()
  render()
}
$('#theme').append(icon('sun'))
$('#theme').onclick = () =>
  (localStorage.theme = document.documentElement.classList.toggle('light')
    ? 'light'
    : 'dark')
document.documentElement.classList.toggle(
  'light',
  localStorage.theme === 'light',
)
document.querySelectorAll('nav button').forEach((b) => {
  b.prepend(icon(b.dataset.section))
  b.onclick = () => go(b.dataset.section)
})
setInterval(() => {
  if (code && !dialog.open && !document.hidden && !rec && !selecting)
    refresh().catch((e) => notice(e.message))
}, 5000)
let installPrompt
const install = $('#install')
install.hidden =
  matchMedia('(display-mode: standalone)').matches || !!navigator.standalone
window.addEventListener('beforeinstallprompt', (e) => {
  e.preventDefault()
  installPrompt = e
})
window.addEventListener('appinstalled', () => {
  install.hidden = true
})
install.onclick = async () => {
  if (installPrompt) {
    const prompt = installPrompt
    installPrompt = null
    await prompt.prompt()
    return
  }
  modal('Installer Appel Studio', 'Fermer', () => {})
  for (const message of [
    'iPhone et iPad · Dans Safari, ouvre Partager puis Sur l’écran d’accueil. Active Ouvrir comme app web si proposé.',
    'Android · Dans Chrome, ouvre le menu puis Ajouter à l’écran d’accueil et Installer.',
    'Ordinateur · Dans Chrome ou Edge, utilise l’icône d’installation dans la barre d’adresse si disponible.',
    'Pour retrouver tes données sur tes appareils, utilise la même adresse HTTPS et le même code. La bibliothèque locale reste sur cet appareil.',
  ])
    fields.append(el('p', message))
}
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && code && !selecting && !dialog.open && !rec)
    refresh().catch((e) => notice(e.message))
})
window.onbeforeunload = (e) => {
  if (rec) {
    e.preventDefault()
    e.returnValue = ''
  }
}
if ('serviceWorker' in navigator)
  navigator.serviceWorker.register('./sw.js').catch(() => {})
refresh().catch((e) => notice(e.message))
