// Content of the site: the same orders as the Studio (src/platform/voice.rs)
// and the mobile assistant (mobile/app/lib/understand.dart).

export type Lang = 'fr' | 'en' | 'ar' | 'ma';

export const ORDERS = [
  ['start', 'Lance une réunion vocale'],
  ['screen', 'Réunion avec l’écran'],
  ['pause', 'Met en pause'],
  ['resume', 'Reprend'],
  ['marker', 'Ajoute un repère (PC)'],
  ['stop', 'Arrête et enregistre'],
  ['save', 'Enregistre (ou lance)'],
  ['cancel', 'Supprime, après confirmation'],
  ['note', 'Nouvelle note'],
] as const;

export type Order = (typeof ORDERS)[number][0];

export const LANGS: Record<Lang, { name: string; dir: 'ltr' | 'rtl'; wake: string; cmds: Record<Order, string>; latin?: Partial<Record<Order, string>>; also: string }> = {
  fr: {
    name: 'Français', dir: 'ltr', wake: 'NoteAI',
    cmds: { start: 'lance une réunion', screen: 'lance une réunion avec l’écran', pause: 'mets la réunion en pause', resume: 'reprends la réunion', marker: 'ajoute un repère', stop: 'arrête la réunion', save: 'enregistre la réunion', cancel: 'annule la réunion', note: 'nouvelle note' },
    also: 'Aussi : « pose la réunion », « reprendre la réunion », « stoppe », « sauvegarde-la », « supprime-la »… « Notre AI » est compris. « Ne supprime pas » ne supprime rien.',
  },
  en: {
    name: 'English', dir: 'ltr', wake: 'Note AI',
    cmds: { start: 'start the meeting', screen: 'start a meeting with screen', pause: 'pause the meeting', resume: 'resume the meeting', marker: 'add a marker', stop: 'stop the meeting', save: 'save the meeting', cancel: 'cancel the meeting', note: 'new note' },
    also: 'Also: “put it on hold”, “continue”, “end it”, “save it”, “delete the recording”…',
  },
  ar: {
    name: 'العربية', dir: 'rtl', wake: 'نوت إي آي',
    cmds: { start: 'ابدأ الاجتماع', screen: 'ابدأ الاجتماع مع الشاشة', pause: 'توقف مؤقتًا', resume: 'تابع', marker: 'ضع علامة', stop: 'أنهِ الاجتماع', save: 'احفظ الاجتماع', cancel: 'ألغِ الاجتماع', note: 'ملاحظة جديدة' },
    also: 'أيضًا: « أوقف الاجتماع »، « احذف التسجيل »، « واصل »…',
  },
  ma: {
    name: 'Darija', dir: 'rtl', wake: 'نوت إي آي',
    cmds: { start: 'بدا الريونيون', screen: 'بدا مع الشاشة', pause: 'وقف الريونيون', resume: 'كمل الريونيون', marker: 'دير علامة', stop: 'سالي الريونيون', save: 'سجل الريونيون', cancel: 'مسح الريونيون', note: 'نوطة جديدة' },
    latin: { start: 'bda meeting', screen: 'bda m3a chacha', pause: 'wagaf réunion', resume: 'kamel meeting', marker: 'dir 3alama', stop: 'sali r-réunion', save: 'sajjel ola save meeting', cancel: 'msah meeting', note: 'nouta jdida' },
    also: 'Meeting ola réunion, b jouj kayfhamhom. « lghi » w « kemmel » 7tta homa.',
  },
};

export const FEATURES = [
  { k: 'capture', title: 'Capture en un mot', text: 'Voix seule, son du PC ou écran complet. Décompte 3‑2‑1, pause, repères, arrêt sur silence.', wide: true },
  { k: 'whisper', title: 'Transcription locale', text: 'Whisper sur ton PC comme sur ton téléphone. Texte horodaté, hors ligne.' },
  { k: 'langs', title: '99 langues, darija en tête', text: 'Whisper comprend 99 langues. Sur le PC, fihrIA, spécialisé en darija, suit même les phrases mélangées, et la darija peut s’écrire en lettres latines.' },
  { k: 'brief', title: 'Points clés et tâches', text: 'Décisions, responsables et échéances ressortent de la réunion. Une tâche se crée d’un geste.', wide: true },
  { k: 'assistant', title: 'Un assistant qui agit', text: '« Tâche : envoyer le devis vendredi. » Il crée, lance, arrête et répond, à l’écrit ou à voix haute.' },
  { k: 'private', title: 'Chaque appareil, son NoteAI', text: 'Aucun compte, aucun nuage, aucune liaison : le PC et le téléphone travaillent chacun chez toi.', wide: true },
] as const;

export const STEPS = [
  ['Lance', 'mic', 'Dis « NoteAI, lance une réunion » ou touche Enregistrer. Le décompte 3‑2‑1 te laisse le temps d’annuler.'],
  ['Capture', 'wave', 'L’île dynamique affiche la durée et le niveau. Pause, repère, arrêt : au clic ou à la voix.'],
  ['Comprend', 'spark', 'Whisper transcrit sur l’appareil. Le résumé, les décisions et les tâches sont rédigés automatiquement.'],
  ['Retrouve', 'refresh', 'Demande « résume la dernière réunion » ou cherche dans tout le texte de tes réunions, notes et tâches.'],
] as const;

export const CHAT: [boolean, string][] = [
  [true, 'NoteAI, tâche : envoyer le devis vendredi'],
  [false, 'Tâche ajoutée : « Envoyer le devis » (vendredi).'],
  [true, 'Mes tâches aujourd’hui ?'],
  [false, '2 tâches pour aujourd’hui :\n• Préparer la démo Atlas\n• Rappeler Karim'],
  [true, 'خاصنا نصيفطو التقرير غدا'],
  [false, 'تزادت المهمة: « نصيفطو التقرير » (غدا).'],
];

export type Download = { file?: string; url?: string; version: string; size: string; sha256: string };
export const downloads = (): Record<string, Download> =>
  ((window as unknown as { APPEL_DOWNLOADS?: Record<string, Download> }).APPEL_DOWNLOADS) ?? {};
