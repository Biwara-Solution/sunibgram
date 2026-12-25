import { plainWords } from '#lib/features/about/reading/words.ts';
import type { HelpText, Row } from '#lib/features/about/texts/page.ts';

const plain = (text: string) => text.toLowerCase().replaceAll('’', "'");

/** The parts with the questions that have every word of the search in them. Without a word, all of them. */
export function findQuestions(parts: HelpText['parts'], search: string): HelpText['parts'] {
  const words = plain(search).split(/\s+/).filter(Boolean);
  const isFound = (row: Row, part: string) => {
    const text = plain(`${part} ${row.name} ${plainWords(row.text)}`);
    return words.every((word) => text.includes(word));
  };
  return parts
    .map((part) => ({ ...part, questions: part.questions.filter((row) => isFound(row, part.name)) }))
    .filter((part) => part.questions.length > 0);
}
