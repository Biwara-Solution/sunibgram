/** 3300 is "3.3K", so a large number never breaks the row it is in. */
/** 3300 is "3.3K", so a large number never breaks the row it is in. */
export function shortCount(n: number): string {
  if (n < 1000) return String(n);
  const [value, unit] = n < 999_950 ? [n / 1000, 'K'] : [n / 1_000_000, 'M'];
  return `${value < 100 ? Math.floor(value * 10) / 10 : Math.floor(value)}${unit}`;
}
