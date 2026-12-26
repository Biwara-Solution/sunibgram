/** What each thing counts in For you, against 1 for a like. The same numbers as in backend/src/features/posts/for_you/rank.rs. */
export const WEIGHTS = {
  reply: 8,
  share: 5,
  follow: 5,
  save: 4,
  profile: 2,
  time: 2,
  like: 1,
  skip: -3,
  hide: -8,
  report: -20,
};

/** After this many hours a post has half of its strength. */
const HALF_LIFE = 12;
export const strengthAfter = (hours: number) => 1 / (1 + hours / HALF_LIFE);
