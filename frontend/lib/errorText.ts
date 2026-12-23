import { ApiError } from './api';

// What the server says, in the words that people read. Anything that is not here gets the text of
// the place that failed, so a technical message never reaches the screen.
const TEXTS: Record<string, string> = {
  blocked: 'You cannot do this with this account.',
  'this account is private': 'This account is private. Follow them first.',
  'not allowed to reply to this thread': 'Only some people can reply to this post.',
  'you must be a member of the community to reply': 'Only members can reply here.',
  'parent thread not found': 'This post was deleted.',
  'thread not found': 'This post was deleted.',
  'community not found': 'This community was deleted.',
  'event not found': 'This event was deleted.',
  'event is not approved': 'This event is not approved yet.',
  'collection name already exists': 'You already have a collection with this name.',
  'collection limit reached': 'You can have 50 collections.',
  'request not found': 'This request was taken back.',
  'join request does not exist': 'This request was taken back.',
  'join request is already APPROVED': 'Another admin accepted them.',
  'join request is already DECLINED': 'Another admin declined them.',
  'post is empty': 'Write something first.',
};

/** A short reason for a failed action. */
export function errorText(error: unknown, fallback = 'Something went wrong. Try again.'): string {
  if (!(error instanceof ApiError)) return fallback;
  if (error.status === 0) return navigator.onLine ? 'No connection.' : 'You are offline.';
  if (error.status === 429) return 'Too many tries. Wait a minute.';
  if (error.status === 413) return 'The files are too big.';
  return TEXTS[error.message] ?? fallback;
}
