// The real code against the database and the rate limit that wrangler simulates on this PC. No
// account and no login.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { after, before, beforeEach, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { getPlatformProxy } from 'wrangler';
import worker from '../src/index.ts';
import { KEEP_DAYS } from '../src/report.ts';

const folder = new URL('../', import.meta.url);
const { accepted, refused } = JSON.parse(readFileSync(new URL('test/reports.json', folder), 'utf8'));
const ADDRESS = 'https://reports.example/v1/crashes';
const DAY = 24 * 60 * 60 * 1000;

let platform;
let env;

before(async () => {
  const configPath = fileURLToPath(new URL('wrangler.jsonc', folder));
  platform = await getPlatformProxy({ configPath, persist: false, envFiles: [] });
  for (const file of readdirSync(new URL('migrations/', folder)).sort()) {
    await platform.env.DB.prepare(readFileSync(new URL(`migrations/${file}`, folder), 'utf8')).run();
  }
});

after(() => platform?.dispose());

beforeEach(async () => {
  await platform.env.DB.prepare('DELETE FROM crashes').run();
  // A test that is not about the limit has none.
  env = { DB: platform.env.DB, LIMIT: { limit: async () => ({ success: true }) } };
});

function post(body, headers = {}, address = ADDRESS) {
  const all = { 'Content-Type': 'application/json', ...headers };
  return new Request(address, { method: 'POST', headers: all, body, duplex: 'half' });
}

async function rows() {
  const { results } = await platform.env.DB.prepare('SELECT * FROM crashes ORDER BY place').all();
  return results;
}

test('equal reports are one row with a number', async () => {
  for (const text of [accepted[0], accepted[0], accepted[7]]) {
    const response = await worker.fetch(post(text), env);
    assert.equal(response.status, 204);
    assert.equal(await response.text(), '');
  }
  const day = new Date().toISOString().slice(0, 10);
  const windows = '26100.4652';
  assert.deepEqual(await rows(), [
    { day, version: '0.1.0-beta.9', arch: 'x64', windows, place: 'crates/ui/src/main_view.rs:412', reports: 2 },
    { day, version: '0.1.0', arch: 'arm64', windows, place: 'ntdll.dll+4294967295', reports: 1 },
  ]);
});

test('what is not a report is refused and leaves nothing', async () => {
  for (const text of refused) {
    const { status } = await worker.fetch(post(text), env);
    assert.equal(status, 400, text);
  }
  const bytes = new Uint8Array([0xef, 0xbb, 0xbf, ...new TextEncoder().encode(accepted[0])]);
  assert.equal((await worker.fetch(post(bytes), env)).status, 400);
  assert.equal((await worker.fetch(post(new Uint8Array([0xff, 0xfe])), env)).status, 400);
  assert.deepEqual(await rows(), []);
});

test('nobody reads more than a report can have', async () => {
  let parts = 0;
  const endless = new ReadableStream({
    pull(controller) {
      parts += 1;
      controller.enqueue(new Uint8Array(100));
    },
  });
  assert.equal((await worker.fetch(post(endless), env)).status, 413);
  assert.ok(parts < 20, `${parts} parts were read`);
  assert.equal((await worker.fetch(post('x'.repeat(513)), env)).status, 413);
  assert.equal((await worker.fetch(post('x', { 'Content-Length': '513' }), env)).status, 413);
});

test('there is one route, one method and one kind of content', async () => {
  const status = async (request) => (await worker.fetch(request, env)).status;
  for (const path of ['/', '/v1/crashes/', '/v1/crashes/1', '/V1/crashes']) {
    assert.equal(await status(post(accepted[0], {}, `https://reports.example${path}`)), 404, path);
  }
  for (const method of ['GET', 'HEAD', 'PUT', 'DELETE', 'OPTIONS']) {
    const response = await worker.fetch(new Request(ADDRESS, { method }), env);
    assert.equal(response.status, 405, method);
    assert.equal(response.headers.get('Allow'), 'POST');
  }
  assert.equal(await status(post(accepted[0], { 'Content-Type': 'text/plain' })), 415);
  assert.deepEqual(await rows(), []);
});

test('the limit of wrangler.jsonc turns away what is too much', async () => {
  env.LIMIT = platform.env.LIMIT;
  const answers = [];
  for (let sent = 0; sent < 30; sent += 1) answers.push(await worker.fetch(post(accepted[0]), env));
  const refusedOnes = answers.filter(({ status }) => status === 429);
  assert.equal(refusedOnes[0]?.headers.get('Retry-After'), '60');
  const [{ reports }] = await rows();
  assert.equal(reports, answers.length - refusedOnes.length);
  // README.md says what more than 10 a minute would do. The minute can begin again in between.
  assert.ok(reports <= 2 * 10, `${reports} reports were taken`);
});

test('the address of the sender is never read', async () => {
  const read = [];
  const request = post(accepted[0], { 'CF-Connecting-IP': '192.0.2.1', 'X-Real-IP': '192.0.2.1' });
  const headers = { get: (name) => (read.push(name.toLowerCase()), request.headers.get(name)) };
  const asked = [];
  // Whatever else the server looks at in a request makes this test fail.
  const watched = new Proxy(request, {
    get(target, name) {
      asked.push(name);
      return name === 'headers' ? headers : Reflect.get(target, name, target);
    },
  });
  const keys = [];
  env.LIMIT = { limit: async ({ key }) => (keys.push(key), { success: true }) };
  assert.equal((await worker.fetch(watched, env)).status, 204);
  assert.deepEqual([...new Set(asked)].sort(), ['body', 'headers', 'method', 'url']);
  assert.deepEqual([...new Set(read)].sort(), ['content-length', 'content-type']);
  assert.deepEqual(keys, ['all']);
  assert.doesNotMatch(JSON.stringify(await rows()), /192\.0\.2/);
});

test('nothing is logged, also when the database does not answer', async (t) => {
  const written = ['log', 'info', 'warn', 'error', 'debug'].map((name) =>
    t.mock.method(console, name, () => {}),
  );
  env.DB = { prepare: () => { throw new Error('no database'); } };
  assert.equal((await worker.fetch(post(accepted[0]), env)).status, 503);
  for (const { mock } of written) assert.equal(mock.callCount(), 0);
});

test('the log of Cloudflare is off', () => {
  // It would hold the address of every sender.
  const text = readFileSync(new URL('wrangler.jsonc', folder), 'utf8');
  const { observability } = JSON.parse(text.replace(/^\s*\/\/.*$/gm, ''));
  assert.deepEqual(observability, {
    enabled: false,
    logs: { enabled: false, invocation_logs: false },
    traces: { enabled: false },
  });
});

test('after 90 days a report is deleted', async () => {
  assert.equal(KEEP_DAYS, 90);
  const now = Date.UTC(2027, 5, 1, 0, 5);
  const day = (ago) => new Date(now - ago * DAY).toISOString().slice(0, 10);
  for (const ago of [0, 1, 89, 90, 91, 400]) {
    await platform.env.DB.prepare('INSERT INTO crashes VALUES (?, ?, ?, ?, ?, 1)')
      .bind(day(ago), '0.1.0', 'x64', '26100.1', `ago ${String(ago).padStart(3, '0')}`)
      .run();
  }
  await worker.scheduled({ scheduledTime: now, cron: '5 0 * * *' }, env);
  assert.deepEqual((await rows()).map(({ place }) => place), ['ago 000', 'ago 001', 'ago 089']);
});
