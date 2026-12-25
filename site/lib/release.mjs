// The newest version that people can download. It comes from the headings of CHANGELOG.md, and every
// file of it has to be on GitHub, so a link to a missing file is never published. The interface of
// GitHub is not asked: it refuses many questions from the shared addresses of build servers.

import { REPO } from '../config.mjs';

const FILES = {
  setup: { x64: 'tasklumen-setup-x64.exe', arm64: 'tasklumen-setup-arm64.exe' },
  portable: { x64: 'tasklumen-portable-x64.zip', arm64: 'tasklumen-portable-arm64.zip' },
};
const SUMS = 'SHA256SUMS.txt';

/** The parts of the changelog: `{ version, date, text }`. The part of the next version has no date. */
export function versions(changelog) {
  return changelog
    .replaceAll('\r\n', '\n')
    .split(/^## /m)
    .slice(1)
    .map((part) => {
      const end = part.indexOf('\n');
      const head = /^\[([^\]]+)\](?: - (\d{4}-\d{2}-\d{2}))?$/.exec(part.slice(0, end).trim());
      if (!head) throw new Error(`CHANGELOG.md has a heading that is no version: ${part.slice(0, end)}`);
      return { version: head[1], date: head[2] ?? null, text: part.slice(end + 1).trim() };
    });
}

async function ask(address, method) {
  for (let turn = 1; ; turn += 1) {
    try {
      const answer = await fetch(address, { method, signal: AbortSignal.timeout(20_000) });
      if (answer.ok || answer.status === 404) return answer;
      throw new Error(`${answer.status} from ${address}`);
    } catch (error) {
      if (turn === 3) throw error;
      await new Promise((done) => setTimeout(done, turn * 2000));
    }
  }
}

/** Everything a page needs to offer one version. `offline` believes the changelog and has no sizes. */
export async function newest(changelog, { offline }) {
  const released = versions(changelog).filter((entry) => entry.date);
  for (const { version, date } of released) {
    const folder = `${REPO}/releases/download/v${version}`;
    const file = (name) => ({ name, url: `${folder}/${name}`, size: null, sha256: null });
    const release = {
      version,
      date,
      page: `${REPO}/releases/tag/v${version}`,
      sums: `${folder}/${SUMS}`,
      files: Object.fromEntries(
        Object.entries(FILES).map(([kind, names]) => [
          kind,
          Object.fromEntries(Object.entries(names).map(([arch, name]) => [arch, file(name)])),
        ]),
      ),
    };
    if (offline) return release;

    const sums = await ask(release.sums, 'GET');
    if (sums.status === 404) {
      console.log(`${version} is in CHANGELOG.md but not on GitHub yet, so the site offers the one before.`);
      continue;
    }
    const hashes = new Map(
      (await sums.text())
        .trim()
        .split('\n')
        .map((line) => line.trim().split(/\s+\*?/).reverse()),
    );
    for (const each of Object.values(release.files).flatMap((archs) => Object.values(archs))) {
      const answer = await ask(each.url, 'HEAD');
      if (answer.status === 404) throw new Error(`The release ${version} has no ${each.name}`);
      each.size = Number(answer.headers.get('content-length')) || null;
      each.sha256 = hashes.get(each.name) ?? null;
      if (!/^[0-9a-f]{64}$/.test(each.sha256 ?? '')) throw new Error(`${SUMS} of ${version} has no ${each.name}`);
    }
    return release;
  }
  throw new Error('No version of CHANGELOG.md is on GitHub');
}
