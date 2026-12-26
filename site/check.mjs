// Checks the finished site: node site/check.mjs [--online]
//
// Every link inside the site leads to something, every link to a file of the repository too, nothing
// is loaded from elsewhere, and nothing is in a page that its Content-Security-Policy forbids.
// With --online it also asks every other address whether it is still there.

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { DEMO, REPO, SITE } from './config.mjs';
import { LANGUAGES } from './languages.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..');
const DIST = join(HERE, 'dist');

const problems = [];
const outside = new Map();
const files = readdirSync(DIST, { recursive: true }).map((name) => name.replaceAll('\\', '/'));
const pages = files.filter((name) => name.endsWith('.html') && !name.startsWith('demo/'));
const texts = new Map(pages.map((name) => [name, readFileSync(join(DIST, name), 'utf8')]));

const unescape = (text) =>
  text.replaceAll('&quot;', '"').replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');
const all = (html, pattern) => [...html.matchAll(pattern)].map((match) => unescape(match[1]));

/** The file behind an address of the site, or nothing. */
function fileOf(path) {
  if (path.startsWith('/demo/') && DEMO === null) return null;
  const name = path.endsWith('/') ? `${path}index.html` : path;
  return files.includes(name.slice(1)) && statSync(join(DIST, name)).isFile() ? name.slice(1) : null;
}

function check(page, html, to, { loaded = false } = {}) {
  const say = (what) => problems.push(`${page}: ${what}: ${to}`);
  if (to.startsWith(SITE)) to = to.slice(SITE.length) || '/';
  if (/^[a-z]+:/i.test(to)) {
    if (loaded) return say('this is loaded from elsewhere');
    if (!to.startsWith('https://')) return say('this is no https address');
    if (to.startsWith(`${REPO}/blob/main/`)) {
      const file = decodeURIComponent(to.slice(`${REPO}/blob/main/`.length).split('#')[0]);
      if (!existsSync(join(ROOT, file))) say('the repository has no such file');
      return undefined;
    }
    outside.set(to, page);
    return undefined;
  }
  const [path, anchor] = to.split('#');
  if (path !== '' && !path.startsWith('/')) return say('this address depends on the page');
  const file = path === '' ? page : fileOf(path);
  if (!file) return say('this leads nowhere');
  if (anchor && !(texts.get(file) ?? '').includes(` id="${anchor}"`)) say('there is no such place in the page');
  return undefined;
}

for (const [page, html] of texts) {
  const say = (what) => problems.push(`${page}: ${what}`);
  for (const to of all(html, /<a\b[^>]*\shref="([^"]*)"/g)) check(page, html, to);
  for (const to of all(html, /<link\b[^>]*\shref="([^"]*)"/g)) check(page, html, to, { loaded: true });
  for (const to of all(html, /\ssrc="([^"]*)"/g)) check(page, html, to, { loaded: true });
  for (const to of all(html, /\ssrcset="([^"]*)"/g)) check(page, html, to, { loaded: true });
  for (const to of all(html, /<meta property="og:(?:image|url)" content="([^"]*)"/g)) check(page, html, to);

  if (/<style|\sstyle="|\son\w+="|<script(?![^>]*\ssrc=)/.test(html)) say('has a style or a script inside');
  if ((html.match(/<h1\b/g) ?? []).length !== 1) say('needs exactly one h1');
  if ((html.match(/class="lit"/g) ?? []).length > 1) say('has more than one light');
  if (!LANGUAGES.some(({ lang, dir }) => html.includes(`<html lang="${lang}" dir="${dir}">`))) {
    say('has no language or direction');
  }
  for (const image of html.match(/<img\b[^>]*>/g) ?? []) {
    if (!/\salt="/.test(image) || !/\swidth="\d+" height="\d+"/.test(image)) say(`no alt or no size: ${image}`);
  }
  const ids = all(html, /\sid="([^"]*)"/g);
  for (const id of new Set(ids)) if (ids.filter((each) => each === id).length > 1) say(`has the id ${id} twice`);
  const description = all(html, /<meta name="description" content="([^"]*)"/g)[0] ?? '';
  if (description.length < 20 || description.length > 200) say(`has a description of ${description.length} letters`);

  // Each language names all the others, and each of them names it.
  if (!page.endsWith('404.html')) {
    const own = all(html, /<link rel="canonical" href="([^"]*)"/g)[0];
    const versions = all(html, /<link rel="alternate" hreflang="(?!x-default)[^"]+" href="([^"]*)"/g);
    if (versions.length !== LANGUAGES.length) say('does not name every language');
    for (const to of versions) {
      const other = texts.get(fileOf(to.slice(SITE.length)) ?? '') ?? '';
      if (!other.includes(` href="${own}"`)) say(`${to} does not lead back`);
    }
  }
}

for (const to of all(readFileSync(join(DIST, 'sitemap.xml'), 'utf8'), /<loc>([^<]*)<\/loc>/g)) {
  check('sitemap.xml', '', to);
}
for (const name of ['robots.txt', '_headers', ...LANGUAGES.map(({ path }) => `${path.slice(1)}404.html`)]) {
  if (!files.includes(name)) problems.push(`${name} is missing`);
}
if (/url\(|@import/.test(readFileSync(join(HERE, 'style.css'), 'utf8'))) problems.push('style.css loads something');

if (process.argv.includes('--online')) {
  for (const [to, page] of outside) {
    try {
      let answer = await fetch(to, { method: 'HEAD', signal: AbortSignal.timeout(20_000) });
      if (answer.status === 405 || answer.status === 403) {
        answer = await fetch(to, { signal: AbortSignal.timeout(20_000) });
      }
      // Some sites refuse every program. That says nothing about the page.
      if ([401, 403, 429].includes(answer.status)) console.log(`${answer.status}, please look yourself: ${to}`);
      else if (!answer.ok) problems.push(`${page}: ${answer.status} from ${to}`);
    } catch (error) {
      problems.push(`${page}: no answer from ${to}: ${error.cause?.code ?? error.message}`);
    }
  }
}

for (const problem of problems) console.error(problem);
console.log(`${pages.length} pages, ${outside.size} addresses elsewhere, ${problems.length} problems`);
process.exit(problems.length ? 1 : 0);
