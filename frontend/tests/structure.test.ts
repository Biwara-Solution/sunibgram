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

test('the styles keep to the weights and corners of DESIGN.md', () => {
  const styles = readdirSync('src/styles').filter((name) => name.endsWith('.css'));
  const used = styles.flatMap((name) =>
    [...readFileSync(`src/styles/${name}`, 'utf8').matchAll(/(font-weight|border-radius): ([^;]+);/g)].map(
      ([, rule, value]) => ({ name, rule, value }),
    ),
  );
  assert.ok(used.length > 100);
  const fits = ({ name, rule, value }: (typeof used)[number]) =>
    rule === 'font-weight'
      ? /^(400|500|600|inherit)$/.test(value)
      : value.split(' ').every((part) =>
          // 1 px is the end of a thin line. The admin site has the corners of its own layout.
          /^(0|[1248]px|12px|16px|50%|inherit|var\(.+\))$/.test(part) || (name === 'admin.css' && part === '6px'),
        );
  wrong(used.filter((u) => !fits(u)).map(({ name, rule, value }) => `${name} ${rule}: ${value}`), 'Use 400, 500 or 600, and 2, 4, 8 or 12 px');
});
