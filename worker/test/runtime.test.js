// The bundle in the runtime of Cloudflare, on this PC: what the other tests cannot see is whether
// it starts there at all.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { createTestHarness } from 'wrangler';

const folder = new URL('../', import.meta.url);
const { accepted, refused } = JSON.parse(readFileSync(new URL('test/reports.json', folder), 'utf8'));

const server = createTestHarness({ workers: [{ configPath: new URL('wrangler.jsonc', folder) }] });
after(() => server.close());

// The limit of wrangler.jsonc counts here, so the reports of the whole test are no more than it takes,
// until the end asks for more. The other tests send every example.
test('the bundle starts, counts, refuses, deletes, has a limit and logs nothing', async () => {
  const { url } = await server.listen();
  assert.equal(url.hostname, '127.0.0.1');
  const worker = server.getWorker();
  await worker.applyD1Migrations('DB');
  const { DB } = await worker.getEnv();
  const post = async (body) => {
    const headers = { 'Content-Type': 'application/json', 'CF-Connecting-IP': '192.0.2.1' };
    const response = await server.fetch('/v1/crashes', { method: 'POST', headers, body });
    return response.status;
  };
  const count = () => DB.prepare('SELECT SUM(reports) AS reports FROM crashes').first('reports');

  // Of Tasklumen, of Rust, of a library, in a part of Windows and anywhere else.
  const taken = [0, 2, 4, 7, 8].map((at) => accepted[at]);
  for (const text of taken) assert.equal(await post(text), 204, text);
  for (const text of refused.slice(3, 6)) assert.equal(await post(text), 400, text);
  assert.equal(await post('x'.repeat(100_000)), 413);
  assert.equal((await server.fetch('/v1/crashes')).status, 405);
  assert.equal(await count(), taken.length);

  const later = (days) => new Date(Date.now() + days * 24 * 60 * 60 * 1000);
  await worker.scheduled({ cron: '5 0 * * *', scheduledTime: later(89) });
  assert.equal(await count(), taken.length);
  await worker.scheduled({ cron: '5 0 * * *', scheduledTime: later(90) });
  assert.equal(await count(), null);

  // With the 9 before them more than two times what a minute takes, because it can begin again.
  const more = [];
  for (let sent = 0; sent < 12; sent += 1) more.push(await post(refused[3]));
  assert.ok(more.includes(429), more.join(' '));
  assert.deepEqual(server.getLogs(), []);
});
