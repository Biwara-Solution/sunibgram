// Fails when a page loads more code at the start than it may. Run it after "npm run build".
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';

const LIMIT_KB = 200;

// The sizes are of the files in build. Which page needs which file only the build's own notes say.
const manifest = JSON.parse(readFileSync('.svelte-kit/output/client/.vite/manifest.json', 'utf8'));
const app = readFileSync('.svelte-kit/generated/build/client-optimized/app.js', 'utf8');

const keyOf = (end) => {
  const key = Object.keys(manifest).find((name) => name.endsWith(end));
  if (!key) throw new Error(`the build has no ${end}`);
  return key;
};

/** The file of an entry and all that it imports at once. What it imports later does not count. */
function addFiles(key, files) {
  const { file, imports = [] } = manifest[key];
  if (files.has(file)) return;
  files.add(file);
  for (const next of imports) addFiles(next, files);
}

const start = keyOf('runtime/client/entry.js');
// The first file loads the rest of the router right away.
const always = [start, manifest[start].dynamicImports[0], keyOf('client-optimized/app.js'), keyOf('/nodes/0.js')];

// A line of the list of pages: "/(in)/admin": [12,[2,3],[1]]  (the page, its layouts, its error pages).
const pages = [...app.slice(app.indexOf('export const dictionary')).matchAll(/"(\/[^"]*)":\s*\[~?(\d+)(?:,\[([\d,]*)\])?/g)];
if (pages.length < 10) throw new Error(`found only ${pages.length} pages`);

const sizes = new Map();
const size = (file) => {
  if (!sizes.has(file)) sizes.set(file, gzipSync(readFileSync(`build/${file}`)).length / 1024);
  return sizes.get(file);
};

const rows = pages.map(([, page, leaf, layouts]) => {
  const files = new Set();
  const nodes = [leaf, ...(layouts ? layouts.split(',').filter(Boolean) : [])].map((node) => keyOf(`/nodes/${node}.js`));
  for (const key of [...always, ...nodes]) addFiles(key, files);
  return { page, kb: [...files].filter((file) => file.endsWith('.js')).reduce((sum, file) => sum + size(file), 0) };
});
rows.sort((a, b) => b.kb - a.kb);
for (const { page, kb } of rows.slice(0, 5)) console.log(`${kb.toFixed(0)} KB  ${page}`);
if (rows[0].kb < 20) throw new Error('the scripts of the pages were not found');
if (rows[0].kb > LIMIT_KB) {
  console.error(`A page may load ${LIMIT_KB} KB of code. Load what is not needed at once with import().`);
  process.exit(1);
}
