/** A piece of a text: plain, bold or a link. */
export interface Word {
  text: string;
  isBold?: boolean;
  to?: string;
}
const MARK = /\*\*(.+?)\*\*|\[(.+?)\]\((.+?)\)/g;

/** Reads **bold** and [a link](/about) in a text of ours. */
export function words(text: string): Word[] {
  const found: Word[] = [];
  let at = 0;
  for (const mark of text.matchAll(MARK)) {
    if (mark.index > at) found.push({ text: text.slice(at, mark.index) });
    found.push(mark[1] ? { text: mark[1], isBold: true } : { text: mark[2]!, to: mark[3]! });
    at = mark.index + mark[0].length;
  }
  if (at < text.length) found.push({ text: text.slice(at) });
  return found;
}

/** The same text for machines, without the marks. */
export const plainWords = (text: string) =>
  words(text)
    .map((word) => word.text)
    .join('');
