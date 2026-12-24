import type { ExplorePerson } from '#lib/features/explore/found.ts';

/** The line under a name: how you know this person, or else what they say about themselves. */
export function aboutPerson(person: ExplorePerson, myFaculty?: string): string {
  const { isFollowing, followsYou, mutualCount, faculty, bio, name } = person;
  if (followsYou) return isFollowing ? 'You follow each other' : 'Follows you';
  if (mutualCount === 1) return '1 person you follow follows them';
  if (mutualCount > 1) return `${mutualCount} people you follow follow them`;
  if (faculty && faculty === myFaculty) return 'In your faculty';
  return bio?.trim().split('\n')[0] || name;
}
