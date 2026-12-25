import { DIMAS, NADIA, say, TANIA } from './samplePeople.ts';
import { silence, ticket } from './samplePictures.ts';
import { says, types } from './sampleServer.ts';
import { now } from './sampleState.ts';
import { openPage, type Steps } from './steps.ts';

const FIELD = '.message-field textarea';
const send = async (hand: Parameters<Steps>[0], text: string) => {
  await hand.type(FIELD, text);
  await hand.click('.message-field .is-send');
  await hand.wait(700);
};

export const messages: Steps = async (hand, isFirst) => {
  if (!isFirst) await openPage(hand, '/messages');
  await hand.wait(500);
  await hand.click('a.chat-row[href*="room=31"]');
  await hand.wait(700);
  await send(hand, say('I love them. Is it still free?', 'Suka banget. Masih ada?'));
  types(31, TANIA);
  await hand.wait(1500);
  says(31, TANIA, say('It is yours. Meet me at the lobby at 6?', 'Buat kamu. Ketemu di lobi jam 6?'));
  await hand.wait(2000);
};

const file = (url: string, media_type: string) => ({
  media: [{ media_id: Math.random(), url, media_type, file_size: 1 }],
});

export const media: Steps = async (hand) => {
  await hand.wait(700);
  types(31, TANIA);
  await hand.wait(1300);
  says(31, TANIA, null, file(ticket(), 'image/svg+xml'));
  await hand.wait(1700);
  says(31, TANIA, null, file(silence(6), 'audio/wav'));
  await hand.wait(900);
  await hand.click('.voice-note > button', 'Play');
  await hand.wait(3600);
  await send(hand, say('Row C. We will see every pixel.', 'Baris C. Pikselnya bakal kelihatan semua.'));
  await hand.wait(1500);
};

export const groups: Steps = async (hand, isFirst) => {
  if (!isFirst) await openPage(hand, '/messages');
  await hand.wait(900);
  await hand.click('button', 'New message');
  await hand.click('.dialog .pick-row', 'nadia.f');
  await hand.click('.dialog .pick-row', 'dimas.p');
  await hand.type('.pick-foot input', say('Lunch, no excuses', 'Makan siang, wajib'));
  await hand.click('.pick-foot .button.is-solid');
  await hand.wait(900);
  await send(hand, say('Canteen at 12?', 'Kantin jam 12?'));
  const { room_id } = now.rooms[0];
  types(room_id, DIMAS);
  await hand.wait(1200);
  says(room_id, DIMAS, say('I am already in the queue', 'Aku sudah antre'));
  await hand.wait(900);
  says(room_id, NADIA, say('Save me a chair', 'Titip kursi satu'));
  await hand.wait(2200);
};

export const changes: Steps = async (hand) => {
  const menu = async (id: number, item: string) => {
    await hand.click(`#message-${id} .message-menu > button`);
    await hand.wait(300);
    await hand.click('.menu-item', item);
  };
  await hand.wait(1200);
  await hand.click('#message-8 .message-reactions button');
  await hand.wait(900);
  await menu(7, 'Edit');
  await hand.wait(500);
  await hand.type(FIELD, say('The demo is on Tuesday at 10', 'Demonya hari Selasa jam 10'), true);
  await hand.click('.message-field .is-send');
  await hand.wait(1600);
  await send(hand, say('Wrong group, sorry', 'Salah grup, maaf'));
  await hand.wait(500);
  await menu(now.messages.at(-1)!.chat_id, 'Delete');
  await hand.wait(500);
  await hand.click('.dialog .button.is-danger, .dialog .button', 'Delete message');
  await hand.wait(2400);
};
