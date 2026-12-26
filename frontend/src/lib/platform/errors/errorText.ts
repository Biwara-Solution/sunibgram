import { ApiError } from '#lib/platform/api/api.ts';

// The words for each code of the server. A code that is not here gets the text of the place that
// failed, so a technical message never reaches the screen.
const TEXTS: Record<string, string> = {
  try_again: 'Sunibgram is busy right now. Try again in a moment.',
  blocked: 'You cannot do this with this account.',
  account_private: 'This account is private. Follow them first.',
  cannot_reply: 'Only some people can reply to this post.',
  post_not_found: 'This post was deleted.',
  still_sending: 'This is still being sent. Try again in a moment.',
  author_private: 'This account is private, so its posts stay there.',
  day_post_of_other: 'Only the author can repost or quote a 24-hour post.',
  poll_ended: 'This poll is over.',
  community_not_found: 'This community was deleted.',
  community_name_taken: 'Another community has this name.',
  community_private: 'This community is private now. Ask to join.',
  community_public: 'This community is open now. You can join.',
  banned: 'An admin banned your account here.',
  invitee_banned: 'Someone you invited is banned here.',
  invitee_not_member: 'Someone you invited left the community.',
  account_closed: 'An admin closed this account. The reason is in your email.',
  cannot_close: 'This account cannot be closed. It is an admin, or it is closed already.',
  not_closed: 'Another admin already opened it.',
  event_not_open: 'This event is not open.',
  event_over: 'This event is over.',
  event_closed: 'This event can no longer be changed.',
  event_answered: 'Another admin already answered.',
  event_changed: 'The organiser changed this event. Open it again.',
  join_event_first: 'Join the event first.',
  document_type: 'Choose a PDF or Word document.',
  image_type: 'Only JPG, PNG and WebP pictures work here.',
  file_type: 'Only photos, videos and sound files work here.',
  file_empty: 'This file is empty.',
  file_too_large: 'This file is too big.',
  group_full: 'A group can have 100 people.',
  too_many_people: 'That is too many people at once.',
  too_many_invitees: 'You can invite 200 people.',
  too_many_pins: 'You can keep 3 communities on top.',
  too_many_reactions: 'You can put up to 6 reactions on one message.',
  feed_limit: 'You can have 20 feeds, together with the ones you follow.',
  password_too_long: 'A password can have 72 characters.',
};

/** A short reason for a failed action. */
export function errorText(error: unknown, fallback = 'That did not work. Try again.'): string {
  if (!(error instanceof ApiError)) return fallback;
  if (error.status === 0) return navigator.onLine ? 'No connection.' : 'You are offline.';
  if (error.status === 429) return 'Too many tries. Wait a minute.';
  if (error.status === 413) return 'The files are too big.';
  return TEXTS[error.code] ?? fallback;
}
