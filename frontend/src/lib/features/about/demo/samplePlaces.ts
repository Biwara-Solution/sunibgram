import type { EventItem } from '#lib/features/events/event.ts';
import type { FoundCommunity } from '#lib/features/explore/found.ts';
import { inHours, say } from './samplePeople.ts';

const onDay = (days: number, clock: string) => `${inHours(days * 24).slice(0, 10)} ${clock}:00`;

const community = (
  id: number,
  name: string,
  description: string,
  category: string,
  more: Partial<FoundCommunity> = {},
) => ({
  community_id: id,
  community_name: name,
  description,
  category,
  is_private: false,
  is_join: false,
  is_requested: false,
  is_pinned: false,
  banner_url: '',
  ...more,
});

export const sampleCommunities = (): FoundCommunity[] => [
  community(
    21,
    'Late Library Group',
    say('We book a room and study until they close it.', 'Kita booking ruangan dan belajar sampai tutup.'),
    'Academic',
    { is_join: true },
  ),
  community(
    22,
    'Rackets After Class',
    say(
      'Badminton twice a week. Ask first, the court is small.',
      'Badminton dua kali seminggu. Izin dulu, lapangannya kecil.',
    ),
    'Sports',
    { is_join: true, is_private: true },
  ),
  community(
    23,
    'Friday Film Room',
    say('One film every Friday. The members vote on it.', 'Satu film tiap Jumat. Anggota yang memilih.'),
    'Arts',
  ),
  community(
    24,
    'First Portfolio',
    say(
      'Show your work and get honest notes. Members only.',
      'Tunjukkan karyamu, dapat masukan jujur. Khusus anggota.',
    ),
    'Career',
    { is_private: true },
  ),
  community(
    25,
    'Small Games Workshop',
    say('We make a game in a month, then start again.', 'Bikin satu gim dalam sebulan, lalu mulai lagi.'),
    'Gaming',
  ),
  community(
    26,
    'Clean Beach Weekend',
    say('We pick up what others left behind.', 'Kita pungut yang ditinggalkan orang lain.'),
    'Volunteering',
  ),
];

const event = (
  id: string,
  title: string,
  days: number,
  from: string,
  to: string,
  more: Partial<EventItem>,
): EventItem => ({
  id,
  title,
  description: '',
  location: '',
  type: 'unofficial',
  status: 'approved',
  start_time: onDay(days, from),
  end_time: onDay(days, to),
  audience: [{ id: 2, name: 'BINUS Kemanggisan', region: 'Jabodetabek', is_all_regions: false }],
  organiser: { user_id: 7, username: 'sari.m' },
  is_joined: false,
  ...more,
});

export const sampleEvents = (): EventItem[] => [
  event('e1', say('Badminton for beginners', 'Badminton untuk pemula'), 2, '09:00', '11:00', {
    location: say('Sports hall', 'Gedung olahraga'),
    organiser: { user_id: 6, username: 'yoga.s' },
  }),
  event('e2', say('Portfolio night', 'Malam portofolio'), 3, '18:30', '20:30', {
    location: say('Design studio, floor 2', 'Studio desain, lantai 2'),
    description: say(
      'Bring three pieces of work and one question about each. We sit in groups of five, so everyone gets an answer.\n\nNo slides, no speeches.',
      'Bawa tiga karya dan satu pertanyaan untuk masing-masing. Duduknya berlima, jadi semua dapat jawaban.\n\nTanpa slide, tanpa pidato.',
    ),
    type: 'official',
    organiser: { user_id: 3, username: 'raka.adi' },
  }),
  event('e3', say('Used book table', 'Lapak buku bekas'), 5, '10:00', '15:00', {
    location: say('Main lobby', 'Lobi utama'),
  }),
  event('e4', say('Open mic, any language', 'Open mic, bahasa apa saja'), 11, '19:00', '21:30', {
    location: say('Small theatre', 'Teater kecil'),
    organiser: { user_id: 4, username: 'tania.l' },
  }),
];

/** The list of the server, in backend/migrations/0002_start_data.sql. */
export const campuses = [
  { id: 1, name: 'All Regions', region: 'All', is_all_regions: true },
  ...['Kemanggisan', 'Senayan', 'Alam Sutera', 'Bekasi', 'Bandung', 'Semarang', 'Malang', 'Medan'].map((city, i) => ({
    id: i + 2,
    name: `BINUS ${city}`,
    region: 'Indonesia',
    is_all_regions: false,
  })),
];
