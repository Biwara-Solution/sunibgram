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
  'this is still being sent': 'This is still being sent. Try again in a moment.',
  "posts from private accounts can't be reposted": 'This account is private, so its posts stay there.',
  'only the author can repost a 24-hour post': 'Only the author can repost a 24-hour post.',
  'only the author can quote a 24-hour post': 'Only the author can quote a 24-hour post.',
  'poll has ended': 'This poll is over.',
  'poll not found': 'This poll was deleted.',
  'community not found': 'This community was deleted.',
  'community name already taken': 'Another community has this name.',
  'community is private, send a join request instead': 'This community is private now. Ask to join.',
  'community is not private, use join instead': 'This community is open now. You can join.',
  'forbidden: you are banned from this community': 'An admin banned your account here.',
  'take the admin role first': 'They are an admin now. Take the admin role first.',
  'ban not found': 'Another admin already lifted this ban.',
  'invitee is banned from this community': 'Someone you invited is banned here.',
  'this account was closed by an admin': 'An admin closed this account. The reason is in your email.',
  'this account cannot be closed': 'This account cannot be closed. It is an admin, or it is closed already.',
  'this account is not closed': 'Another admin already opened it.',
  'you are the only admin of the app': 'You are the only admin of Sunibgram. Make someone else an admin first.',
  'you are the only admin': 'You are the only admin. Make someone else an admin first.',
  'member not found': 'They already left.',
  'maximum of 3 pinned communities reached': 'You can keep 3 communities on top.',
  'event not found': 'This event was deleted.',
  'event is not open': 'This event is not open.',
  'event has already ended': 'This event is over.',
  'event can no longer be edited': 'This event can no longer be changed.',
  'you must join the event before posting': 'Join the event first.',
  'document must be a .pdf, .doc or .docx file': 'Choose a PDF or Word document.',
  'community event not found': 'This event was deleted.',
  'comment not found': 'This comment was deleted.',
  'invitee is not a member of this community': 'Someone you invited left the community.',
  'collection name already exists': 'You already have a collection with this name.',
  'collection limit reached': 'You can have 50 collections.',
  'feed name already exists': 'You already have a feed with this name.',
  'feed limit reached': 'You can have 20 feeds.',
  'a feed has up to 50 people': 'A feed can have 50 people.',
  'feed not found': 'This feed was deleted.',
  'request not found': 'This request was taken back.',
  'join request does not exist': 'This request was taken back.',
  'join request is already APPROVED': 'Another admin accepted them.',
  'join request is already DECLINED': 'Another admin declined them.',
  'image must be jpg, jpeg, png, or webp': 'Only JPG, PNG and WebP pictures work here.',
  'file must be 5 MB or less': 'This file is too big. The limit is 5 MB.',
  'file must be 10 MB or less': 'This file is too big. The limit is 10 MB.',
  'file must be 20 MB or less': 'This file is too big. The limit is 20 MB.',
  'file must be 25 MB or less': 'This file is too big. The limit is 25 MB.',
  'file is empty': 'This file is empty.',
  'only image, video, and audio files are allowed': 'Only photos, videos and sound files work here.',
  'chat room not found': 'This conversation was deleted.',
  'chat not found': 'This message was deleted.',
  'group is full': 'A group can have 100 people.',
  'post is empty': 'Write something first.',
  'name is already used': 'This name is already used.',
  'report was already answered': 'Another admin already closed this report.',
  'the organiser changed this event, open it again': 'The organiser changed this event. Open it again.',
  'this person already has an open report about the same thing': 'This person already has an open report about the same thing.',
  'event is not waiting for this answer any more': 'Another admin already answered.',
};

/** A short reason for a failed action. */
export function errorText(error: unknown, fallback = 'That did not work. Try again.'): string {
  if (!(error instanceof ApiError)) return fallback;
  if (error.status === 0) return navigator.onLine ? 'No connection.' : 'You are offline.';
  if (error.status === 429) return 'Too many tries. Wait a minute.';
  if (error.status === 413) return 'The files are too big.';
  return TEXTS[error.message] ?? fallback;
}
