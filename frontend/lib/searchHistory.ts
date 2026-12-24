// The last words a student searched for. They stay on this device.
const MAX = 8;
const key = (userId: number) => `sunibgram:recent-searches:${userId}`;

export function getRecentSearches(userId: number | undefined): string[] {
  if (!userId || typeof window === 'undefined') return [];
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(key(userId)) ?? '[]');
    return Array.isArray(saved) ? saved.filter((word) => typeof word === 'string') : [];
  } catch {
    return [];
  }
}

export function saveRecentSearches(userId: number | undefined, words: string[]) {
  if (!userId) return;
  try {
    localStorage.setItem(key(userId), JSON.stringify(words.slice(0, MAX)));
  } catch {
    // The storage is full or blocked. Searching still works.
  }
}

export function addRecentSearch(userId: number | undefined, word: string) {
  const others = getRecentSearches(userId).filter((old) => old.toLowerCase() !== word.toLowerCase());
  saveRecentSearches(userId, [word, ...others]);
}
