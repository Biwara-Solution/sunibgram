import type { FeedAuthor } from '#lib/features/posts/post.ts';
import type { Language } from '#lib/features/about/language/language.ts';

// Everything in the samples is made up. Real students and real clubs stay out: this is on a public page.

let language: Language = 'en';
export const setLanguage = (to: Language) => (language = to);
/** What people write. The buttons of the app stay in English. */
export const say = (english: string, indonesian: string) => (language === 'id' ? indonesian : english);

/** The way the server writes times: the clock in Jakarta. */
const write = (ms: number) => new Date(ms + 7 * 3_600_000).toISOString().slice(0, 16).replace('T', ' ');
export const ago = (minutes: number) => write(Date.now() - minutes * 60_000);
export const inHours = (hours: number) => ago(-hours * 60);

const FACULTY = {
  computer: { faculty_id: 10, faculty_name: 'School of Computer Science' },
  design: { faculty_id: 12, faculty_name: 'School of Design' },
  systems: { faculty_id: 13, faculty_name: 'School of Information Systems' },
  business: { faculty_id: 2, faculty_name: 'BINUS Business School' },
  humanities: { faculty_id: 8, faculty_name: 'Faculty of Humanities' },
};

const person = (id: number, username: string, name: string, faculty: keyof typeof FACULTY): FeedAuthor => ({
  id,
  username,
  name,
  faculty: FACULTY[faculty],
});

export const ME = person(1, 'kirana.w', 'Kirana', 'computer');
export const NADIA = person(2, 'nadia.f', 'Nadia', 'computer');
export const RAKA = person(3, 'raka.adi', 'Raka', 'design');
export const TANIA = person(4, 'tania.l', 'Tania', 'humanities');
export const DIMAS = person(5, 'dimas.p', 'Dimas', 'systems');
export const YOGA = person(6, 'yoga.s', 'Yoga', 'business');
export const SARI = person(7, 'sari.m', 'Sari', 'humanities');
export const PEOPLE = [ME, NADIA, RAKA, TANIA, DIMAS, YOGA, SARI];
