// The pages of the site. The words are in `text/`, the look is in `style.css`.

import { DEMO, MEASURED, REPO, SITE } from './config.mjs';
import { escape, inline, markdown } from './lib/markdown.mjs';
import { versions } from './lib/release.mjs';

/** Puts values into `{name}`. A name without a value stops the build. */
export function fill(text, values) {
  return text.replace(/\{(\w+)\}/g, (_, name) => {
    if (values[name] == null) throw new Error(`Nothing for {${name}} in: ${text.slice(0, 80)}`);
    return values[name];
  });
}

const REPO_FILE = /^(?!https?:|\/|#)[\w./-]+/;

/** Everything one language needs. `asset` gives the address of a picture or a style with its hash. */
export function site({ text, languages, release, changelog, docs, asset }) {
  const others = languages.filter((each) => each !== text);
  const day = (date) =>
    new Intl.DateTimeFormat(text.lang, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(date));
  const values = { repo: REPO, version: release.version, date: day(release.date), page: release.page };

  // Links of the site stay in the language of the page; links of the repository lead to GitHub.
  const link = (to) => {
    if (to.startsWith('/')) return text.path + to.slice(1);
    return REPO_FILE.test(to) ? `${REPO}/blob/main/${to}` : to;
  };
  // "0.10%" as the language writes it, like the app does: "0,10%", "0,10 %".
  const number = (value) => {
    if (!/^[\d.]+%$/.test(value) || !['de', 'es', 'fr', 'pt', 'ru'].includes(text.code)) return value;
    const comma = value.replace('.', ',');
    return ['de', 'fr', 'ru'].includes(text.code) ? comma.replace('%', '\u00a0%') : comma;
  };
  // In Hebrew, "0.1.0-beta.8" and "249 ms" keep their own order: each value stands between the two
  // characters that isolate it. Addresses stay as they are.
  const own = (more) =>
    Object.fromEntries(
      Object.entries({ ...values, ...more }).map(([name, value]) => [
        name,
        text.dir === 'rtl' && !/^https:/.test(value) ? `\u2068${value}\u2069` : number(value),
      ]),
    );
  const words = (source, more) => inline(fill(source, own(more)), { link });
  const plain = (source, more) => escape(fill(source, own(more)));
  const doc = (name, options) => markdown(fill(docs[name], own()), { link, ...options });
  const list = (items) => `<ul>\n${items.map((item) => `<li>${words(item)}</li>`).join('\n')}\n</ul>`;

  function picture(name, alt, { phone = false, first = false } = {}) {
    const source = (kind, theme) => asset(`images/${name}.${kind}.${text.code}.${theme}.webp`);
    const wide = source('wide', 'light');
    const size = (file) => `width="${file.width}" height="${file.height}"`;
    const small = (theme, query) => {
      const file = source('phone', theme);
      return `<source media="(max-width: 640px)${query}" srcset="${file.url}" ${size(file)}>\n`;
    };
    return `<picture>
${phone ? small('dark', ' and (prefers-color-scheme: dark)') + small('light', '') : ''}<source media="(prefers-color-scheme: dark)" srcset="${source('wide', 'dark').url}" ${size(wide)}>
<img class="window" src="${wide.url}" ${size(wide)} alt="${escape(alt)}" ${first ? 'fetchpriority="high"' : 'loading="lazy"'}>
</picture>`;
  }

  /**
   * The head of a page, as the app opens: one sentence with one light. The light marks what the
   * sentence is about, runs into the margin and stands there as a column (`system.md` 2).
   */
  const finding = ([before, subject], lead) => `<header class="finding">
<h1><span>${plain(before)}</span>${['zh', 'ja'].includes(text.code) ? '' : ' '}<span class="last"><strong class="lit">${plain(subject)}</strong></span></h1>
<p class="lead">${words(lead)}</p>
</header>`;

  function home() {
    const t = text.home;
    const m = MEASURED;
    const measured = {
      ...m,
      othersLow: m.others[0],
      othersHigh: m.others[1],
    };
    const names = Object.keys(t.story);
    const file = (kind, arch, main) => {
      const { url, name, size } = release.files[kind][arch];
      const label = plain(t.fileLabel[kind], { arch: arch === 'x64' ? 'x64' : 'ARM64' });
      const weight = size ? ` <span class="size" dir="ltr">${Math.round(size / 1024 ** 2)} MB</span>` : '';
      return `<a class="button${main ? ' main' : ''}" href="${url}" title="${name}">${label}${weight}</a>`;
    };
    const sums = Object.values(release.files)
      .flatMap((archs) => Object.values(archs))
      .filter((each) => each.sha256)
      .map((each) => `<dt><code dir="ltr">${each.name}</code></dt>\n<dd><code dir="ltr">${each.sha256}</code></dd>`);

    // The demo runs in the place of the first picture, which shows what it begins with.
    const demo = `<div class="demo" id="demo">
<p class="get"><a class="button" href="/demo/frame.html" data-title="${plain(t.demoFrame)}" data-loading="${plain(t.demoLoading)}" data-ready="${plain(t.demoReady)}" data-failed="${plain(t.demoFailed)}">${plain(t.demoButton)}</a> <span class="quiet" role="status"></span></p>
<p class="quiet">${plain(t.demoText)}</p>
</div>`;
    return `<header class="opening">
<h1>${plain(t.heading)}</h1>
<p class="lead">${words(t.lead)}</p>
<p class="get"><a class="button main" href="#download">${plain(t.get)}</a> <span class="quiet">${plain(t.getNote)}</span></p>
</header>

<fieldset class="stories">
<legend>${plain(t.stories)}</legend>
${names
  .map(
    (name, at) => `<input type="radio" name="story" id="story-${name}"${at === 0 ? ' checked' : ''}>
<label for="story-${name}" data-words="${plain(t.story[name])}">${plain(t.story[name])}</label>`,
  )
  .join('\n')}
<div class="shots">
${names.map((name, at) => `<div class="shot">${picture(name, t.storyAlt[name], { phone: true, first: at === 0 })}</div>`).join('\n')}
</div>
</fieldset>
<p class="quiet">${plain(t.pictures)}</p>
${DEMO ? demo : ''}
<section aria-labelledby="does">
<h2 id="does">${plain(t.does)}</h2>
<div class="beside">
<div>
<h3>${plain(t.lookBack)}</h3>
<p>${words(t.lookBackText)}</p>
</div>
${picture('look-back', t.lookBackAlt)}
</div>
<div class="beside">
<div>
<h3>${plain(t.processes)}</h3>
<p>${words(t.processesText)}</p>
</div>
${picture('processes', t.processesAlt)}
</div>
<div class="three">
${t.more.map(([head, body]) => `<div>\n<h3>${plain(head)}</h3>\n<p>${words(body)}</p>\n</div>`).join('\n')}
</div>
</section>

<section class="split" aria-labelledby="does-not">
<h2 id="does-not">${plain(t.doesNot)}</h2>
${list(t.doesNotList)}
</section>

<section aria-labelledby="download">
<h2 id="download">${plain(t.download)}</h2>
<p>${words(t.version)}</p>
<div class="notice">
<div>
<h3 id="first-start">${plain(t.firstStart)}</h3>
<p>${words(t.firstStartText)}</p>
<p>${words(t.signing)}</p>
</div>
${list(t.firstStartList)}
</div>
<div class="files">
<div>
<h3>${plain(t.setup)}</h3>
<p>${words(t.setupText)}</p>
<p class="buttons">${file('setup', 'x64', true)} ${file('setup', 'arm64')}</p>
</div>
<div>
<h3>${plain(t.portable)}</h3>
<p>${words(t.portableText)}</p>
<p class="buttons">${file('portable', 'x64')} ${file('portable', 'arm64')}</p>
</div>
</div>
<p>${words(t.kindOfPc)}</p>
<details id="check">
<summary>${plain(t.check)}</summary>
<p>${words(t.checkText)}</p>
<pre dir="ltr" tabindex="0"><code>Get-FileHash .\\${release.files.setup.x64.name}</code></pre>
${sums.length ? `<dl>\n${sums.join('\n')}\n</dl>` : ''}
<p>${words(t.checkMore)}</p>
<pre dir="ltr" tabindex="0"><code>gh attestation verify ${release.files.setup.x64.name} --repo ${REPO.split('/').slice(-2).join('/')}</code></pre>
</details>
<p>${words(t.allReleases)}</p>
</section>

<section aria-labelledby="measured">
<h2 id="measured">${plain(t.measured)}</h2>
<p>${words(t.measuredText, measured)}</p>
<table>
<thead>
<tr>${t.measuredHead.map((head) => `<th scope="col">${plain(head)}</th>`).join('')}</tr>
</thead>
<tbody>
${t.measuredRows
  .map(
    ([what, result, how]) =>
      `<tr><th scope="row">${plain(what)}</th><td class="value">${plain(result, measured)}</td><td>${plain(how, measured)}</td></tr>`,
  )
  .join('\n')}
</tbody>
</table>
<p>${words(t.measuredOpen, measured)}</p>
</section>

<section class="split" aria-labelledby="open">
<h2 id="open">${plain(t.open)}</h2>
<div>
<p>${words(t.openText)}</p>
<ul class="row">
${t.openLinks.map(([name, to]) => `<li><a href="${plain(to)}">${plain(name)}</a></li>`).join('\n')}
</ul>
</div>
</section>`;
  }

  function news() {
    const t = text.news;
    const foreign = text.lang === 'en' ? '' : ' lang="en" dir="ltr"';
    const entry = ({ version, date, text: body }, open) => `<details class="version" id="v${version}"${open ? ' open' : ''}>
<summary><h2>${plain(t.version, { version })}</h2> <span class="quiet">${day(date)}</span></summary>
<div class="prose"${foreign}>
${markdown(body, { level: 0, link, prefix: `${version}-` })}
</div>
</details>`;
    const all = versions(changelog);
    const next = all.find((each) => !each.date && each.text);
    return `${finding(t.heading, t.lead)}
${t.language ? `<p class="quiet">${plain(t.language)}</p>` : ''}
${all
  .filter((each) => each.date)
  .map((each) => entry(each, each.version === release.version))
  .join('\n')}
${
  next
    ? `<details class="version" id="next">
<summary><h2>${plain(t.next)}</h2></summary>
<p>${plain(t.nextText)}</p>
<div class="prose"${foreign}>
${markdown(next.text, { link, prefix: 'next-' })}
</div>
</details>`
    : ''
}`;
  }

  function privacy() {
    const t = text.privacy;
    const app = docs.privacy.replace(/^(?:# .+|<!--.+-->)\n/, '');
    return `${finding(t.heading, t.lead)}
<div class="prose">
<h2 id="app">${plain(t.app)}</h2>
${docs.outdated ? `<p>${words(t.outdated)}</p>` : ''}
${markdown(app, { link })}
<h2 id="website">${plain(t.site)}</h2>
${doc('privacySite')}
</div>`;
  }

  const written = (t, name) => `${finding(t.heading, t.lead)}
<div class="prose">
${doc(name)}
</div>`;

  function missing() {
    const t = text.missing;
    const links = [
      [t.home, '/'],
      [text.nav.download, '/#download'],
      [text.nav.news, '/whats-new/'],
      [text.nav.help, '/help/'],
      [text.nav.privacy, '/privacy/'],
    ];
    return `<header class="opening">
<h1>${plain(t.heading)}</h1>
<p class="lead">${plain(t.text)}</p>
</header>
<ul class="prose">
${links.map(([name, to]) => `<li><a href="${link(to)}">${plain(name)}</a></li>`).join('\n')}
</ul>`;
  }

  /** `at` is the address in every language, without the part for the language. */
  function page(at, t, body) {
    const lost = at === null;
    const here = link(at ?? '/');
    const there = (each) => each.path + (at ?? '/').slice(1);
    const nav = [
      ['/#download', text.nav.download],
      ['/whats-new/', text.nav.news],
      ['/help/', text.nav.help],
      ['/privacy/', text.nav.privacy],
    ];
    const addresses = Object.fromEntries(languages.map((each) => [each.lang, there(each)]));
    const share = `${SITE}/share.${text.code}.png`;
    const about = lost
      ? '<meta name="robots" content="noindex">'
      : `<link rel="canonical" href="${SITE}${here}">
${Object.entries(addresses)
  .map(([lang, to]) => `<link rel="alternate" hreflang="${lang}" href="${SITE}${to}">`)
  .join('\n')}
<link rel="alternate" hreflang="x-default" href="${SITE}${addresses.en}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Tasklumen">
<meta property="og:title" content="${plain(t.title)}">
<meta property="og:description" content="${plain(t.description)}">
<meta property="og:url" content="${SITE}${here}">
<meta property="og:image" content="${share}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${plain(text.home.heading)}">
<meta property="og:locale" content="${text.locale}">
${others.map((each) => `<meta property="og:locale:alternate" content="${each.locale}">`).join('\n')}
<meta name="twitter:card" content="summary_large_image">`;

    return {
      at: lost ? null : here,
      file: lost ? `${text.path.slice(1)}404.html` : `${here.slice(1)}index.html`,
      languages: addresses,
      html: `<!doctype html>
<html lang="${text.lang}" dir="${text.dir}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${plain(t.title)}</title>
<meta name="description" content="${plain(t.description)}">
${about}
<meta name="theme-color" media="(prefers-color-scheme: light)" content="#E8ECEA">
<meta name="theme-color" media="(prefers-color-scheme: dark)" content="#1C2220">
<link rel="icon" href="/favicon.ico" sizes="32x32">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="${asset('style.css').url}">
${DEMO && at === '/' ? `<script src="${asset('demo.js').url}" defer></script>\n` : ''}</head>
<body>
<a class="skip" href="#content">${plain(text.skip)}</a>
<div class="bar">
<div class="inner">
<a class="name" href="${link('/')}"><img src="/favicon.svg" width="24" height="24" alt=""> Tasklumen</a>
<nav aria-label="${plain(text.menu)}">
<ul>
${nav.map(([to, name]) => `<li><a href="${link(to)}"${to === at ? ' aria-current="page"' : ''}>${plain(name)}</a></li>`).join('\n')}
<li class="language"><details>
<summary aria-label="${plain(text.language)}: ${plain(text.name)}">${plain(text.name)}</summary>
<ul>
${others.map((each) => `<li><a href="${there(each)}" hreflang="${each.lang}" lang="${each.lang}">${escape(each.name)}</a></li>`).join('\n')}
</ul>
</details></li>
</ul>
</nav>
</div>
</div>
<main id="content" tabindex="-1">
${body}
</main>
<footer>
<div class="inner">
<ul class="row">
<li><a href="${link('/code-signing-policy/')}"${at === '/code-signing-policy/' ? ' aria-current="page"' : ''}>${plain(text.footer.signing)}</a></li>
<li><a href="${link('/privacy/')}">${plain(text.nav.privacy)}</a></li>
<li><a href="${REPO}">${plain(text.footer.source)}</a></li>
<li><a href="${REPO}/security/advisories/new">${plain(text.footer.security)}</a></li>
</ul>
<p>${words(text.footer.maker)}</p>
<p>${words(text.footer.support)}</p>
<p>${words(text.footer.independent)}</p>
</div>
</footer>
</body>
</html>
`,
    };
  }

  return [
    page('/', text.home, home()),
    page('/whats-new/', text.news, news()),
    page('/help/', text.help, written(text.help, 'help')),
    page('/privacy/', text.privacy, privacy()),
    page('/code-signing-policy/', text.signing, written(text.signing, 'signing')),
    page(null, text.missing, missing()),
  ];
}
