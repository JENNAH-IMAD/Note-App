'use strict';
// NoteAI — site produit : animations, commandes vocales, téléchargements
// et aperçu interactif (données fictives, aucun accès au micro).
(() => {
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let audio;
  function sound(id) {
    // Same switch as the site around it: silent unless the visitor turned sounds on.
    try { if (localStorage.getItem('noteai.site.sound') !== 'on') return; } catch { return; }
    audio?.pause();
    audio = new Audio('./sounds/' + id + '.wav');
    void audio.play().catch(() => {});
  }
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
  const icon = (n, cls = '') => `<svg class="i ${cls}" aria-hidden="true"><use href="#i-${n}"/></svg>`;
  const two = (n) => String(n).padStart(2, '0');
  const clock = (ms) => {
    const s = Math.max(0, Math.floor(ms / 1000));
    return s >= 3600 ? `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}` : `${two(Math.floor(s / 60))}:${two(s % 60)}`;
  };
  const minutes = (s) => (s >= 3600 ? `${Math.floor(s / 3600)} h ${two(Math.floor(s / 60) % 60)}` : `${Math.max(1, Math.round(s / 60))} min`);

  // Commandes reconnues par le Studio Windows (même liste que src/platform/voice.rs).
  const ACTIONS = {
    start: ['mic', 'Démarre une capture audio'],
    screen: ['screen', 'Démarre une capture avec l’écran'],
    pause: ['pause', 'Met la capture en pause'],
    resume: ['play', 'Reprend la capture'],
    marker: ['flag', 'Ajoute un repère à cet instant'],
    stop: ['stop', 'Arrête et sauvegarde la réunion'],
    save: ['check', 'Sauvegarde, ou lance une capture'],
    cancel: ['trash', 'Supprime la capture, après confirmation'],
    note: ['note', 'Ouvre une nouvelle note'],
  };
  const LANGS = {
    fr: { name: 'Français', dir: 'ltr', wake: 'NoteAI', cmds: {
      start: 'lance une réunion', screen: 'lance une réunion avec l’écran', pause: 'pause', resume: 'reprends',
      marker: 'ajoute un repère', stop: 'arrête la réunion', save: 'enregistre la réunion', cancel: 'annule la réunion', note: 'nouvelle note' } },
    en: { name: 'English', dir: 'ltr', wake: 'Note AI', cmds: {
      start: 'start a meeting', screen: 'start a meeting with screen', pause: 'pause the meeting', resume: 'resume',
      marker: 'add a marker', stop: 'stop the meeting', save: 'save the meeting', cancel: 'cancel the meeting', note: 'new note' } },
    ar: { name: 'العربية', dir: 'rtl', wake: 'نوت إي آي', cmds: {
      start: 'ابدأ الاجتماع', screen: 'ابدأ الاجتماع مع الشاشة', pause: 'توقف مؤقتًا', resume: 'تابع',
      marker: 'ضع علامة', stop: 'أنهِ الاجتماع', save: 'احفظ الاجتماع', cancel: 'ألغِ الاجتماع', note: 'ملاحظة جديدة' } },
    ma: { name: 'الدارجة', dir: 'rtl', wake: 'نوت إي آي', cmds: {
      start: 'بدا الريونيون', screen: 'بدا مع الشاشة', pause: 'وقف شوية', resume: 'كمل',
      marker: 'دير علامة', stop: 'سالي الريونيون', save: 'سجل الريونيون', cancel: 'لغي الريونيون', note: 'نوطة جديدة' },
      latin: { start: 'bda r-réunion', screen: 'bda m3a chacha', pause: 'wqef chwiya', resume: 'kemmel', marker: 'dir 3alama',
        stop: 'sali r-réunion', save: 'sejjel r-réunion', cancel: 'lghi r-réunion', note: 'nouta jdida' } },
  };

  // ═════════════ Aperçu interactif ═════════════
  const stage = $('#stage'), scaler = $('#scaler'), speakBar = $('#speak');
  if (!stage) return;

  const today = new Date();
  const longDay = today.toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' });
  const SCRIPT = [
    ['Nadia', 'Bonjour à tous, on commence par le point sur le lancement d’Atlas.'],
    ['Karim', 'Les maquettes sont prêtes, il reste la page de tarifs.'],
    ['Nadia', 'Parfait. Karim, tu peux envoyer le devis au client avant vendredi ?'],
    ['Karim', 'Oui, je m’en occupe demain matin.'],
    ['Sofia', 'Je prépare la démonstration pour mardi.'],
    ['Nadia', 'On fixe la prochaine réunion à jeudi, dix heures.'],
  ];
  const S = {
    device: innerWidth < 760 ? 'phone' : 'desk',
    theme: 'light', page: 'home', mpage: 'home', open: null, sub: 'sum', filter: 'all',
    rec: null, count: 0, opts: { mic: true, pc: true, screen: false, countdown: true, voice: true, silence: true },
    sheet: false, island: false, voiceCard: true, modal: null, voiceLang: 'fr', hearing: null,
    play: null, seq: 100, selTop: null,
    tasks: [
      { id: 1, t: 'Envoyer le devis au client', due: 'Aujourd’hui', late: false, done: false, from: 'Lancement Atlas' },
      { id: 2, t: 'Vérifier les dates avec Karim', due: 'Jeudi', late: false, done: false },
      { id: 3, t: 'Relancer le fournisseur', due: 'Hier', late: true, done: false },
      { id: 4, t: 'Écrire le brief', due: 'Lundi', late: false, done: true },
    ],
    notes: [
      { id: 1, t: 'Point hebdomadaire', b: 'Valider le budget et confirmer la date de présentation avec Nadia.', c: 'iris', w: 'Il y a 12 min' },
      { id: 2, t: 'Idées produit', b: 'Mode hors ligne, partage rapide, résumé automatique après chaque appel.', c: 'mint', w: 'Hier' },
      { id: 3, t: 'Courses du bureau', b: 'Café, carnets, piles pour le micro.', c: 'peach', w: 'Lundi' },
      { id: 4, t: 'Formation Darija', b: 'Tester les commandes vocales en darija avec l’équipe.', c: 'sky', w: 'Lundi' },
    ],
    meetings: [
      { id: 1, t: 'Lancement Atlas', w: 'Aujourd’hui · 14:19', dur: 754, screen: false, lines: SCRIPT, marks: [['04:12', 'Décision budget']],
        sum: 'Maquettes validées. Il reste la page de tarifs. Démonstration client mardi, prochaine réunion jeudi à 10 h.',
        dec: ['Prochaine réunion jeudi à 10 h', 'Démonstration client mardi'], todo: [['Envoyer le devis au client', 'Karim', 'vendredi'], ['Préparer la démonstration', 'Sofia', 'mardi']] },
      { id: 2, t: 'Démonstration client', w: 'Hier · 10:02', dur: 312, screen: true, lines: SCRIPT.slice(0, 3), marks: [],
        sum: 'Présentation du parcours d’inscription. Le client demande un export PDF des comptes rendus.',
        dec: ['Ajouter l’export PDF à la feuille de route'], todo: [['Chiffrer l’export PDF', 'Karim', 'lundi']] },
      { id: 3, t: 'Point budget', w: 'Lundi · 09:30', dur: 2840, screen: false, lines: SCRIPT.slice(2, 5), marks: [['12:40', 'Validation']],
        sum: 'Budget du trimestre validé, avec une réserve pour les tests utilisateurs.',
        dec: ['Budget validé'], todo: [['Envoyer le budget signé', 'Nadia', 'mercredi']] },
    ],
  };
  const T = () => S.tasks.filter((t) => !t.done);
  let lastRender = '';

  // ── barre « Simuler une commande vocale »
  function speakHTML() {
    const L = LANGS[S.voiceLang];
    const langs = Object.entries(LANGS).map(([k, l]) => `<button type="button" data-lang="${k}" aria-pressed="${k === S.voiceLang}" ${l.dir === 'rtl' ? 'lang="ar"' : ''}>${l.name}</button>`).join('');
    const chips = ['start', 'screen', 'pause', 'resume', 'marker', 'stop', 'cancel', 'note'].map((code) =>
      `<button type="button" data-say="${code}">« <bdi ${L.dir === 'rtl' ? 'lang="ar"' : ''}>${esc(L.wake)}${L.dir === 'rtl' ? '، ' : ', '}${esc(L.cmds[code])}</bdi> »</button>`).join('');
    return `<span>${icon('mic')}Simuler la voix</span><span class="langs" role="group" aria-label="Langue">${langs}</span>${chips}`;
  }
  speakBar.innerHTML = speakHTML();
  speakBar.addEventListener('click', (e) => {
    const lang = e.target.closest('[data-lang]');
    if (lang) { S.voiceLang = lang.dataset.lang; speakBar.innerHTML = speakHTML(); return; }
    const say = e.target.closest('[data-say]');
    if (say) hear(say.dataset.say);
  });

  // ── barre d'outils : appareil et thème
  $$('[data-device]').forEach((b) => b.addEventListener('click', () => { S.device = b.dataset.device; sync(); render(true); }));
  $$('[data-theme]').forEach((b) => b.addEventListener('click', () => { S.theme = b.dataset.theme; sync(); render(true); }));
  function sync() {
    $$('[data-device]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.device === S.device)));
    $$('[data-theme]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.theme === S.theme)));
  }
  sync();

  // ── éléments communs
  const bars = (n, cls = 'bars') => `<span class="${cls}">${'<i></i>'.repeat(n)}</span>`;
  const elapsed = () => (S.rec ? S.rec.acc + (S.rec.paused ? 0 : performance.now() - S.rec.t0) : 0);
  const sources = () => [S.opts.mic && 'micro', S.opts.pc && 'son du PC', (S.rec ? S.rec.screen : S.opts.screen) && 'écran'].filter(Boolean).join(' · ');
  const meetRow = (m, act = 'open') => `<button class="item hit" data-a="${act}" data-v="${m.id}"><span class="thumb ${m.screen ? 'vid' : ''}">${icon(m.screen ? 'screen' : 'wave')}</span><span class="grow"><span class="t" style="display:block">${esc(m.t)}</span><span class="s">${esc(m.w)} · ${minutes(m.dur)}</span></span>${m.fresh ? '<span class="pilltag iris">Nouveau</span>' : ''}</button>`;
  const taskRow = (t) => `<div class="item ${t.done ? 'done-t' : ''}"><span class="tick ${t.done ? 'done' : ''}" role="checkbox" tabindex="0" aria-checked="${t.done}" aria-label="${esc(t.t)}" data-a="task" data-v="${t.id}"></span><span class="grow"><span class="t" style="display:block">${esc(t.t)}</span>${t.from ? `<span class="s">Extrait de « ${esc(t.from)} »</span>` : ''}</span>${t.due ? `<span class="pilltag ${t.late && !t.done ? 'late' : t.done ? 'ok' : ''}">${esc(t.due)}</span>` : ''}</div>`;

  // ═════ Ordinateur
  const SIDE = [['home', 'home', 'Accueil'], ['capture', 'mic', 'Capture'], ['meetings', 'wave', 'Réunions'], ['tasks', 'tasks', 'Tâches'], ['notes', 'note', 'Notes'], null, ['settings', 'gear', 'Réglages']];
  function deskHTML() {
    const cur = S.page === 'meeting' ? 'meetings' : S.page;
    const counts = { meetings: S.meetings.length, tasks: T().length, notes: S.notes.length };
    const side = SIDE.map((r) => r ? `<button class="row ${cur === r[0] ? 'on' : ''}" data-a="go" data-v="${r[0]}" ${cur === r[0] ? 'aria-current="page"' : ''}>${icon(r[1])}${r[2]}${counts[r[0]] ? `<span class="n">${counts[r[0]]}</span>` : ''}</button>` : '<div class="grp">Outils</div>').join('');
    return `<div class="laptop"><div class="laptop-lid"><div class="app desk-app ${S.theme}" role="application" aria-label="Aperçu de l’app Windows">
      <div class="tb"><svg class="mark" aria-hidden="true"><use href="#i-logo"/></svg><b>NoteAI</b><div class="search">${icon('search')}Rechercher dans NoteAI<kbd>Ctrl K</kbd></div><div class="wc" aria-hidden="true"><i></i><i></i><i></i></div></div>
      <div class="d-body">
        <nav class="side" aria-label="Pages"><span class="sel" style="top:${S.selTop ?? 14}px"></span><div class="grp" style="margin-top:2px">NoteAI</div>${side}
          <div class="listen"><i></i><span>${S.opts.voice ? 'À l’écoute · dis <b>« NoteAI »</b>' : 'Commandes vocales désactivées'}</span></div></nav>
        <section class="d-main"><div class="page-in">${deskPage()}</div></section>
      </div>
      <div class="a-island" data-a="isl"></div>
      <div class="a-toast" role="status" aria-live="polite"></div>
      ${modalHTML()}
    </div></div><div class="laptop-base" aria-hidden="true"></div></div>`;
  }
  function deskPage() {
    switch (S.page) {
      case 'capture': return capturePage();
      case 'meetings': return `<div class="head"><div><h1>Réunions</h1><div class="sub">${S.meetings.length} enregistrements · transcription locale</div></div><div class="right"><button class="a-btn ink" data-a="go" data-v="capture">${icon('mic')}Nouvelle capture</button></div></div>
        <div class="card list">${S.meetings.map((m) => meetRow(m)).join('')}</div>`;
      case 'meeting': return meetingPage(false);
      case 'tasks': {
        const shown = S.tasks.filter((t) => S.filter === 'all' || (S.filter === 'open' ? !t.done : t.late && !t.done));
        return `<div class="head"><div><h1>Tâches</h1><div class="sub">${T().length} à faire · ${S.tasks.filter((t) => t.late && !t.done).length} en retard</div></div><div class="right"><div class="filters">${[['all', 'Toutes'], ['open', 'À faire'], ['late', 'En retard']].map(([k, l]) => `<button class="${S.filter === k ? 'on' : ''}" data-a="filter" data-v="${k}">${l}</button>`).join('')}</div></div></div>
          <div class="addrow"><input id="new-task" placeholder="Nouvelle tâche, puis Entrée" aria-label="Nouvelle tâche"><button class="a-btn ink" data-a="addtask">${icon('plus')}Ajouter</button></div>
          <div class="card list">${shown.length ? shown.map(taskRow).join('') : '<p class="dim" style="padding:14px">Rien ici.</p>'}</div>`;
      }
      case 'notes': return `<div class="head"><div><h1>Notes</h1><div class="sub">${S.notes.length} notes · recherche dans tout le texte</div></div><div class="right"><button class="a-btn ink" data-a="newnote">${icon('plus')}Nouvelle note</button></div></div>
        <div class="notes">${S.notes.map(noteCard).join('')}<button class="card ncard new hit" data-a="newnote">${icon('plus')}Nouvelle note</button></div>`;
      case 'settings': return settingsPage();
      default: return homePage();
    }
  }
  const noteCard = (n) => `<button class="card ncard hit" data-a="note" data-v="${n.id}"><span class="t">${esc(n.t)}</span><span class="b">${esc(n.b)}</span><span class="w"><span class="sw c-${n.c}"></span>${esc(n.w)}</span></button>`;
  function homePage() {
    const late = S.tasks.filter((t) => t.late && !t.done).length;
    const mins = Math.round(S.meetings.reduce((a, m) => a + m.dur, 0) / 60);
    const kpi = (v, l, ic, alert) => `<div class="card kpi ${alert ? 'alert' : ''}"><div class="v" data-count="${v}">${v}</div><div class="l">${icon(ic)}${l}</div></div>`;
    return `<div class="head"><div><h1>${today.getHours() < 18 ? 'Bonjour' : 'Bonsoir'}</h1><div class="sub">${longDay} · ${T().length} tâches à faire</div></div><div class="right"><button class="a-btn" data-a="newnote">${icon('plus')}Note</button><button class="a-btn ink" data-a="go" data-v="capture">${icon('mic')}Nouvelle capture</button></div></div>
      ${S.voiceCard ? `<div class="voicecard"><span class="orbit">${icon('mic')}</span><div><b>Dis « NoteAI, lance une réunion »</b><span class="dim">Puis « pause », « ajoute un repère », « arrête la réunion »… en 4 langues.</span></div><div class="right"><button class="a-btn" data-a="later">Plus tard</button><button class="a-btn iris" data-a="trysay">Essayer</button></div></div>` : ''}
      <div class="kpis">${kpi(S.meetings.length, 'Réunions', 'wave')}${kpi(T().length, 'À faire', 'tasks')}${kpi(late, 'En retard', 'cal', late > 0)}${kpi(mins, 'Minutes transcrites', 'spark')}</div>
      <div class="cols"><div class="card list"><div class="lh"><h2>Prochaines tâches</h2><span class="more" data-a="go" data-v="tasks" role="button" tabindex="0">Tout voir</span></div>${T().slice(0, 4).map(taskRow).join('') || '<p class="dim" style="padding:10px">Tout est fait.</p>'}</div>
      <div class="card list"><div class="lh"><h2>Dernières réunions</h2><span class="more" data-a="go" data-v="meetings" role="button" tabindex="0">Tout voir</span></div>${S.meetings.slice(0, 4).map((m) => meetRow(m)).join('')}</div></div>`;
  }
  function capturePage() {
    const r = S.rec;
    const lines = r ? SCRIPT.slice(0, r.shown) : [];
    const state = S.count ? `Démarrage dans ${S.count}…` : r ? (r.paused ? 'En pause · dis « reprends » ou touche Reprendre' : `Enregistrement · ${sources()}`) : 'Prête · touche le bouton ou dis « NoteAI, lance une réunion »';
    const src = (k, ic, l) => `<button class="src ${S.opts[k] ? 'on' : ''}" data-a="src" data-v="${k}" aria-pressed="${S.opts[k]}" ${r ? 'aria-disabled="true"' : ''}>${icon(ic)}${l}</button>`;
    const opt = (k, l, d) => `<div class="opt"><span class="grow"><b>${l}</b><small>${d}</small></span><span class="switch ${S.opts[k] ? 'on' : ''}" role="switch" tabindex="0" aria-checked="${S.opts[k]}" aria-label="${l}" data-a="opt" data-v="${k}"></span></div>`;
    return `<div class="head"><div><h1>Capture</h1><div class="sub">${esc(state)}</div></div></div>
      <div class="capture">
        <div class="card cap-main">
          <div class="srcs">${src('mic', 'mic', 'Micro')}${src('pc', 'sound', 'Son du PC')}${src('screen', 'screen', 'Écran')}</div>
          <button class="recbtn ${r ? 'live' : ''}" data-a="rec" aria-label="${r ? 'Arrêter et enregistrer' : 'Démarrer la capture'}"><span></span></button>
          <div class="big-time" data-clock>${S.count ? S.count : clock(elapsed())}</div>
          <div class="cap-state">${r ? (r.paused ? 'En pause' : esc(sources())) : 'Micro et son du PC par défaut'}</div>
          <div class="wave ${!r || r.paused ? 'paused' : ''}" data-wave>${'<i></i>'.repeat(56)}</div>
          ${r ? `<div class="cap-actions"><button class="a-btn" data-a="pause">${icon(r.paused ? 'play' : 'pause')}${r.paused ? 'Reprendre' : 'Pause'}</button><button class="a-btn" data-a="marker">${icon('flag')}Repère</button><button class="a-btn ink" data-a="stop">${icon('stop')}Arrêter et enregistrer</button><button class="a-btn red" data-a="del">${icon('trash')}Supprimer</button></div>` : ''}
        </div>
        <div>
          <div class="card opts">${opt('countdown', 'Décompte 3-2-1', 'Avant chaque capture')}${opt('voice', 'Commandes vocales', '« NoteAI » + la commande')}${opt('silence', 'Arrêt sur silence', 'Sauvegarde après 10 min sans voix')}</div>
          <div class="card live"><div class="lh"><h2>Transcription en direct</h2><span class="pilltag iris badge">Whisper · local</span></div>
            <div data-lines>${lines.length ? lines.map(([w, s], k) => `<div class="tline"><b>${clock(k * 2800 + 2000)}</b><span><span class="who">${w}</span>${esc(s)}</span></div>`).join('') : '<p class="dim" style="margin:0">Le texte apparaît ici pendant la capture.</p>'}
            ${r ? r.marks.map(([t, l]) => `<div class="mk">${icon('flag')}${t} · ${esc(l)}</div>`).join('') : ''}</div></div>
        </div>
      </div>`;
  }
  function meetingPage(phone) {
    const m = S.meetings.find((x) => x.id === S.open) || S.meetings[0];
    const p = S.play && S.play.id === m.id ? S.play : null;
    const pos = p ? Math.min(1, p.pos) : 0;
    const track = Array.from({ length: phone ? 34 : 70 }, (_, k) => {
      const h = 18 + Math.round(70 * Math.abs(Math.sin(k * 0.7 + m.id) * Math.sin(k * 0.23 + 1)));
      return `<i class="${k / (phone ? 34 : 70) < pos ? 'p' : ''}" style="height:${h}%;background-position:${Math.round((k / 70) * 100)}% 0"></i>`;
    }).join('');
    const tab = (k, l) => `<button class="${S.sub === k ? 'on' : ''}" data-a="sub" data-v="${k}">${l}</button>`;
    let body = '';
    if (S.sub === 'text') body = m.lines.map(([w, s], k) => `<div class="tline"><b>${clock(k * 9000 + 2000)}</b><span><span class="who">${w}</span>${esc(s)}</span></div>`).join('') + m.marks.map(([t, l]) => `<div class="mk">${icon('flag')}${t} · ${esc(l)}</div>`).join('');
    else if (S.sub === 'todo') body = m.todo.map(([t, who, d]) => `<div class="item"><span class="tick"></span><span class="grow"><span class="t" style="display:block">${esc(t)}</span><span class="s">${esc(who)} · ${esc(d)}</span></span><span class="pilltag iris">Ajoutée aux tâches</span></div>`).join('');
    else body = `<h3>Résumé</h3><p>${esc(m.sum)}</p><h3>Décisions</h3><ul>${m.dec.map((d) => `<li>${esc(d)}</li>`).join('')}</ul><h3>Repères</h3><p>${m.marks.length ? m.marks.map(([t, l]) => `${t} · ${esc(l)}`).join(' — ') : 'Aucun repère.'}</p>`;
    return `${phone ? `<span class="m-back" data-a="mback" role="button" tabindex="0">${icon('arrow')}Réunions</span>` : `<div class="head"><div><span class="m-back" data-a="go" data-v="meetings" role="button" tabindex="0">${icon('arrow')}Réunions</span>`}
      <${phone ? 'div class="m-title" style="font-size:24px;margin:2px 0"' : 'h1'}>${esc(m.t)}</${phone ? 'div' : 'h1'}><div class="${phone ? 'dim' : 'sub'}">${esc(m.w)} · ${minutes(m.dur)} · ${m.screen ? 'écran et son' : 'audio'}</div>${phone ? '' : `</div><div class="right"><button class="a-btn" data-a="export">${icon('download')}Exporter</button></div></div>`}
      <div class="player"><span class="pb" data-a="play" data-v="${m.id}" role="button" tabindex="0" aria-label="${p && p.on ? 'Pause' : 'Lecture'}">${icon(p && p.on ? 'pause' : 'play')}</span><span class="track">${track}</span><span class="tt">${clock(pos * m.dur * 1000)} / ${clock(m.dur * 1000)}</span></div>
      <div class="subtabs">${tab('sum', 'Compte rendu')}${tab('text', 'Transcription')}${tab('todo', 'Tâches')}</div>
      <div class="card sumcard">${body}</div>`;
  }
  function settingsPage() {
    const opt = (k, l, d) => `<div class="opt"><span class="grow"><b>${l}</b><small>${d}</small></span><span class="switch ${S.opts[k] ? 'on' : ''}" role="switch" tabindex="0" aria-checked="${S.opts[k]}" aria-label="${l}" data-a="opt" data-v="${k}"></span></div>`;
    return `<div class="head"><div><h1>Réglages</h1><div class="sub">Tout reste sur ce PC</div></div></div>
      <div class="prefs">
        <div class="card">${opt('voice', 'Lancement à la voix', 'Dis « NoteAI » pour ouvrir NoteAI et le piloter')}
          <div class="opt"><span class="grow"><b>Langues des commandes</b><small>Français et anglais avec Windows, arabe et darija avec Whisper</small></span><span class="langchips"><span>FR</span><span>EN</span><span lang="ar">العربية</span><span lang="ar">الدارجة</span></span></div>
          <div class="opt"><span class="status-ok"><i></i>${S.opts.voice ? 'À l’écoute · « NoteAI » reconnu à 14:18 (92 %)' : 'Écoute arrêtée'}</span></div></div>
        <div class="card">${opt('countdown', 'Décompte 3-2-1', 'Laisse le temps d’annuler avant de capturer')}${opt('silence', 'Arrêt sur silence', 'Sauvegarde automatique après 10 minutes sans voix')}</div>
        <div class="card"><div class="opt"><span class="grow"><b>Thème</b><small>Clair, sombre ou comme Windows</small></span><span class="filters">${[['light', 'Clair'], ['dark', 'Sombre']].map(([k, l]) => `<button class="${S.theme === k ? 'on' : ''}" data-a="theme" data-v="${k}">${l}</button>`).join('')}</span></div></div>
      </div>`;
  }
  function modalHTML() {
    const md = S.modal;
    if (!md) return '';
    if (md.kind === 'del') return `<div class="a-modal" data-a="backdrop"><div class="dlg" role="alertdialog" aria-modal="true" aria-labelledby="dlg-t"><h3 id="dlg-t">Supprimer cette capture ?</h3><p>L’audio, la vidéo et les repères de cette session seront effacés. La capture reste en pause pendant la question.</p><div class="row"><button class="a-btn" data-a="close">Garder</button><button class="a-btn red" data-a="confirmdel">${icon('trash')}Supprimer</button></div></div></div>`;
    if (md.kind === 'task') return `<div class="a-modal" data-a="backdrop"><div class="dlg" role="dialog" aria-modal="true" aria-labelledby="dlg-t"><h3 id="dlg-t">Nouvelle tâche</h3><input id="task-t" placeholder="Ce qu’il faut faire" aria-label="Tâche"><div class="row"><button class="a-btn" data-a="close">Annuler</button><button class="a-btn ink" data-a="savetask">Ajouter</button></div></div></div>`;
    const n = S.notes.find((x) => x.id === md.id) || { t: '', b: '' };
    return `<div class="a-modal" data-a="backdrop"><div class="dlg" role="dialog" aria-modal="true" aria-labelledby="dlg-t"><h3 id="dlg-t">${md.id ? 'Modifier la note' : 'Nouvelle note'}</h3><input id="note-t" value="${esc(n.t)}" placeholder="Titre" aria-label="Titre"><textarea id="note-b" placeholder="Écris ici…" aria-label="Texte">${esc(n.b)}</textarea><div class="row"><button class="a-btn" data-a="close">Annuler</button><button class="a-btn ink" data-a="savenote">Enregistrer</button></div></div></div>`;
  }

  // ═════ Téléphone
  const MTABS = [['home', 'home', 'Accueil'], ['notes', 'note', 'Notes'], ['tasks', 'tasks', 'Tâches'], ['meetings', 'wave', 'Réunions']];
  function phoneHTML() {
    const hhmm = `${today.getHours()}:${two(today.getMinutes())}`;
    return `<div class="phone"><div class="app ${S.theme}" role="application" aria-label="Aperçu de l’app mobile">
      <div class="m-status"><span>${hhmm}</span><span class="ic" aria-hidden="true"><i></i><i></i><i></i><i></i><span class="bat"></span></span></div>
      <div class="di" data-a="di" aria-label="Île dynamique"></div>
      <div class="m-body page-in">${phonePage()}</div>
      <div class="m-nav">${!S.rec && !S.count && S.mpage !== 'home' && S.mpage !== 'meeting' ? `<div class="recbar" data-a="msheet" role="button" tabindex="0"><span></span>Enregistrer</div>` : ''}
        <div class="tabs-m" role="tablist">${MTABS.map(([k, ic, l]) => `<button class="${S.mpage === k || (k === 'meetings' && S.mpage === 'meeting') ? 'on' : ''}" data-a="mgo" data-v="${k}" role="tab" aria-selected="${S.mpage === k}">${icon(ic)}${l}</button>`).join('')}</div></div>
      ${S.sheet ? sheetHTML() : ''}
      <div class="a-toast" role="status" aria-live="polite" style="bottom:140px"></div>
      ${modalHTML()}
    </div></div>`;
  }
  function phonePage() {
    switch (S.mpage) {
      case 'notes': return `<div class="m-title">Mes notes<span class="add" data-a="newnote" role="button" tabindex="0" aria-label="Nouvelle note">${icon('plus')}</span></div><div class="m-search">${icon('search')}Rechercher</div><div class="m-notes">${S.notes.map(noteCard).join('')}</div>`;
      case 'tasks': return `<div class="m-title">Mes tâches<span class="add" data-a="newtask" role="button" tabindex="0" aria-label="Nouvelle tâche">${icon('plus')}</span></div><div class="m-search">${icon('search')}Rechercher</div><div class="card" style="padding:6px">${S.tasks.map(taskRow).join('')}</div>`;
      case 'meetings': return `<div class="m-title">Mes réunions</div><div class="m-search">${icon('search')}Rechercher</div>${S.meetings.map((m) => `<button class="card m-row hit" data-a="mopen" data-v="${m.id}" style="width:100%"><span class="thumb ${m.screen ? 'vid' : ''}">${icon(m.screen ? 'screen' : 'wave')}</span><span class="grow"><span class="t" style="display:block">${esc(m.t)}</span><span class="s">${esc(m.w)} · ${minutes(m.dur)}</span></span><span class="mplay">${icon('play')}</span></button>`).join('')}`;
      case 'meeting': return `<div class="m-detail">${meetingPage(true)}</div>`;
      default: {
        const late = S.tasks.filter((t) => t.late && !t.done).length;
        return `<div class="m-top"><svg class="mark" aria-hidden="true" style="width:24px;height:24px"><use href="#i-logo"/></svg><b>NoteAI</b><span class="who">${icon('spark')}Transcription</span></div>
          <p class="m-hello">${today.getHours() < 18 ? 'Bonjour' : 'Bonsoir'}</p><div class="dim">${longDay}</div>
          <div class="m-rec" data-a="msheet" role="button" tabindex="0"><div class="mic"><span></span></div><b>Enregistrer</b><small>Micro ou écran · décompte 3-2-1</small><span class="go">${icon('arrow')}</span></div>
          <div class="m-quick"><div class="card hit" data-a="newnote" role="button" tabindex="0">${icon('note')}<b>Nouvelle note</b><small>Idées et listes</small></div><div class="card hit" data-a="mgo" data-v="tasks" role="button" tabindex="0">${icon('tasks')}<b>Nouvelle tâche</b><small>Avec une échéance</small></div></div>
          <div class="m-counts"><div class="card"><div class="v">${T().length}</div><div class="l">À faire</div></div><div class="card"><div class="v">1</div><div class="l">Aujourd’hui</div></div><div class="card"><div class="v" style="${late ? 'color:#e5484d' : ''}">${late}</div><div class="l">En retard</div></div></div>
          <div class="m-h">Derniers enregistrements<span class="more" data-a="mgo" data-v="meetings" role="button" tabindex="0">Tout voir</span></div>
          ${S.meetings.slice(0, 2).map((m) => `<button class="card m-row hit" data-a="mopen" data-v="${m.id}" style="width:100%"><span class="thumb ${m.screen ? 'vid' : ''}">${icon(m.screen ? 'screen' : 'wave')}</span><span class="grow"><span class="t" style="display:block">${esc(m.t)}</span><span class="s">${esc(m.w)}</span></span><span class="mplay">${icon('play')}</span></button>`).join('')}
          <div class="m-h">Tâches à venir<span class="more" data-a="mgo" data-v="tasks" role="button" tabindex="0">Tout voir</span></div>
          <div class="card" style="padding:6px">${T().slice(0, 3).map(taskRow).join('')}</div>`;
      }
    }
  }
  function sheetHTML() {
    const src = (k, ic, l, d) => `<div class="${(k === 'screen') === S.opts.screen ? 'on' : ''}" data-a="msrc" data-v="${k}" role="button" tabindex="0">${icon(ic)}<b>${l}</b><small>${d}</small></div>`;
    return `<div class="m-sheet" data-a="sheetback"><div class="sh"><div class="grab"></div><h3>Nouvelle capture</h3><div class="dim">${S.opts.screen ? 'Ce qui s’affiche sur le téléphone, avec ta voix.' : 'Le micro du téléphone : réunion, appel, mémo vocal.'}</div>
      <div class="m-src">${src('mic', 'mic', 'Micro', 'Voix et réunions')}${src('screen', 'screen', 'Écran', 'Vidéo + micro')}</div>
      <div class="card opts" style="box-shadow:none;background:var(--a-soft)"><div class="opt"><span class="grow"><b>Décompte 3-2-1</b><small>Avant de démarrer</small></span><span class="switch ${S.opts.countdown ? 'on' : ''}" data-a="opt" data-v="countdown" role="switch" tabindex="0" aria-checked="${S.opts.countdown}"></span></div><div class="opt"><span class="grow"><b>Bulle flottante</b><small>Pause et arrêt depuis les autres applis</small></span><span class="switch on" aria-hidden="true"></span></div></div>
      <div class="m-start" data-a="mstart" role="button" tabindex="0"><span></span>${S.opts.screen ? 'Enregistrer l’écran' : 'Démarrer'}</div></div></div>`;
  }

  // ═════ Île dynamique (ordinateur et téléphone)
  function island() {
    const r = S.rec;
    const desk = $('.a-island', scaler);
    if (desk) {
      const show = S.count || r || S.hearing;
      desk.classList.toggle('show', Boolean(show));
      desk.classList.toggle('hear', Boolean(S.hearing));
      desk.classList.toggle('big', Boolean(r && S.island && !S.hearing));
      if (S.hearing) desk.innerHTML = `<span class="orbit" style="width:24px;height:24px">${icon('mic')}</span><span class="lbl" style="color:#fff">${esc(S.hearing)}</span>`;
      else if (S.count) desk.innerHTML = `<span class="count">${S.count}</span>`;
      else if (r) {
        const top = `<span class="dot ${r.paused ? 'pause' : ''}"></span><span class="tm" data-clock>${clock(elapsed())}</span><span class="lbl">${r.paused ? 'En pause' : r.screen ? 'Écran et son' : 'Réunion'}</span>${bars(8)}`;
        desk.innerHTML = S.island ? `<div class="top">${top}</div><div class="btns"><button data-a="pause">${icon(r.paused ? 'play' : 'pause')}${r.paused ? 'Reprendre' : 'Pause'}</button><button data-a="marker">${icon('flag')}Repère</button><button class="del" data-a="del">${icon('trash')}Supprimer</button><button class="stop" data-a="stop">${icon('stop')}Arrêter</button></div>` : top;
      }
      desk.setAttribute('role', 'button');
      desk.setAttribute('aria-label', r ? 'Île de capture : ouvrir les commandes' : 'Île dynamique');
    }
    const di = $('.di', scaler);
    if (di) {
      di.className = `di ${S.count ? 'count' : ''} ${r && !S.count ? (S.island ? 'big' : 'rec') : ''} ${S.hearing ? 'rec' : ''}`;
      if (S.hearing) di.innerHTML = `<span class="tm" style="font-size:12px">${icon('mic', '')} ${esc(S.hearing)}</span>`;
      else if (S.count) di.innerHTML = `<span class="cnum">${S.count}</span>`;
      else if (r) {
        const top = `<span class="dot ${r.paused ? 'pause' : ''}"></span><span class="tm" data-clock>${clock(elapsed())}</span>${S.island ? `<span style="color:#a1a1aa;font-size:12.5px">${r.paused ? 'En pause' : r.screen ? 'Écran' : 'Micro'}</span>` : ''}${bars(6)}`;
        di.innerHTML = S.island ? `<div class="top">${top}</div><div class="btns"><button data-a="pause">${icon(r.paused ? 'play' : 'pause')}${r.paused ? 'Reprendre' : 'Pause'}</button><button class="del" data-a="del">${icon('trash')}Supprimer</button><button class="stop" data-a="stop">${icon('stop')}Arrêter</button></div>` : top;
      } else di.innerHTML = '';
    }
  }

  // ═════ Rendu
  function render(force) {
    const html = S.device === 'desk' ? deskHTML() : phoneHTML();
    if (!force && html === lastRender) return;
    const focusKey = document.activeElement && scaler.contains(document.activeElement) ? `${document.activeElement.dataset.a}|${document.activeElement.dataset.v}` : null;
    const scrollPanel = S.device === 'desk' ? '.d-main' : '.m-body';
    const previousScroll = $(scrollPanel, scaler)?.scrollTop ?? 0;
    const samePage = scaler.dataset.page === `${S.device}:${S.page}:${S.mpage}`;
    lastRender = html;
    const oldToast = $('.a-toast.show', scaler);
    const kept = oldToast ? oldToast.innerHTML : null;
    scaler.innerHTML = html;
    if (kept) { const t = $('.a-toast', scaler); if (t) { t.innerHTML = kept; t.classList.add('show'); } }
    scaler.dataset.page = `${S.device}:${S.page}:${S.mpage}`;
    if (samePage) {
      $$('.page-in', scaler).forEach((page) => page.classList.remove('page-in'));
      const panel = $(scrollPanel, scaler);
      if (panel) panel.scrollTop = previousScroll;
    }
    island();
    fit();
    // La sélection de la barre latérale glisse jusqu'à la page ouverte.
    const sel = $('.sel', scaler), on = $('.side .row.on', scaler);
    if (sel && on) requestAnimationFrame(() => { sel.style.top = `${on.offsetTop}px`; S.selTop = on.offsetTop; });
    if (!samePage && !calm) countUp();
    if (focusKey) { const [a, v] = focusKey.split('|'); const el = $$(`[data-a="${a}"]`, scaler).find((x) => String(x.dataset.v) === v); if (el) el.focus({ preventScroll: true }); }
  }
  function countUp() {
    $$('[data-count]', scaler).forEach((el) => {
      const to = Number(el.dataset.count), t0 = performance.now();
      const step = (now) => { const f = Math.max(0, Math.min(1, (now - t0) / 700)); el.textContent = Math.round(to * (1 - Math.pow(1 - f, 3))); if (f < 1) requestAnimationFrame(step); };
      requestAnimationFrame(step);
    });
  }
  function fit() {
    const device = scaler.firstElementChild;
    if (!device) return;
    const w = device.offsetWidth, h = device.offsetHeight;
    const k = Math.min(1, (stage.clientWidth - 8) / w);
    scaler.style.transform = k < 1 ? `scale(${k})` : '';
    scaler.style.width = `${w}px`;
    stage.style.height = `${Math.ceil(h * k) + 30}px`;
  }
  addEventListener('resize', fit);

  let toastTimer = 0;
  function toast(text, ic = 'check') {
    const el = $('.a-toast', scaler);
    if (!el) return;
    el.innerHTML = `${icon(ic)}<span>${esc(text)}</span>`;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 2800);
  }

  // ═════ Capture simulée
  let countTimer = 0;
  function begin(screen) {
    if (S.rec || S.count) return toast('Une capture est déjà en cours', 'mic');
    S.opts.screen = screen;
    S.sheet = false;
    if (S.device === 'desk' && S.page !== 'capture') S.page = 'capture';
    if (!S.opts.countdown) return go();
    S.count = 3;
    render();
    countTimer = setInterval(() => {
      S.count -= 1;
      if (S.count <= 0) { clearInterval(countTimer); S.count = 0; go(); } else { island(); const c = $('[data-clock]', scaler); if (c && !S.rec) c.textContent = S.count; }
    }, 900);
    function go() {
      sound('04-reunion-demarrer');
      S.rec = { t0: performance.now(), acc: 0, paused: false, screen, marks: [], shown: 0 };
      S.island = false;
      render(true);
      toast(screen ? 'Capture lancée · écran et son' : 'Capture lancée · micro et son du PC', 'mic');
    }
  }
  function cancelCountdown() { clearInterval(countTimer); S.count = 0; render(true); toast('Démarrage annulé', 'close'); }
  function pause(want) {
    const r = S.rec;
    if (!r) return toast('Aucune capture en cours', 'mic');
    const to = want ?? !r.paused;
    if (to === r.paused) return toast(r.paused ? 'Déjà en pause' : 'La capture continue déjà', r.paused ? 'pause' : 'play');
    if (to) r.acc += performance.now() - r.t0; else r.t0 = performance.now();
    r.paused = to;
    sound(to ? '06-reunion-pause' : '07-reunion-reprendre');
    render(true);
    toast(to ? 'Capture en pause' : 'Capture reprise', to ? 'pause' : 'play');
  }
  function marker() {
    if (!S.rec) return toast('Aucune capture en cours', 'flag');
    const t = clock(elapsed());
    S.rec.marks.push([t, 'Important']);
    sound('08-reunion-repere');
    if (S.page === 'capture') render(true);
    toast(`Repère « Important » · ${t}`, 'flag');
  }
  function stop() {
    if (S.count) return cancelCountdown();
    const r = S.rec;
    if (!r) return toast('Aucune capture en cours', 'stop');
    const dur = Math.max(4, Math.round(elapsed() / 1000));
    const at = new Date();
    const m = { id: ++S.seq, t: `Réunion · ${two(at.getHours())}h${two(at.getMinutes())}`, w: `Aujourd’hui · ${two(at.getHours())}:${two(at.getMinutes())}`, dur, screen: r.screen, fresh: true,
      lines: SCRIPT.slice(0, Math.max(2, r.shown)), marks: r.marks,
      sum: 'Point sur le lancement d’Atlas : maquettes prêtes, page de tarifs à terminer. Démonstration mardi, prochaine réunion jeudi à 10 h.',
      dec: ['Prochaine réunion jeudi à 10 h'], todo: [['Envoyer le devis au client', 'Karim', 'vendredi'], ['Préparer la démonstration', 'Sofia', 'mardi']] };
    S.meetings.unshift(m);
    S.tasks.unshift({ id: ++S.seq, t: 'Préparer la démonstration', due: 'Mardi', done: false, from: m.t });
    S.rec = null; S.island = false; S.open = m.id; S.sub = 'sum';
    sound('05-reunion-arreter');
    if (S.device === 'desk') S.page = 'meeting'; else S.mpage = 'meeting';
    render(true);
    toast('Réunion sauvegardée · compte rendu et 1 tâche ajoutés', 'check');
  }
  function discard(confirmed) {
    if (S.count) return cancelCountdown();
    if (!S.rec) return toast('Rien à annuler', 'close');
    if (!confirmed) { if (!S.rec.paused) { S.rec.acc += performance.now() - S.rec.t0; S.rec.paused = true; S.rec.auto = true; } S.modal = { kind: 'del' }; return render(true); }
    S.rec = null; S.modal = null; S.island = false;
    render(true);
    toast('Capture supprimée · rien n’a été sauvegardé', 'trash');
  }
  function closeModal() {
    if (S.modal && S.modal.kind === 'del' && S.rec && S.rec.auto) { S.rec.auto = false; S.rec.paused = false; S.rec.t0 = performance.now(); }
    S.modal = null; render(true);
  }
  function newNote(id = 0) { S.modal = { kind: 'note', id }; render(true); setTimeout(() => $('#note-t', scaler)?.focus(), 50); }

  // ═════ Voix simulée : même logique que le Studio Windows
  function hear(code) {
    if (!S.opts.voice) { toast('Active « Commandes vocales » dans Capture ou Réglages', 'mic'); return; }
    const L = LANGS[S.voiceLang];
    S.hearing = `« ${L.cmds[code]} »`;
    island();
    setTimeout(() => {
      S.hearing = null;
      island();
      const r = S.rec;
      switch (code) {
        case 'start': return begin(false);
        case 'screen': return begin(true);
        case 'pause': return pause(true);
        case 'resume': return pause(false);
        case 'marker': return marker();
        case 'stop': return stop();
        case 'save': return r ? stop() : begin(false);
        case 'cancel': return discard(false);
        case 'note': if (S.device === 'phone') S.mpage = 'notes'; else S.page = 'notes'; return newNote();
        default: return undefined;
      }
    }, calm ? 50 : 1000);
  }

  // ═════ Clics
  scaler.addEventListener('click', (e) => {
    const el = e.target.closest('[data-a]');
    if (!el || !scaler.contains(el)) return;
    const a = el.dataset.a, v = el.dataset.v;
    if ((a === 'backdrop' || a === 'sheetback') && e.target !== el) return; // clic dans la fenêtre, pas sur le fond
    act(a, v);
  });
  scaler.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { if (S.modal) closeModal(); else if (S.sheet) { S.sheet = false; render(true); } else if (S.island) { S.island = false; island(); } return; }
    if (e.key === 'Enter' && e.target.id === 'new-task') return act('addtask');
    if (e.key === 'Enter' && e.target.id === 'task-t') return act('savetask');
    if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('[data-a][role="button"], [data-a][role="switch"], [data-a][role="checkbox"], .tick')) { e.preventDefault(); act(e.target.dataset.a, e.target.dataset.v); }
  });
  function act(a, v) {
    switch (a) {
      case 'go': sound('01-bouton'); S.page = v; S.open = null; S.island = false; if (v === 'tasks' && S.device === 'phone') S.mpage = 'tasks'; break;
      case 'mgo': sound('01-bouton'); S.mpage = v; break;
      case 'open': S.open = Number(v); S.sub = 'sum'; S.page = 'meeting'; S.meetings.forEach((m) => { if (m.id === S.open) m.fresh = false; }); break;
      case 'mopen': S.open = Number(v); S.sub = 'sum'; S.mpage = 'meeting'; break;
      case 'mback': S.mpage = 'meetings'; break;
      case 'sub': S.sub = v; break;
      case 'rec': if (S.count) return cancelCountdown(); if (S.rec) return stop(); return begin(S.opts.screen);
      case 'src': if (S.rec) return undefined; S.opts[v] = !S.opts[v]; if (!S.opts.mic && !S.opts.pc && !S.opts.screen) S.opts.mic = true; sound(S.opts[v] ? '02-interrupteur-actif' : '03-interrupteur-inactif'); break;
      case 'opt': S.opts[v] = !S.opts[v]; break;
      case 'pause': return pause();
      case 'marker': return marker();
      case 'stop': return stop();
      case 'del': return discard(false);
      case 'confirmdel': return discard(true);
      case 'close': case 'backdrop': return closeModal();
      case 'isl': case 'di': if (!S.rec) return undefined; S.island = !S.island; return island();
      case 'task': { const t = S.tasks.find((x) => x.id === Number(v)); if (t) t.done = !t.done; break; }
      case 'filter': S.filter = v; break;
      case 'addtask': { const inp = $('#new-task', scaler); const t = inp && inp.value.trim(); if (!t) { inp?.focus(); return undefined; } S.tasks.unshift({ id: ++S.seq, t, due: '', done: false }); toast('Tâche ajoutée'); break; }
      case 'newnote': return newNote();
      case 'newtask': S.modal = { kind: 'task' }; render(true); setTimeout(() => $('#task-t', scaler)?.focus(), 50); return undefined;
      case 'savetask': { const t = $('#task-t', scaler).value.trim(); S.modal = null; if (t) S.tasks.unshift({ id: ++S.seq, t, due: '', done: false }); render(true); return t ? toast('Tâche ajoutée') : undefined; }
      case 'note': return newNote(Number(v));
      case 'savenote': {
        const t = $('#note-t', scaler).value.trim() || 'Sans titre', b = $('#note-b', scaler).value.trim();
        const id = S.modal.id;
        sound(id ? '10-note-modifier' : '09-note-ajouter');
        if (id) Object.assign(S.notes.find((x) => x.id === id), { t, b, w: 'À l’instant' });
        else S.notes.unshift({ id: ++S.seq, t, b, c: ['iris', 'mint', 'peach', 'sky', 'lemon'][S.seq % 5], w: 'À l’instant' });
        S.modal = null; render(true); return toast('Note enregistrée', 'note');
      }
      case 'later': S.voiceCard = false; break;
      case 'trysay': return hear('start');
      case 'theme': S.theme = v; sync(); break;
      case 'export': return toast('Export Word, PDF ou texte dans l’app complète', 'download');
      case 'play': {
        const id = Number(v);
        if (!S.play || S.play.id !== id) S.play = { id, pos: 0, on: true, t: performance.now() };
        else { S.play.on = !S.play.on; S.play.t = performance.now(); }
        break;
      }
      case 'msheet': if (S.rec) { S.island = true; return island(); } S.sheet = true; break;
      case 'sheetback': S.sheet = false; break;
      case 'msrc': S.opts.screen = v === 'screen'; break;
      case 'mstart': return begin(S.opts.screen);
      default: return undefined;
    }
    render(true);
    return undefined;
  }

  // ═════ Horloge de l'aperçu : durée, niveaux, transcription, lecture
  setInterval(() => {
    const r = S.rec;
    if (r) {
      $$('[data-clock]', scaler).forEach((c) => { c.textContent = clock(elapsed()); });
      const t = performance.now() / 1000;
      $$('.bars', scaler).forEach((b, j) => levels(b.children.length, t, j).forEach((v, k) => { b.children[k].style.height = r.paused ? '15%' : `${Math.round(v * 100)}%`; }));
      const w = $('[data-wave]', scaler);
      if (w) [...w.children].forEach((bar, k) => {
        const v = r.paused ? 0.06 : 0.1 + 0.9 * Math.abs(Math.sin(t * 5 + k * 0.45) * Math.sin(t * 2.1 + k * 0.17));
        bar.style.height = `${Math.round(v * 100)}%`;
        bar.style.backgroundPosition = `${Math.round((k / 55) * 100)}% 0`;
      });
      const shown = Math.min(SCRIPT.length, Math.floor(elapsed() / 2800));
      if (shown !== r.shown) { r.shown = shown; if (S.device === 'desk' && S.page === 'capture') render(true); }
    }
    const p = S.play;
    if (p && p.on) {
      const m = S.meetings.find((x) => x.id === p.id);
      p.pos += (performance.now() - p.t) / 1000 / Math.min(m ? m.dur : 60, 40);
      p.t = performance.now();
      if (p.pos >= 1) { p.pos = 0; p.on = false; }
      const onMeeting = (S.device === 'desk' && S.page === 'meeting') || (S.device === 'phone' && S.mpage === 'meeting');
      if (!onMeeting) p.on = false;
      else if (!p.on) render(true);
      else {
        const track = $('.player .track', scaler);
        if (track) [...track.children].forEach((bar, k, all) => bar.classList.toggle('p', k / all.length < p.pos));
        const tt = $('.player .tt', scaler);
        if (tt && m) tt.textContent = `${clock(p.pos * m.dur * 1000)} / ${clock(m.dur * 1000)}`;
      }
    }
  }, 140);

  // Liens profonds pour les captures d'écran : #apercu?etat=capture|reunion|telephone
  const deep = new URLSearchParams(location.search).get('etat');
  if (deep === 'telephone') S.device = 'phone';
  if (deep === 'sombre') S.theme = 'dark';
  sync();
  render(true);
  if (deep === 'capture') { S.opts.countdown = false; begin(false); setTimeout(() => { marker(); S.island = true; island(); }, 400); }
  if (deep === 'reunion') { S.open = 1; S.page = 'meeting'; render(true); }
  if (deep === 'telephone-capture') { S.device = 'phone'; S.opts.countdown = false; sync(); begin(false); setTimeout(() => { S.island = true; island(); }, 300); }
  document.documentElement.dataset.ready = '1';
})();
