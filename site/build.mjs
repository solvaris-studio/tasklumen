// Builds the site into `dist/`: node site/build.mjs [--offline]
//
// It needs Node.js 20 or newer and nothing else. The newest version, its files and their checksums
// come from CHANGELOG.md and GitHub. With --offline the changelog alone decides: only for working on
// the pages, never for publishing.

import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { DEMO, SITE } from './config.mjs';
import { newest } from './lib/release.mjs';
import { site } from './pages.mjs';
import en from './text/en.mjs';
import he from './text/he.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..');
const DIST = join(HERE, 'dist');

const read = (...parts) => readFileSync(join(...parts), 'utf8').replaceAll('\r\n', '\n');

function write(name, content) {
  const file = join(DIST, name);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}

/** Stops if one language has words that the other has not. */
function sameNames(a, b, path = 'text') {
  if (typeof a !== typeof b || Array.isArray(a) !== Array.isArray(b)) throw new Error(`${path} differs`);
  if (typeof a !== 'object') return;
  for (const name of new Set([...Object.keys(a), ...Object.keys(b)])) {
    if (!(name in a) || !(name in b)) throw new Error(`${path}.${name} is only in one language`);
    sameNames(a[name], b[name], `${path}.${name}`);
  }
}

/** The size of a WebP picture, in points of the page: the wide ones have two pixels for each. */
function webpSize(bytes, name) {
  const kind = bytes.toString('latin1', 12, 16);
  let size;
  if (kind === 'VP8L') {
    const bits = bytes.readUInt32LE(21);
    size = [(bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1];
  } else if (kind === 'VP8 ') size = [bytes.readUInt16LE(26) & 0x3fff, bytes.readUInt16LE(28) & 0x3fff];
  else if (kind === 'VP8X') size = [bytes.readUIntLE(24, 3) + 1, bytes.readUIntLE(27, 3) + 1];
  else throw new Error(`${name} is no WebP picture`);
  return { width: Math.round(size[0] / 2), height: Math.round(size[1] / 2) };
}

const assets = new Map();
/** Copies a file to /assets/ under a name with its hash, so that browsers can keep it for ever. */
function asset(name) {
  if (!assets.has(name)) {
    const bytes = readFileSync(join(HERE, name));
    const hash = createHash('sha256').update(bytes).digest('hex').slice(0, 10);
    const end = extname(name);
    const url = `/assets/${basename(name, end)}.${hash}${end}`;
    write(url.slice(1), bytes);
    assets.set(name, { url, ...(end === '.webp' ? webpSize(bytes, name) : {}) });
  }
  return assets.get(name);
}

function headers() {
  const policy = [
    "default-src 'none'",
    "style-src 'self'",
    "img-src 'self'",
    ...(DEMO ? ["script-src 'self'", "frame-src 'self'"] : []),
    "base-uri 'none'",
    "form-action 'none'",
    "frame-ancestors 'none'",
  ];
  const lines = [
    '/*',
    `  Content-Security-Policy: ${policy.join('; ')}`,
    '  X-Content-Type-Options: nosniff',
    '  Referrer-Policy: no-referrer',
    '  Permissions-Policy: camera=(), geolocation=(), microphone=(), payment=(), usb=()',
    '  Cross-Origin-Opener-Policy: same-origin',
    '  Strict-Transport-Security: max-age=31536000',
    '/assets/*',
    '  Cache-Control: public, max-age=31536000, immutable',
  ];
  if (DEMO) {
    // The demo is WebAssembly in a frame of the home page: see apps/web-demo/README.md.
    const own = [
      "default-src 'none'",
      "script-src 'self' 'wasm-unsafe-eval'",
      "style-src 'self'",
      "connect-src 'self'",
      "base-uri 'none'",
      "form-action 'none'",
      "frame-ancestors 'self'",
    ];    lines.push('/demo/*', '  ! Content-Security-Policy', `  Content-Security-Policy: ${own.join('; ')}`);
  }
  return `${lines.join('\n')}\n`;
}

const sitemap = (pages) => `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages
  .map(
    ({ at, languages }) => `<url>
<loc>${SITE}${at}</loc>
${Object.entries(languages)
  .map(([lang, to]) => `<xhtml:link rel="alternate" hreflang="${lang}" href="${SITE}${to}"/>`)
  .join('\n')}
</url>`,
  )
  .join('\n')}
</urlset>
`;

sameNames(en, he);
rmSync(DIST, { recursive: true, force: true });

const offline = process.argv.includes('--offline');
const changelog = read(ROOT, 'CHANGELOG.md');
const release = await newest(changelog, { offline });

const privacy = read(ROOT, 'PRIVACY.md');
const translated = read(HERE, 'text/privacy.he.md');
const docs = (lang) => ({
  help: read(HERE, `text/help.${lang}.md`),
  signing: read(HERE, `text/signing.${lang}.md`),
  privacySite: read(HERE, `text/privacy-site.${lang}.md`),
  privacy: lang === 'en' ? privacy : translated,
  outdated: lang !== 'en' && !translated.includes(createHash('sha256').update(privacy).digest('hex')),
});
if (docs('he').outdated) console.log('PRIVACY.md is newer than text/privacy.he.md. The Hebrew page says so.');

const pages = [
  [en, he],
  [he, en],
].flatMap(([text, other]) => site({ text, other, release, changelog, docs: docs(text.lang), asset }));
for (const { file, html } of pages) write(file, html);

write('sitemap.xml', sitemap(pages.filter((page) => page.at)));
write('robots.txt', `User-agent: *\nAllow: /\n\nSitemap: ${SITE}/sitemap.xml\n`);
write('_headers', headers());
for (const lang of ['en', 'he']) write(`share.${lang}.png`, readFileSync(join(HERE, `images/share.${lang}.png`)));
write('favicon.svg', readFileSync(join(ROOT, 'assets/logo/app.svg')));
write('favicon.ico', readFileSync(join(ROOT, 'assets/logo/app.ico')));
if (DEMO) {
  const demo = join(ROOT, DEMO);
  if (!existsSync(join(demo, 'frame.html'))) throw new Error(`There is no finished demo in ${DEMO}`);
  cpSync(demo, join(DIST, 'demo'), { recursive: true });
}

console.log(`${pages.length} pages for version ${release.version} are in site/dist${offline ? ' (offline, not for publishing)' : ''}`);
