// Which files each page of the build loads at the start. Only the build's own notes say.
import { readFileSync } from 'node:fs';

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
const lines = [...app.slice(app.indexOf('export const dictionary')).matchAll(/"(\/[^"]*)":\s*\[~?(\d+)(?:,\[([\d,]*)\])?/g)];
if (lines.length < 10) throw new Error(`found only ${lines.length} pages`);

export const pages = lines.map(([, page, leaf, layouts]) => {
  const files = new Set();
  const nodes = [leaf, ...(layouts ? layouts.split(',').filter(Boolean) : [])].map((node) => keyOf(`/nodes/${node}.js`));
  for (const key of [...always, ...nodes]) addFiles(key, files);
  return { page, files: [...files].filter((file) => file.endsWith('.js')) };
});
