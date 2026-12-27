// What the owner of the site may want to change. The words are in `text/`.

export const SITE = 'https://tasklumen.pages.dev';
export const REPO = 'https://github.com/solvaris-studio/tasklumen';

// The live demo: the folder with the finished demo, from the root of the repository, where
// `cargo xtask web-demo` puts it. The build copies it to /demo/, and a button under the picture of the
// home page loads it after a click. `null`: the site does not mention it. TASKLUMEN_SITE_DEMO=off does
// that for one build, where there is no demo.
export const DEMO = process.env.TASKLUMEN_SITE_DEMO === 'off' ? null : 'target/web-demo';

// Speed and load of one version, from its entry in CHANGELOG.md. The page names the version, so the
// numbers stay true after the next release. Change all of them together, never one alone.
export const MEASURED = {
  version: '1.0.0',
  others: ['47%', '48%'],
  start: '238 ms',
  startRuns: 10,
  page: '8 ms',
  pageRuns: 54,
  pageMost: '56 ms',
  window: '0.10%',
  windowMinutes: 5,
  tray: '0.03%',
  memoryFirst: '105 MB',
  memoryLast: '111 MB',
  memoryMost: '112 MB',
  memoryMinutes: 106,
};
