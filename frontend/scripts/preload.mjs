// Names the files of Home in 200.html, so a first visit asks for all of them at once and not in two waves.
// Part of "npm run build".
import { readFileSync, writeFileSync } from 'node:fs';
import { brotliCompressSync, gzipSync } from 'node:zlib';
import { pages } from './pages.mjs';

const at = 'build/200.html';
const html = readFileSync(at, 'utf8');
const home = pages.find(({ page }) => page === '/(in)/(app)');
if (!home || !html.includes('</head>')) throw new Error('Home or 200.html is not in the build');
const links = home.files
  .filter((file) => !html.includes(file))
  .map((file) => `<link href="/${file}" rel="modulepreload">`);
const full = html.replace('</head>', `${links.join('')}</head>`);
writeFileSync(at, full);
writeFileSync(`${at}.gz`, gzipSync(full));
writeFileSync(`${at}.br`, brotliCompressSync(full));
console.log(`200.html names ${links.length} more files of Home`);
