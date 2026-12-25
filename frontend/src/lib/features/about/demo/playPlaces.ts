import { inHours, say } from './samplePeople.ts';
import { openPage, postMenu, sendPost, type Steps } from './steps.ts';

const openCommunity = async (hand: Parameters<Steps>[0], name: string) => {
  await openPage(hand, '/communities');
  await hand.wait(700);
  await hand.click(`a[aria-label="Open ${name}"]`);
};

export const communities: Steps = async (hand, isFirst) => {
  if (!isFirst) await openPage(hand, '/communities');
  await hand.wait(900);
  await hand.click('button[aria-label="Ask to join, First Portfolio"]');
  await hand.wait(700);
  await hand.click('button[aria-label="Join, Friday Film Room"]');
  await hand.wait(900);
  await hand.click('a[aria-label="Open Friday Film Room"]');
  await hand.wait(2200);
};

export const finding: Steps = async (hand) => {
  await hand.wait(1000);
  await hand.click('.search-title button', 'All categories');
  await hand.wait(500);
  await hand.click('.menu-item', 'Arts');
  await hand.wait(1300);
  await hand.click('.community-row a.link', 'Friday Film Room');
  await hand.wait(1400);
  await hand.scroll(260);
  await hand.wait(1800);
  await hand.scroll(-260);
  await hand.click('.community-head .button', 'Join community');
  await hand.wait(1800);
};

export const members: Steps = async (hand, isFirst) => {
  if (!isFirst) await openCommunity(hand, 'Late Library Group');
  await hand.wait(1300);
  await hand.click('.community-head .button', 'Post here');
  await hand.type(
    '.dialog textarea',
    say('I am at the table near the plant. Two seats left.', 'Aku di meja dekat tanaman. Sisa dua kursi.'),
  );
  await hand.wait(500);
  await sendPost(hand);
  await hand.wait(2400);
};

export const admins: Steps = async (hand, isFirst) => {
  if (!isFirst) {
    await openCommunity(hand, 'Rackets After Class');
    await hand.wait(700);
    await hand.click('.tabs a', 'Requests');
  }
  await hand.wait(1300);
  await hand.click('button[aria-label="Accept dimas.p"]');
  await hand.wait(900);
  await hand.click('button[aria-label="Accept sari.m"]');
  await hand.wait(1000);
  await hand.click('.tabs a', 'Newest');
  await hand.wait(900);
  await postMenu(hand, 312, 'Pin in community');
  await hand.wait(2400);
};

export const events: Steps = async (hand, isFirst) => {
  if (!isFirst) await openPage(hand, '/events');
  await hand.wait(900);
  await hand.click(`button[aria-label="Join: ${say('Portfolio night', 'Malam portofolio')}"]`);
  await hand.wait(800);
  await hand.click('.event-item a[href="/events/e2"]');
  await hand.wait(2300);
};

/** The fields that every event has. The date is like the value of a date field. */
const fillIn = async (hand: Parameters<Steps>[0], title: string, place: string, days: number, from: string, to: string) => {
  const day = inHours(days * 24).slice(0, 10);
  await hand.type('#event-form .field input:not([type="datetime-local"])', title);
  await hand.choose('.event-times .field:nth-of-type(1) input', `${day}T${from}`);
  await hand.choose('.event-times .field:nth-of-type(2) input', `${day}T${to}`);
  await hand.type('#event-form input[placeholder*="Room"]', place);
};

export const official: Steps = async (hand) => {
  await hand.wait(900);
  await hand.click('button', 'Create');
  await hand.wait(400);
  await hand.click('#event-form .choice', 'Official');
  await fillIn(
    hand,
    say('Career talk: first jobs', 'Bincang karier: kerja pertama'),
    say('Auditorium', 'Auditorium'),
    9,
    '13:00',
    '15:00',
  );
  await hand.attach('.event-document button', 'Attach', new File(['sample'], 'proposal.pdf', { type: 'application/pdf' }));
  await hand.wait(600);
  await hand.click('.dialog .button.is-solid', 'Send for review');
  await hand.wait(3200);
};

export const ownEvent: Steps = async (hand, isFirst) => {
  if (!isFirst) await openPage(hand, '/events');
  await hand.wait(900);
  await hand.click('button', 'Create');
  await hand.wait(400);
  await fillIn(
    hand,
    say('Board games, bring snacks', 'Main board game, bawa camilan'),
    say('Canteen, back tables', 'Kantin, meja belakang'),
    4,
    '16:00',
    '18:00',
  );
  await hand.click('.dialog .button.is-solid', 'Create event');
  await hand.wait(1600);
  await hand.click('.profile-buttons .button', 'Invite people');
  await hand.click('.dialog .pick-row', 'nadia.f');
  await hand.click('.dialog .pick-row', 'dimas.p');
  await hand.wait(300);
  await hand.click('.dialog .button.is-solid', 'Send invitation');
  await hand.wait(2200);
};

export const talk: Steps = async (hand) => {
  await hand.wait(1300);
  await hand.click('.profile-buttons .button', 'Join event');
  await hand.wait(900);
  await hand.click('button', 'Write a post');
  await hand.type(
    '.dialog textarea',
    say('Is it fine if I have never held a racket?', 'Boleh ikut kalau belum pernah pegang raket?'),
  );
  await hand.wait(400);
  await sendPost(hand);
  await hand.wait(2600);
};

export const going: Steps = async (hand) => {
  await hand.wait(900);
  await hand.click(`button[aria-label="Join: ${say('Portfolio night', 'Malam portofolio')}"]`);
  await hand.wait(600);
  await hand.click(`button[aria-label="Join: ${say('Used book table', 'Lapak buku bekas')}"]`);
  await hand.wait(800);
  await hand.choose('.event-filters select', 'joined');
  await hand.wait(3000);
};
