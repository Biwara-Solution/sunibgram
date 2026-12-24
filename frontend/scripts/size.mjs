// Fails when a page loads more code at the start than it may. Run it after "npm run build".
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const LIMIT_KB = 320;
const folder = '.next/server/app';
const sizes = new Map();
const size = (src) => {
  if (!sizes.has(src)) sizes.set(src, gzipSync(readFileSync(join('.next', src.replace('/_next/', '')))).length / 1024);
  return sizes.get(src);
};

const pages = readdirSync(folder, { recursive: true }).filter((file) => String(file).endsWith('.html'));
if (pages.length < 10) throw new Error(`found only ${pages.length} pages in ${folder}`);
const rows = pages.map((page) => {
  const html = readFileSync(join(folder, page), 'utf8');
  // Browsers that know modules skip the "nomodule" one.
  const scripts = [...html.matchAll(/<script\b[^>]*>/g)].map(([tag]) => tag).filter((tag) => !/nomodule/i.test(tag));
  const files = new Set(scripts.flatMap((tag) => /src="(\/_next\/static\/[^"?]+\.js)/.exec(tag)?.[1] ?? []));
  return { page, kb: [...files].reduce((sum, src) => sum + size(src), 0) };
});
rows.sort((a, b) => b.kb - a.kb);
for (const { page, kb } of rows.slice(0, 5)) console.log(`${kb.toFixed(0)} KB  ${page}`);
if (rows[0].kb < 50) throw new Error('the scripts of the pages were not found');
if (rows[0].kb > LIMIT_KB) {
  console.error(`A page may load ${LIMIT_KB} KB of code. Load what is not needed at once with next/dynamic.`);
  process.exit(1);
}
