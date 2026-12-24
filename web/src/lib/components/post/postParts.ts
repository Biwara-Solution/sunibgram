import { getContext, setContext } from 'svelte';

const KEY = Symbol('found words');

/** What the reader searched for. Posts inside show it in bold. */
export const setFoundWords = (words: () => string) => setContext(KEY, words);
export const foundWords = () => getContext<(() => string) | undefined>(KEY) ?? (() => '');
