# The website

Static pages for `tasklumen.pages.dev`, in the nine languages of the app. Plain Node.js scripts make them: no packages
to install, no framework, and one script in the finished pages, which loads the demo after a click. The pages set
no cookies and load nothing from other servers.

```
cargo xtask web-demo    # makes the demo in target/web-demo, a folder that must not exist yet
node site/build.mjs     # makes site/dist; needs Node.js 20 or newer, and the network
node site/check.mjs     # links, anchors, languages, nothing from elsewhere; --online asks other sites too
node site/serve.mjs     # shows site/dist at http://127.0.0.1:4173/ with its headers
```

`node site/build.mjs --offline` works without the network and leaves out sizes and checksums. It is for
working on the pages, never for publishing. With `TASKLUMEN_SITE_DEMO=off` in the environment, for both
commands, the site is made without the demo and does not mention it. What `cargo xtask web-demo` needs is in the
[README of the demo](../apps/web-demo/README.md).

## What is where

| | |
|---|---|
| `config.mjs` | the address of the site, the switch for the demo, the measured numbers |
| `languages.mjs` | the languages, in the order of the menu |
| `text/en.mjs`, `text/de.mjs` … | all short texts, with the same names in each |
| `text/*.md` | the longer texts: help, code signing policy, privacy of the website |
| `text/privacy.*.md` | the translations of [PRIVACY.md](../PRIVACY.md) |
| `pages.mjs`, `style.css` | the pages and their look |
| `images` | pictures of the app with an invented PC, and the picture for shared links |

The page What is new comes from [CHANGELOG.md](../CHANGELOG.md) and the English page Privacy from
[PRIVACY.md](../PRIVACY.md), each time the site is built.

The newest version comes from `CHANGELOG.md` too: the first one whose files are on GitHub. So a link never
has to be changed for a release, but the site has to be built again after it.

## Put it online

There are two ways. A project that begins with one cannot change to the other; that needs a new project.

### A. Cloudflare builds it from GitHub

1. In the [Cloudflare dashboard](https://dash.cloudflare.com/) open **Workers & Pages**, choose **Create
   application**, and at the bottom of the page the link to Pages.
2. **Import an existing Git repository**, then GitHub. Give Cloudflare access to this repository only.
3. Fill in:

   | | |
   |---|---|
   | Project name | `tasklumen` |
   | Production branch | `main` |
   | Framework preset | None |
   | Build command | `TASKLUMEN_SITE_DEMO=off; export TASKLUMEN_SITE_DEMO; node site/build.mjs && node site/check.mjs` |
   | Build output directory | `site/dist` |

4. **Save and Deploy**.
5. In the project, **Settings** > **Build** > **Branch control**: choose **None** for preview branches. Otherwise
   every branch gets a public address.
6. Leave Web Analytics off. The page Privacy says that the site has no statistics.

This way has no demo, unless the build command makes it too. From then on every change on `main` builds the site. The files of a release appear on GitHub after that, so
**after each release** open **Deployments** and choose **Retry deployment** for the newest one.

### B. From your own PC

```
cargo xtask web-demo
node site/build.mjs
node site/check.mjs --online
npx wrangler@4.177.0 login
npx wrangler@4.177.0 pages project create tasklumen --production-branch main --force
npx wrangler@4.177.0 pages deploy site/dist --project-name tasklumen --branch main
```

`login` opens the browser. It and `project create` are needed once. The last command is needed again after each
release and each change of the site, after the first three. Without `--force`, `project create` makes a project for
Workers instead of Pages.

### Afterwards

- The dashboard shows the address. If it is not `tasklumen.pages.dev` because the name was taken, or if you add a
  domain of your own, change `SITE` in `config.mjs` and build again.
- Look at the headers once: `curl.exe -I https://tasklumen.pages.dev/` has to show `content-security-policy`.

## When something changes

- **The files get signed, or the application for it is sent:** `text/signing.*.md`, the `signing` and `firstStart…`
  texts in `text/*.mjs`, the first questions in `text/help.*.md`, and `README.*.md`.
- **`PRIVACY.md` changes:** every other page says that the English one counts, until its `text/privacy.*.md` is
  up to date. The first line holds the SHA-256 of the `PRIVACY.md` that it translates, with LF at the end of lines.
- **New measurements:** `MEASURED` in `config.mjs`, all together and from one version.
- **The app looks different, or has a new version:** build the demo again. It shows the code of the day it was
  built.
- **The app looks different:** new pictures, see below.
- **A new language:** a file in `text` for each one of `en`, a line in `languages.mjs`, its sentence in
  `tools/share_picture.py`, the pictures, a `README.<language>.md`, and a link to it in every other README.
  The build stops if a text is missing.

## New pictures

The pictures show the invented PC, never a real one. `tools/pictures.rs` draws them without a window. It is a
test of `crates/ui` that is not kept there:

```
copy site\tools\pictures.rs crates\ui\tests\site_pictures.rs
$env:PICTURES = "<an empty folder>"
cargo test -p tasklumen-ui --test site_pictures --locked -- --ignored --nocapture
del crates\ui\tests\site_pictures.rs
python site\tools\pictures.py $env:PICTURES site\images docs\images
```

Then look at every picture, and correct the descriptions `storyAlt`, `lookBackAlt` and `processesAlt` in every
language if a number changed. `$env:LANGUAGES = "de es"` draws only these languages. The third folder gets the pictures of the
README files. `python site\tools\share_picture.py site\images` draws the picture for shared links.
