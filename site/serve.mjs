// Shows `dist/` as Cloudflare Pages would, with its headers: node site/serve.mjs [port]
// It listens on this PC only.

import { createReadStream, existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const DIST = join(dirname(fileURLToPath(import.meta.url)), 'dist');
const PORT = Number(process.argv[2] ?? 4173);
const TYPES = {
  '.css': 'text/css; charset=utf-8',
  '.html': 'text/html; charset=utf-8',
  '.ico': 'image/x-icon',
  '.js': 'text/javascript; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.txt': 'text/plain; charset=utf-8',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
  '.xml': 'application/xml; charset=utf-8',
};

/** The rules of `_headers`: a later one adds to an earlier one, and "! Name" takes a header away. */
function headersFor(path) {
  const found = new Map();
  let applies = false;
  for (const line of readFileSync(join(DIST, '_headers'), 'utf8').split('\n')) {
    if (line.trim() === '') continue;
    if (!line.startsWith(' ')) {
      applies = line.endsWith('*') ? path.startsWith(line.slice(0, -1)) : path === line;
    } else if (applies && line.trim().startsWith('! ')) {
      found.delete(line.trim().slice(2).toLowerCase());
    } else if (applies) {
      const at = line.indexOf(':');
      const name = line.slice(0, at).trim().toLowerCase();
      const value = line.slice(at + 1).trim();
      found.set(name, found.has(name) ? `${found.get(name)}, ${value}` : value);
    }
  }
  return Object.fromEntries(found);
}

function fileFor(path) {
  const file = normalize(join(DIST, path));
  if (file !== DIST && !file.startsWith(DIST + sep)) return null;
  if (!existsSync(file)) return null;
  if (!statSync(file).isDirectory()) return file;
  const index = join(file, 'index.html');
  return existsSync(index) ? index : null;
}

if (!existsSync(join(DIST, '_headers'))) {
  console.error('There is no site/dist. Run: node site/build.mjs');
  process.exit(1);
}

createServer((request, response) => {
  let path;
  try {
    path = decodeURIComponent(new URL(request.url, 'http://127.0.0.1').pathname);
  } catch {
    response.writeHead(400).end();
    return;
  }
  const headers = headersFor(path);
  const file = path === '/_headers' ? null : fileFor(path);
  if (file?.endsWith('index.html') && !path.endsWith('/') && !path.endsWith('.html')) {
    response.writeHead(308, { location: `${path}/` }).end();
    return;
  }
  // The page for a wrong address is the nearest one on the way up, so Hebrew has its own.
  const shown = file ?? join(DIST, path.startsWith('/he/') ? 'he/404.html' : '404.html');
  response.writeHead(file ? 200 : 404, { 'content-type': TYPES[extname(shown)] ?? 'application/octet-stream', ...headers });
  createReadStream(shown).pipe(response);
}).listen(PORT, '127.0.0.1', () => console.log(`http://127.0.0.1:${PORT}/`));
