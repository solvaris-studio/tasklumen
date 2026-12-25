// What a report about a crash holds. The app checks the same rules in crates/update/src/report.rs
// before it sends one, and test/reports.json has the examples that both are tested with.
//
// No field has room for a name: each one is a number, a word of a short list, or the path of a
// source file of Tasklumen, of Rust or of a published crate.

/** The most bytes of a report. */
export const MAX_REPORT = 512;

/** How long the database keeps a report. PRIVACY.md promises this number. */
export const KEEP_DAYS = 90;

/** What the database keeps of a report. */
export type Report = {
  version: string;
  arch: string;
  windows: string;
  /** `crates/ui/src/now.rs:412`, `ntdll.dll+4660` or `other`. */
  place: string;
};

/** The one spelling that the app writes. Whatever is added, left out or moved does not match. */
const REPORT =
  /^\{"format":1,"version":"([^"]+)","arch":"(x64|arm64)","windows":"([^"]+)",(?:"file":"([^"]+)","line":([0-9]+)|"module":"([^"]+)"(?:,"offset":([0-9]+))?)\}$/;

const VERSION = /^([0-9]+)\.([0-9]+)\.([0-9]+)(?:-(?:alpha|beta|rc)\.([0-9]+))?$/;
const WINDOWS = /^([0-9]+)\.([0-9]+)$/;

/** Tasklumen itself, and parts of Windows that every PC has. */
export const MODULES: readonly string[] = [
  'tasklumen.exe',
  'combase.dll',
  'coremessaging.dll',
  'd3d11.dll',
  'd3d10warp.dll',
  'dcomp.dll',
  'dwrite.dll',
  'dxgi.dll',
  'gdi32full.dll',
  'kernel32.dll',
  'kernelbase.dll',
  'ntdll.dll',
  'ucrtbase.dll',
  'user32.dll',
  'uxtheme.dll',
  'win32u.dll',
  'winhttp.dll',
];

/** What stands there for any other file. */
const ELSEWHERE = 'other';

/** The folders of the source of Tasklumen and of Rust. */
const ROOTS: readonly string[] = ['apps', 'crates', 'library', 'tools', 'vendor'];

/** The most characters of a path. */
const LONGEST = 160;

/** One folder or file of a path. It never begins with a dot, so no path leads upwards. */
const PART = /^[A-Za-z0-9_+-][A-Za-z0-9_.+-]*$/;

/** The name of a crate and its version (semver.org), as `semver-1.0.28`. */
const CRATE =
  /^.+?-(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}(?:-(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

const MAX_U16 = 0xffff;
const MAX_U32 = 0xffff_ffff;

/** The report in this text, or `null` if it is not exactly what the app sends. */
export function parse(text: string): Report | null {
  const [, version, arch, windows, file, line, module, offset] = REPORT.exec(text) ?? [];
  if (!version || !arch || !windows) return null;
  if (!areNumbers(VERSION.exec(version), MAX_U16)) return null;
  if (!areNumbers(WINDOWS.exec(windows), MAX_U32)) return null;
  const place = file ? lineOf(file, line) : distanceIn(module, offset);
  return place ? { version, arch, windows, place } : null;
}

function lineOf(file: string, line: string | undefined): string | null {
  return isSource(file) && isNumber(line, MAX_U32) ? `${file}:${line}` : null;
}

function distanceIn(module: string | undefined, offset: string | undefined): string | null {
  if (module === ELSEWHERE) return offset === undefined ? ELSEWHERE : null;
  const known = module !== undefined && MODULES.includes(module);
  return known && isNumber(offset, MAX_U32) ? `${module}+${offset}` : null;
}

function isSource(path: string): boolean {
  const parts = path.split('/');
  const root = parts[0] ?? '';
  return (
    parts.length > 1 &&
    path.length <= LONGEST &&
    path.endsWith('.rs') &&
    parts.every((part) => PART.test(part)) &&
    (ROOTS.includes(root) || CRATE.test(root))
  );
}

/** Whether every group that matched is a number up to `most`. */
function areNumbers(found: RegExpExecArray | null, most: number): boolean {
  const groups = found?.slice(1).filter((group) => group !== undefined);
  return groups?.every((group) => isNumber(group, most)) ?? false;
}

/** Digits, without a zero before them. */
function isNumber(text: string | undefined, most: number): boolean {
  return text !== undefined && String(Number(text)) === text && Number(text) <= most;
}
