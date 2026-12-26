import { say } from './samplePeople.ts';
import { goHome, openInsights, openPage, postMenu, sendPost, writePost, type Steps } from './steps.ts';

const friedRice = () => say('Fried rice', 'Nasgor');

export const feed: Steps = async (hand) => {
  await hand.wait(1100);
  await hand.click('[data-post-id="101"] button[aria-label^="Like"]');
  await hand.wait(500);
  await hand.click('[data-post-id="102"] .poll-option', friedRice());
  await hand.wait(1600);
};

export const reply: Steps = async (hand, isFirst) => {
  if (!isFirst) await hand.click('[data-post-id="104"] .post-text');
  await hand.wait(1200);
  await hand.type('.reply-box textarea', '@rak');
  await hand.pick('raka.adi');
  await hand.type('.reply-box textarea', say('breathe, then blame the projector', 'tarik napas, lalu salahkan proyektornya'));
  await hand.click('.reply-box .button.is-solid');
  await hand.wait(1300);
  await hand.click('[data-post-id="201"] button[aria-label^="Like"]');
  await hand.wait(1800);
};

export const repost: Steps = async (hand, isFirst) => {
  if (!isFirst) await goHome(hand);
  const more = '[data-post-id="101"] button[aria-label^="Repost or quote"]';
  await hand.wait(1000);
  await hand.click(more);
  await hand.click('.menu-item', 'Repost');
  await hand.wait(1100);
  await hand.click(more);
  await hand.click('.menu-item', 'Quote');
  await hand.type('.dialog textarea', say('Saving a seat for whoever brings coffee.', 'Yang bawa kopi, kursinya aku jagain.'));
  await hand.wait(500);
  await sendPost(hand);
  await hand.toTop();
  await hand.wait(2400);
};

export const poll: Steps = async (hand, isFirst) => {
  if (!isFirst) await goHome(hand);
  await hand.wait(900);
  // In the long round the vote is in already.
  if (hand.see('button.poll-option', friedRice()) && isFirst) {
    await hand.click('[data-post-id="102"] .poll-option', friedRice());
    await hand.wait(1700);
  }
  await writePost(hand, say('Study tonight or sleep?', 'Malam ini belajar atau tidur?'));
  await hand.click('button[aria-label="Add a poll"]');
  await hand.type('.poll-fields .field:nth-of-type(1) input:not([type="file"])', say('Study', 'Belajar'));
  await hand.type('.poll-fields .field:nth-of-type(2) input:not([type="file"])', say('Sleep', 'Tidur'));
  await hand.wait(400);
  await sendPost(hand);
  await hand.toTop();
  await hand.wait(2400);
};

export const day: Steps = async (hand, isFirst) => {
  if (!isFirst) await goHome(hand);
  await hand.wait(900);
  await writePost(hand, say('Free cake at the lobby until it is gone.', 'Ada kue gratis di lobi sampai habis.'));
  await hand.click('button[aria-label="Gone after 24 hours"]');
  await hand.wait(1500);
  await sendPost(hand);
  await hand.toTop();
  await hand.wait(2600);
};

export const insights: Steps = async (hand, isFirst) => {
  if (!isFirst) await openInsights(hand);
  await hand.wait(1800);
  await hand.choose('.insight-top select', '7');
  await hand.wait(1800);
  await hand.scroll(330);
  await hand.wait(2400);
  await hand.scroll(-330);
  await hand.choose('.insight-top select', '90');
  await hand.wait(1800);
};

export const faculty: Steps = async (hand, isFirst) => {
  if (!isFirst) {
    if (hand.see('.side')) await openPage(hand, '/faculty');
    else {
      // A phone has the feeds in a row above the posts, not in the menu.
      await goHome(hand);
      await hand.click('.feed-links a[href="/faculty"]');
    }
  }
  await hand.wait(1500);
  await hand.click('[data-post-id="321"] button[aria-label^="Like"]');
  await hand.wait(900);
  await hand.scroll(260);
  await hand.wait(2200);
};

export const ownFeed: Steps = async (hand, isFirst) => {
  if (isFirst) await hand.wait(1000);
  await hand.click('button[aria-label="Make a feed"]');
  await hand.type('.feed-form input[data-autofocus]', say('Quiz week', 'Minggu kuis'));
  const topic = '.dialog input[placeholder^="Type a word"]';
  await hand.type(topic, say('quiz', 'kuis'));
  await hand.press(topic, 'Enter');
  await hand.click('.dialog .pick-row', 'yoga.s');
  await hand.wait(300);
  await hand.click('.dialog [role="switch"]');
  await hand.wait(500);
  await hand.click('.dialog .button.is-solid', 'Make feed');
  await hand.wait(2600);
};

export const saved: Steps = async (hand, isFirst) => {
  if (!isFirst) await goHome(hand);
  await hand.wait(900);
  await hand.click('[data-post-id="101"] button[aria-label="Save"]');
  await hand.wait(500);
  await hand.click('[data-sonner-toast] button', 'Add to a collection');
  await hand.click('.dialog .button', 'New collection');
  await hand.type('.dialog input[data-autofocus]', say('Study rooms', 'Tempat belajar'));
  await hand.click('.dialog .button.is-solid', 'Create collection');
  await hand.wait(1000);
  await hand.click('.dialog button', 'Done');
  await openPage(hand, '/bookmarks');
  await hand.wait(900);
  await hand.click('a[href^="/bookmarks/collections/"]');
  await hand.wait(2400);
};

export const columns: Steps = async (hand, isFirst) => {
  if (!isFirst) {
    // The app has columns only in a wide window.
    if (window.innerWidth < 1100) return;
    await goHome(hand);
    await hand.click('button[aria-label="Feed options"]');
    await hand.wait(300);
    await hand.click('.menu-item', 'Open columns');
  }
  await hand.wait(1700);
  await hand.scroll(280, await hand.find('.board-scroll'));
  await hand.wait(500);
  await hand.click('.board-add button', 'My faculty');
  await hand.wait(1100);
  await hand.click('button[aria-label="Options for My faculty"]');
  await hand.wait(300);
  await hand.click('.menu-item', 'Move left');
  await hand.wait(2600);
};

export const why: Steps = async (hand) => {
  await hand.wait(1000);
  await postMenu(hand, 101, 'Why you see this');
  await hand.wait(2800);
  await hand.click('.dialog button[aria-label="Close"], .dialog button', 'Close');
  await hand.wait(500);
  await postMenu(hand, 104, 'Why you see this');
  await hand.wait(2800);
};

export const hide: Steps = async (hand) => {
  await hand.wait(1000);
  await postMenu(hand, 101, 'Not interested');
  await hand.wait(2400);
  await hand.click('.column button', 'Undo');
  await hand.wait(2200);
};
