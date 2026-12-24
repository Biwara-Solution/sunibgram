import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { basename, dirname } from 'node:path/posix';
import { test } from 'vitest';

const files = (root: string) =>
  readdirSync(root, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && /\.(ts|svelte)$/.test(entry.name))
    .map((entry) => `${entry.parentPath}/${entry.name}`.replaceAll('\\', '/'));
const source = files('src');
const imports = (file: string) =>
  [...readFileSync(file, 'utf8').matchAll(/(?:from|import)\s*\(?\s*'([^']+)'/g)].map((found) => found[1]);
const wrong = (list: string[], text: string) => assert.deepEqual(list, [], text);

test('no file is too long', () => {
  const lines = (file: string) => readFileSync(file, 'utf8').split('\n').length - 1;
  wrong(
    [...source.filter((f) => lines(f) > 400), ...files('tests').filter((f) => lines(f) > 600)],
    'Split these files by use case: 400 lines at most, 600 for a test',
  );
});

test('a folder has the name of what it does', () => {
  const vague = /\/(utils|helpers|common|shared|misc)\//;
  wrong(source.filter((f) => vague.test(f)), 'Give these folders the name of their use case');
});

test('ui and platform know no feature', () => {
  for (const [part, others] of [
    ['ui', /features\//],
    ['platform', /(features|ui)\//],
  ] as const) {
    const inside = source.filter((f) => f.startsWith(`src/lib/${part}/`));
    wrong(inside.filter((f) => imports(f).some((path) => others.test(path))), `Move these out of ${part}`);
  }
});

test('routes only put features together', () => {
  wrong(source.filter((f) => f.startsWith('src/routes/') && !basename(f).startsWith('+')), 'Move these to a feature');
});

test('a test lies in the folder of what it tests', () => {
  const folders = new Set(source.map((f) => dirname(f).replace(/^src\/lib\/(features\/)?/, '')));
  wrong(
    files('tests').filter(
      (f) => dirname(f) !== 'tests' && !f.startsWith('tests/browser/') && !folders.has(dirname(f).slice(6)),
    ),
    'There is no such feature or use case',
  );
});
