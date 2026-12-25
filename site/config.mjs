// What the owner of the site may want to change. The words are in `text/`.

export const SITE = 'https://tasklumen.pages.dev';
export const REPO = 'https://github.com/solvaris-studio/tasklumen';

// The live demo. `null`: the site does not mention it. Otherwise the folder with the finished demo,
// from the root of the repository: 'target/web-demo' after `cargo xtask web-demo`. The build copies it
// to /demo/, and a button under the picture of the home page loads it after a click.
export const DEMO = null;

// Speed and load of one version, from its entry in CHANGELOG.md. The page names the version, so the
// numbers stay true after the next release. Change all of them together, never one alone.
export const MEASURED = {
  version: '0.1.0-beta.8',
  others: ['15%', '29%'],
  start: '249 ms',
  startRuns: 10,
  page: '5 ms',
  pageRuns: 54,
  pageMost: '40 ms',
  window: '0.11%',
  windowMinutes: 5,
  tray: ['0.03%', '0.04%'],
};
