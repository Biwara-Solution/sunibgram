// Fails when a page loads more code at the start than it may. Run it after "npm run build".
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { pages } from './pages.mjs';

const LIMIT_KB = 200;

const sizes = new Map();
const size = (file) => {
  if (!sizes.has(file)) sizes.set(file, gzipSync(readFileSync(`build/${file}`)).length / 1024);
  return sizes.get(file);
};

const rows = pages.map(({ page, files }) => ({ page, kb: files.reduce((sum, file) => sum + size(file), 0) }));
rows.sort((a, b) => b.kb - a.kb);
for (const { page, kb } of rows.slice(0, 5)) console.log(`${kb.toFixed(0)} KB  ${page}`);
if (rows[0].kb < 20) throw new Error('the scripts of the pages were not found');
if (rows[0].kb > LIMIT_KB) {
  console.error(`A page may load ${LIMIT_KB} KB of code. Load what is not needed at once with import().`);
  process.exit(1);
}
