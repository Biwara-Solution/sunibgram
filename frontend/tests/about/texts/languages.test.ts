import assert from 'node:assert/strict';
import { test } from 'vitest';

type Texts = Record<string, Record<string, unknown>>;
const english: Texts = import.meta.glob('../../../src/lib/features/about/texts/en/*.ts', { eager: true });
const indonesian: Texts = import.meta.glob('../../../src/lib/features/about/texts/id/*.ts', { eager: true });

/** The names of all parts, and where a text leads, without the words. */
const shape = (value: unknown): unknown => {
  if (Array.isArray(value)) return value.map(shape);
  if (typeof value !== 'object' || value === null) return typeof value;
  return Object.fromEntries(
    Object.entries(value).map(([key, part]) => [key, ['to', 'id', 'slug', 'date'].includes(key) ? part : shape(part)]),
  );
};

test('a page has the same parts in both languages', () => {
  assert.equal(Object.keys(english).length, Object.keys(indonesian).length);
  for (const [file, texts] of Object.entries(english)) {
    assert.deepEqual(shape({ ...indonesian[file.replace('/en/', '/id/')] }), shape({ ...texts }), file);
  }
});

test('no text has a long dash or an exclamation mark', () => {
  for (const [file, texts] of Object.entries({ ...english, ...indonesian })) {
    assert.deepEqual(JSON.stringify(texts).match(/.{0,30}[–—!].{0,10}/g), null, file);
  }
});
