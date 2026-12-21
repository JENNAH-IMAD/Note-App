import { useId } from 'react';
import type { SVGProps } from 'react';

const paths: Record<string, string> = {
  mic: 'M9 3h6v11H9zM5 11a7 7 0 0 0 14 0M12 18v3',
  screen: 'M3 4h18v12H3zM8 20h8M12 16v4',
  wave: 'M3 12h1.5M7 8v8M11 5v14M15 9v6M19 7v10',
  spark: 'M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z',
  globe: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18',
  tasks: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M8 12l3 3 5-6',
  lock: 'M5 11h14v10H5zM8 11V8a4 4 0 0 1 8 0v3',
  chat: 'M4 5h16v11H9l-5 4z',
  pc: 'M3 4h18v12H3zM2 20h20',
  phone: 'M7 2.5h10v19H7zM11 18.5h2',
  download: 'M12 4v11M7 10l5 5 5-5M5 20h14',
  arrow: 'M5 12h14M13 6l6 6-6 6',
  check: 'M5 12.5l4.5 4.5L19 7.5',
  play: 'M8 5.5v13l10-6.5z',
  pause: 'M9 5v14M15 5v14',
  stop: 'M6 6h12v12H6z',
  flag: 'M5 21V4h11l-2 4 2 4H5',
  trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
  note: 'M6 3h9l4 4v14H6zM14 3v5h5M9 13h6M9 17h4',
  menu: 'M4 7h16M4 12h16M4 17h16',
  sound: 'M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11',
  mute: 'M4 9h4l5-4v14l-5-4H4zM16.5 9.5l5 5M21.5 9.5l-5 5',
  chev: 'M9 6l6 6-6 6',
  refresh: 'M20 12a8 8 0 1 1-2.3-5.7M20 4v5h-5',
  close: 'M6 6l12 12M18 6L6 18',
};

export const ORDER_ICON: Record<string, string> = {
  start: 'mic', screen: 'screen', pause: 'pause', resume: 'play', marker: 'flag', stop: 'stop', save: 'check', cancel: 'trash', note: 'note',
};

export function Icon({ name, ...rest }: { name: string } & SVGProps<SVGSVGElement>) {
  return (
    <svg viewBox="0 0 24 24" width="1em" height="1em" fill="none" stroke="currentColor" strokeWidth={1.8}
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" {...rest}>
      <path d={paths[name] ?? ''} />
    </svg>
  );
}

/** The NoteAI mark: two brackets around three rising voice levels, on a black
 * square lit from the top left (src/brand.rs, docs/images/logo.png). */
export function Mark({ size = 30 }: { size?: number }) {
  const id = useId().replace(/:/g, '');
  return (
    <svg viewBox="0 0 100 100" width={size} height={size} aria-hidden="true">
      <defs>
        <linearGradient id={id + 'f'} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#262626" />
          <stop offset="1" stopColor="#0e0e0e" />
        </linearGradient>
        <linearGradient id={id + 'r'} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#fff" stopOpacity=".55" />
          <stop offset=".45" stopColor="#fff" stopOpacity="0" />
        </linearGradient>
      </defs>
      <rect x="1" y="1" width="98" height="98" rx="26" fill={`url(#${id}f)`} />
      <rect x="1.6" y="1.6" width="96.8" height="96.8" rx="25.4" fill="none" stroke={`url(#${id}r)`} strokeWidth="1.2" />
      <path d="M34 32.1 19.2 49.2 34 66.3M66.2 32.1 81 49.2 66.2 66.3" fill="none" stroke="#fff" strokeWidth="6.8" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M36.9 53.8 38.7 48.7M45 57.4 48.6 45.2M54.5 57.9 59.4 36.8" fill="none" stroke="#fff" strokeWidth="6" strokeLinecap="round" />
    </svg>
  );
}
