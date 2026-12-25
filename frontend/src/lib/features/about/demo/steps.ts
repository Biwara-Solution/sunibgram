import type { Hand } from './hand.ts';

/** The first scene of a round is already on its page. The others go there like a person does. */
export type Steps = (hand: Hand, isFirst: boolean) => Promise<void>;

/** Follows the menu that is on the screen: the one at the side, or on a phone the one behind the button. */
export async function openPage(hand: Hand, href: string) {
  await hand.find('.side, .bottom-bar, .message-field');
  const link = `.side a[href="${href}"], .bottom-bar a[href="${href}"]`;
  // An open conversation on a phone has no menu.
  if (!hand.see('.side, .bottom-bar')) await hand.click('a[aria-label^="Back"], button[aria-label^="Back"]');
  if (hand.see(link)) return hand.click(link);
  const menu = '.top-bar [aria-label="Open menu"]';
  if (!hand.see(menu)) await hand.click('.bottom-bar a[href="/"]');
  await hand.click(menu);
  await hand.wait(250);
  await hand.click(`.drawer a[href="${href}"]`);
}

/** Only the own profile has a link to them. */
export async function openInsights(hand: Hand) {
  await openPage(hand, '/profile');
  await hand.wait(1300);
  await hand.click('a[href="/insights"]');
}

export async function goHome(hand: Hand) {
  await openPage(hand, '/');
  await hand.wait(500);
  if (window.scrollY > 0) await hand.toTop();
}

export async function writePost(hand: Hand, text: string) {
  await hand.click('.side button, .bottom-bar button', 'New post');
  await hand.type('.dialog textarea', text);
}

export async function sendPost(hand: Hand) {
  await hand.click('.dialog .button.is-solid', 'Post');
  await hand.wait(700);
}

/** Opens the menu of a post and takes one line of it. */
export async function postMenu(hand: Hand, id: number, item: string) {
  await hand.click(`[data-post-id="${id}"] button[aria-label="More options for this post"]`);
  await hand.wait(350);
  await hand.click('.menu-item', item);
}
